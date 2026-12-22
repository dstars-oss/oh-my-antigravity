use std::{
    env, fs,
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddrV4, TcpListener},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "oh-my-antigravity-e2e-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_oh-my-antigravity"));
    // Isolate from ambient Antigravity LS env vars in the host shell.
    cmd.env_remove("ANTIGRAVITY_LS_ADDRESS")
        .env_remove("ANTIGRAVITY_CSRF_TOKEN");
    cmd
}

fn write_valid_repo(repo: &Path) {
    let skill_dir = repo.join("skills").join("alpha-skill");
    fs::create_dir_all(skill_dir.join("references")).unwrap();
    fs::write(skill_dir.join("references").join("guide.md"), "# Guide\n").unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: alpha-skill\ndescription: >-\n  Example skill for end-to-end deployment and debugging tests.\n---\nRead [guide](./references/guide.md).\n",
    )
    .unwrap();

    let plugin_dir = repo.join("plugins").join("beta-plugin");
    fs::create_dir_all(plugin_dir.join("rules")).unwrap();
    fs::write(
        plugin_dir.join("plugin.json"),
        "// JSONC manifest\n{\n  \"name\": \"beta-plugin\",\n  \"description\": \"Sample test plugin.\",\n}\n",
    )
    .unwrap();
    fs::write(plugin_dir.join("rules").join("AGENTS.md"), "# Rules\n").unwrap();
}

#[test]
fn deploy_copy_drift_prune_and_protect_unmanaged() {
    let tmp = TempDir::new("copy-flow");
    let repo = tmp.path().join("repo");
    let skills_target = tmp.path().join("user-agents").join("skills");
    let bridge_target = tmp.path().join("user-gemini").join("skills");
    let plugins_target = tmp.path().join("user-gemini").join("plugins");

    write_valid_repo(&repo);

    // Pre-existing unmanaged user skill & plugin must never be touched.
    let unmanaged_skill = skills_target.join("shuorenhua");
    fs::create_dir_all(&unmanaged_skill).unwrap();
    fs::write(unmanaged_skill.join("SKILL.md"), "user skill").unwrap();

    let unmanaged_plugin = plugins_target.join("obsidian");
    fs::create_dir_all(&unmanaged_plugin).unwrap();
    fs::write(unmanaged_plugin.join("plugin.json"), "{}").unwrap();

    // Dry-run must not create any target directories for alpha-skill/beta-plugin.
    let dry = bin()
        .args(["deploy", "--dry-run", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    assert!(dry.status.success(), "{dry:?}");
    assert!(!skills_target.join("alpha-skill").exists());
    assert!(!plugins_target.join("beta-plugin").exists());

    // Real copy deployment.
    let deploy = bin()
        .args(["deploy", "--mode", "copy", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    assert!(deploy.status.success(), "{deploy:?}");
    assert!(skills_target.join("alpha-skill").join("SKILL.md").is_file());
    assert!(bridge_target.join("alpha-skill").join("SKILL.md").is_file());
    assert!(
        plugins_target
            .join("beta-plugin")
            .join("plugin.json")
            .is_file()
    );

    // Debug reports in-sync and bridge ok, and passes --strict.
    let dbg_ok = bin()
        .args(["debug", "--strict", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    let dbg_ok_out = String::from_utf8_lossy(&dbg_ok.stdout);
    assert!(dbg_ok.status.success(), "{dbg_ok:?}");
    assert!(
        dbg_ok_out.contains("copied (in-sync) | bridge: ok"),
        "{dbg_ok_out}"
    );
    assert!(dbg_ok_out.contains("shuorenhua"), "{dbg_ok_out}");

    // Modify source skill -> debug detects drift and --strict fails.
    fs::write(
        repo.join("skills")
            .join("alpha-skill")
            .join("references")
            .join("guide.md"),
        "# Updated Guide\n",
    )
    .unwrap();
    let dbg_drift = bin()
        .args(["debug", "--strict", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    let dbg_drift_out = String::from_utf8_lossy(&dbg_drift.stdout);
    assert!(!dbg_drift.status.success(), "{dbg_drift:?}");
    assert!(
        dbg_drift_out.contains("copied (drifted: 1 file(s) differ)"),
        "{dbg_drift_out}"
    );

    // Adding a colliding repo skill named `shuorenhua` is refused without --force.
    let colliding = repo.join("skills").join("shuorenhua");
    fs::create_dir_all(&colliding).unwrap();
    fs::write(
        colliding.join("SKILL.md"),
        "---\nname: shuorenhua\ndescription: Colliding skill test description.\n---\nBody\n",
    )
    .unwrap();
    let blocked = bin()
        .args(["deploy", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    assert!(!blocked.status.success(), "{blocked:?}");
    assert!(
        String::from_utf8_lossy(&blocked.stderr).contains("not managed"),
        "{blocked:?}"
    );
    fs::remove_dir_all(&colliding).unwrap();

    // Remove alpha-skill from repo and deploy with --prune -> removes alpha-skill, keeps unmanaged shuorenhua!
    fs::remove_dir_all(repo.join("skills").join("alpha-skill")).unwrap();
    let pruned = bin()
        .args(["deploy", "--prune", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    assert!(pruned.status.success(), "{pruned:?}");
    assert!(!skills_target.join("alpha-skill").exists());
    assert!(!bridge_target.join("alpha-skill").exists());
    assert!(unmanaged_skill.join("SKILL.md").is_file());
    assert!(unmanaged_plugin.join("plugin.json").is_file());
}

#[test]
fn deploy_link_mode_and_clean_preserve_source_files() {
    let tmp = TempDir::new("link-flow");
    let repo = tmp.path().join("repo");
    let skills_target = tmp.path().join("skills");
    let bridge_target = tmp.path().join("gemini-skills");
    let plugins_target = tmp.path().join("plugins");

    write_valid_repo(&repo);

    let deploy = bin()
        .args(["deploy", "--mode", "link", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    assert!(deploy.status.success(), "{deploy:?}");

    // Live edit in source is visible immediately through both target and bridge junctions.
    let marker = "# Live Edited Guide\n";
    fs::write(
        repo.join("skills")
            .join("alpha-skill")
            .join("references")
            .join("guide.md"),
        marker,
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(
            skills_target
                .join("alpha-skill")
                .join("references")
                .join("guide.md")
        )
        .unwrap(),
        marker
    );
    assert_eq!(
        fs::read_to_string(
            bridge_target
                .join("alpha-skill")
                .join("references")
                .join("guide.md")
        )
        .unwrap(),
        marker
    );

    let dbg = bin()
        .args(["doctor", "--strict", "--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    let dbg_out = String::from_utf8_lossy(&dbg.stdout);
    assert!(dbg.status.success(), "{dbg:?}");
    assert!(dbg_out.contains("linked ->"), "{dbg_out}");
    assert!(dbg_out.contains("bridge: ok"), "{dbg_out}");

    // Clean removes junctions without deleting repository files!
    let clean = bin()
        .args(["deploy", "--clean", "--skills-dir"])
        .arg(&skills_target)
        .args(["--gemini-skills-dir"])
        .arg(&bridge_target)
        .args(["--plugins-dir"])
        .arg(&plugins_target)
        .output()
        .unwrap();
    assert!(clean.status.success(), "{clean:?}");
    assert!(!skills_target.join("alpha-skill").exists());
    assert!(!bridge_target.join("alpha-skill").exists());
    assert!(!plugins_target.join("beta-plugin").exists());
    assert!(
        repo.join("skills")
            .join("alpha-skill")
            .join("SKILL.md")
            .is_file()
    );
    assert!(
        repo.join("plugins")
            .join("beta-plugin")
            .join("plugin.json")
            .is_file()
    );
}

#[test]
fn debug_live_probe_queries_get_all_plugins_rpc() {
    let tmp = TempDir::new("live-rpc");
    let repo = tmp.path().join("repo");
    write_valid_repo(&repo);

    let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut req_buf = [0u8; 4096];
        let n = stream.read(&mut req_buf).unwrap();
        let req = String::from_utf8_lossy(&req_buf[..n]);
        assert!(req.contains("POST /exa.language_server_pb.LanguageServerService/GetAllPlugins"));
        assert!(req.contains("x-codeium-csrf-token: test-token"));
        let body = r#"{"plugins":[{"name":"obsidian","path":"C:/Users/demo/.gemini/config/plugins/obsidian","disabled":false,"isBuiltin":false,"isGlobal":true,"skills":[{"name":"obsidian-cli"}],"mcpServers":[]}]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(resp.as_bytes()).unwrap();
    });

    let out = bin()
        .args(["debug", "--live", "--ls-address"])
        .arg(format!("127.0.0.1:{port}"))
        .args(["--source"])
        .arg(&repo)
        .args(["--skills-dir"])
        .arg(tmp.path().join("s"))
        .args(["--gemini-skills-dir"])
        .arg(tmp.path().join("gs"))
        .args(["--plugins-dir"])
        .arg(tmp.path().join("p"))
        .env("ANTIGRAVITY_CSRF_TOKEN", "test-token")
        .output()
        .unwrap();
    server.join().unwrap();

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{out:?}");
    assert!(
        stdout.contains("obsidian (dir: obsidian, global, enabled) skills=[obsidian-cli]"),
        "{stdout}"
    );
}
