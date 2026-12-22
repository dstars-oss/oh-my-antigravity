//! Copy the installed application's native RT_ICON payloads into an ICO.
//! No icon is redistributed with the launcher or resampled during installation.
use std::path::Path;

use anyhow::{Context, Result, ensure};
use windows::Win32::System::LibraryLoader::{
    FindResourceW, LOAD_LIBRARY_AS_DATAFILE, LoadLibraryExW, LoadResource, LockResource,
    SizeofResource,
};
use windows::Win32::UI::WindowsAndMessaging::{RT_GROUP_ICON, RT_ICON};
use windows::core::{HSTRING, Owned, PCWSTR};

pub fn extract(exe: &Path) -> Result<Vec<u8>> {
    // Map resources as data only. Loading the file must not start Antigravity.
    let module = unsafe {
        Owned::new(LoadLibraryExW(
            &HSTRING::from(exe),
            None,
            LOAD_LIBRARY_AS_DATAFILE,
        )?)
    };
    let resource = |kind: PCWSTR, id: u16| -> Result<Vec<u8>> {
        let name = PCWSTR(usize::from(id) as *const u16);
        unsafe {
            let info = FindResourceW(Some(*module), name, kind);
            ensure!(!info.is_invalid(), "missing icon resource {id}");
            let size = SizeofResource(Some(*module), info) as usize;
            let ptr = LockResource(LoadResource(Some(*module), info)?);
            ensure!(!ptr.is_null() && size > 0, "empty icon resource {id}");
            // Copy before the module handle goes out of scope.
            Ok(std::slice::from_raw_parts(ptr.cast::<u8>(), size).to_vec())
        }
    };
    // The main icon of Antigravity for Windows is resource group 1.
    let group =
        resource(RT_GROUP_ICON, 1).context("cannot find the Antigravity application icon")?;
    build_ico(&group, |id| resource(RT_ICON, id))
}

fn build_ico(group: &[u8], image: impl Fn(u16) -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    ensure!(
        group.len() >= 6 && group[..4] == [0, 0, 1, 0],
        "invalid icon header"
    );
    let count = usize::from(u16::from_le_bytes([group[4], group[5]]));
    ensure!(
        count > 0 && group.len() >= 6 + 14 * count,
        "invalid icon directory"
    );
    let mut out = vec![0; 6 + 16 * count];
    out[..6].copy_from_slice(&group[..6]);
    for (index, entry) in group[6..6 + 14 * count].chunks_exact(14).enumerate() {
        // ICO entries replace the two-byte resource ID with a four-byte file offset.
        let data = image(u16::from_le_bytes([entry[12], entry[13]]))?;
        ensure!(
            !data.is_empty() && entry[8..12] == u32::try_from(data.len())?.to_le_bytes(),
            "invalid icon image size"
        );
        let offset = u32::try_from(out.len())?;
        let start = 6 + 16 * index;
        out[start..start + 12].copy_from_slice(&entry[..12]);
        out[start + 12..start + 16].copy_from_slice(&offset.to_le_bytes());
        out.extend_from_slice(&data);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_original_images_and_replaces_resource_ids_with_offsets() {
        let group = [
            0, 0, 1, 0, 2, 0, 0, 0, 0, 0, 1, 0, 32, 0, 3, 0, 0, 0, 9, 0, 16, 16, 0, 0, 1, 0, 32, 0,
            2, 0, 0, 0, 5, 0,
        ];
        let ico = build_ico(&group, |id| {
            Ok(if id == 9 { vec![1, 2, 3] } else { vec![4, 5] })
        })
        .unwrap();
        assert_eq!(&ico[18..22], &38u32.to_le_bytes());
        assert_eq!(&ico[34..38], &41u32.to_le_bytes());
        assert_eq!(&ico[38..], &[1, 2, 3, 4, 5]);
        assert!(build_ico(&group[..20], |_| unreachable!()).is_err());
        assert!(build_ico(&group, |_| Ok(vec![0])).is_err());
    }
}
