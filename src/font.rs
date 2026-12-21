use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail, ensure};

use crate::config::{FontConfig, strip_matching_quotes};

const SANS_FALLBACK: &str = r#"system-ui, -apple-system, "Segoe UI", sans-serif"#;
const MONO_FALLBACK: &str = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const MAX_WS_FRAME_BYTES: usize = 16 * 1024 * 1024;
const MAX_HTTP_BYTES: usize = 1024 * 1024;
const WS_KEY: &str = "dGhlIHNhbXBsZSBub25jZQ==";

const GENERIC_FAMILIES: [&str; 15] = [
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
    "emoji",
    "math",
    "fangsong",
    "-apple-system",
    "blinkmacsystemfont",
];

pub fn reserve_loopback_port() -> Result<u16> {
    let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))
        .context("failed to reserve a local port for Electron inspector")?;
    Ok(listener.local_addr()?.port())
}

pub fn format_font_stack(raw: &str, fallback: &str) -> String {
    let mut parts = Vec::new();
    for entry in raw.split(',') {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            continue;
        }
        let unquoted = strip_matching_quotes(trimmed).trim();
        if unquoted.is_empty() {
            continue;
        }
        let is_generic = GENERIC_FAMILIES
            .iter()
            .any(|keyword| keyword.eq_ignore_ascii_case(unquoted));
        if is_generic {
            parts.push(unquoted.to_string());
        } else {
            parts.push(format!("\"{unquoted}\""));
        }
    }
    if !fallback.is_empty() {
        parts.push(fallback.to_string());
    }
    parts.join(", ")
}

pub fn build_css(font: &FontConfig) -> String {
    let sans = format_font_stack(font.effective_family(), SANS_FALLBACK);
    let mono = format_font_stack(font.effective_mono_family(), MONO_FALLBACK);
    let scale = font.size.format_scale();
    let size_px = font.size.format_px();
    format!(
        ":root {{\n\
  --font-sans: {sans} !important;\n\
  --default-font-family: {sans} !important;\n\
  --vscode-font-family: {sans} !important;\n\
  --sdk-font-family: {sans} !important;\n\
  --font-mono: {mono} !important;\n\
  --default-mono-font-family: {mono} !important;\n\
  --editor-font-family: {mono} !important;\n\
  --vscode-editor-font-family: {mono} !important;\n\
  --sdk-font-family-mono: {mono} !important;\n\
  --app-font-scale: {scale} !important;\n\
  --font-size: {size_px} !important;\n\
}}\n\
html, body, body[data-agy-font] {{\n\
  --font-sans: {sans} !important;\n\
  --default-font-family: {sans} !important;\n\
  --vscode-font-family: {sans} !important;\n\
  --sdk-font-family: {sans} !important;\n\
  --font-mono: {mono} !important;\n\
  --default-mono-font-family: {mono} !important;\n\
  --editor-font-family: {mono} !important;\n\
  --vscode-editor-font-family: {mono} !important;\n\
  --sdk-font-family-mono: {mono} !important;\n\
  font-family: var(--font-sans) !important;\n\
}}\n\
body[data-agy-font=\"google-sans\"],\n\
body[data-agy-font=\"google-sans\"] :where(.font-sans) {{\n\
  --font-weight-light: 300 !important;\n\
  --font-weight-normal: 400 !important;\n\
  --font-weight-medium: 500 !important;\n\
  --font-weight-semibold: 600 !important;\n\
  --font-weight-bold: 700 !important;\n\
  --font-weight-black: 900 !important;\n\
  --agy-gsf-bold-wght: 600 !important;\n\
  --agy-gsf-fvs: normal !important;\n\
  --agy-gsf-italic: italic !important;\n\
  font-variation-settings: normal !important;\n\
  font-variant-ligatures: normal !important;\n\
}}\n\
body[data-agy-font=\"google-sans\"] :is(h1, h2, h3, h4, h5, h6) {{\n\
  --agy-gsf-bold-wght: 600 !important;\n\
}}\n"
    )
}

pub fn build_inspector_payload(font: &FontConfig) -> String {
    let css_literal = json_escape(&build_css(font));
    format!(
        r#"(() => {{
  const req = typeof require === "function"
    ? require
    : (process.mainModule && typeof process.mainModule.require === "function"
        ? process.mainModule.require.bind(process.mainModule)
        : process.getBuiltinModule("module").createRequire(process.execPath));
  const closeInspector = () => {{
    try {{
      const insp = req("inspector");
      setImmediate(() => {{ try {{ insp.close(); }} catch {{}} }});
    }} catch {{}}
  }};
  const guardKey = Symbol.for("oh-my-antigravity.fontHook");
  if (globalThis[guardKey]) {{
    closeInspector();
    return "ok";
  }}
  globalThis[guardKey] = true;
  const {{ app, session }} = req("electron");
  const css = {css_literal};
  const isHubUrl = (raw) => {{
    if (typeof raw !== "string" || !raw) return false;
    try {{
      const u = new URL(raw);
      if (u.protocol !== "http:" && u.protocol !== "https:") return false;
      return u.hostname === "127.0.0.1" || u.hostname === "localhost" || u.hostname === "[::1]";
    }} catch {{
      return false;
    }}
  }};
  const attach = (contents) => {{
    try {{
      if (!contents || contents.isDestroyed()) return;
      if (typeof contents.getType === "function" && contents.getType() === "webview") return;
      if (contents.session !== session.defaultSession) return;
      let prevKey = null;
      let applying = false;
      let pending = false;
      const apply = () => {{
        if (applying) {{ pending = true; return; }}
        applying = true;
        (async () => {{
          try {{
            if (contents.isDestroyed()) return;
            if (!isHubUrl(contents.getURL())) return;
            const nextKey = await contents.insertCSS(css, {{ cssOrigin: "user" }});
            const oldKey = prevKey;
            prevKey = nextKey;
            if (oldKey && oldKey !== nextKey && !contents.isDestroyed()) {{
              try {{ await contents.removeInsertedCSS(oldKey); }} catch {{}}
            }}
          }} catch {{
          }} finally {{
            applying = false;
            if (pending && !contents.isDestroyed()) {{
              pending = false;
              apply();
            }}
          }}
        }})();
      }};
      contents.on("dom-ready", apply);
      contents.on("did-finish-load", apply);
      contents.on("did-navigate", apply);
      if (isHubUrl(contents.getURL())) apply();
    }} catch {{}}
  }};
  app.on("web-contents-created", (_event, contents) => attach(contents));
  closeInspector();
  return "ok";
}})()"#
    )
}

pub fn inject_via_inspector(
    port: u16,
    child: &mut Child,
    font: &FontConfig,
    timeout: Duration,
) -> Result<()> {
    let deadline = Instant::now() + timeout;
    let mut check_alive = || {
        if let Some(status) = child.try_wait()? {
            bail!("Antigravity exited before font injection could complete ({status}).");
        }
        Ok(())
    };
    // Keep the debugger attached until rollback finishes: disconnecting while
    // paused can let the application run before cleanup.
    let mut connection = None;
    let result = (|| {
        let path = poll_inspector_ws_path(port, deadline, &mut check_alive)?;
        let ws = connection.insert(WsClient::connect(port, &path, deadline)?);
        inject_and_resume(ws, font, deadline, &mut check_alive)
    })();
    if let Err(error) = result {
        // Dropping a detached Child does not release --inspect-brk.
        if let Err(cleanup) = child.kill().and_then(|()| child.wait()) {
            return Err(error.context(format!(
                "failed to clean up Antigravity (PID {}): {cleanup}",
                child.id()
            )));
        }
        return Err(error);
    }
    if let Some(ws) = connection {
        ws.close();
    }
    Ok(())
}

fn inject_and_resume(
    ws: &mut WsClient,
    font: &FontConfig,
    deadline: Instant,
    check_alive: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    ws.send_text(r#"{"id":1,"method":"Debugger.enable","params":{}}"#)?;
    ws.send_text(r#"{"id":2,"method":"Runtime.runIfWaitingForDebugger","params":{}}"#)?;

    let call_frame_id = wait_for_paused(ws, deadline, check_alive)?;
    let payload = build_inspector_payload(font);
    evaluate_payload(
        ws,
        call_frame_id.as_deref(),
        &payload,
        deadline,
        check_alive,
    )?;

    ws.send_text(r#"{"id":4,"method":"Debugger.resume","params":{}}"#)?;
    let reply = wait_for_response_id(ws, 4, deadline, check_alive)
        .context("failed to confirm Debugger.resume")?;
    if let Some(err) = reply.get("error") {
        let message = err
            .get("message")
            .and_then(JsonValue::as_str)
            .unwrap_or("unknown error");
        bail!("Debugger.resume failed: {message}");
    }
    ensure!(
        reply.get("result").is_some(),
        "missing Debugger.resume result"
    );
    Ok(())
}

fn evaluate_payload(
    ws: &mut WsClient,
    call_frame_id: Option<&str>,
    payload: &str,
    deadline: Instant,
    check_alive: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    let escaped_expr = json_escape(payload);
    let request = match call_frame_id {
        Some(frame_id) => format!(
            r#"{{"id":3,"method":"Debugger.evaluateOnCallFrame","params":{{"callFrameId":{},"expression":{escaped_expr},"returnByValue":true}}}}"#,
            json_escape(frame_id)
        ),
        None => format!(
            r#"{{"id":3,"method":"Runtime.evaluate","params":{{"expression":{escaped_expr},"returnByValue":true}}}}"#
        ),
    };
    ws.send_text(&request)?;
    let response = wait_for_response_id(ws, 3, deadline, check_alive)?;

    if let Some(err) = response.get("error") {
        let msg = err
            .get("message")
            .and_then(JsonValue::as_str)
            .unwrap_or("unknown inspector protocol error");
        bail!("font injection inspector error: {msg}");
    }
    let result_obj = response
        .get("result")
        .context("missing `result` in inspector evaluate response")?;
    if let Some(exc) = result_obj.get("exceptionDetails") {
        let text = exc
            .get("exception")
            .and_then(|e| e.get("description"))
            .and_then(JsonValue::as_str)
            .or_else(|| exc.get("text").and_then(JsonValue::as_str))
            .unwrap_or("uncaught exception");
        bail!("font injection script failed: {text}");
    }
    let value = result_obj
        .get("result")
        .and_then(|r| r.get("value"))
        .and_then(JsonValue::as_str);
    ensure!(
        value == Some("ok"),
        "unexpected font injection result: {value:?}"
    );
    Ok(())
}

fn wait_for_paused(
    ws: &mut WsClient,
    deadline: Instant,
    check_alive: &mut impl FnMut() -> Result<()>,
) -> Result<Option<String>> {
    loop {
        check_alive()?;
        let text = ws.recv_text(deadline, check_alive)?;
        let msg =
            JsonValue::parse(&text).context("invalid JSON received from Electron inspector")?;
        if msg.get("method").and_then(JsonValue::as_str) == Some("Debugger.paused") {
            let frame_id = msg
                .get("params")
                .and_then(|p| p.get("callFrames"))
                .and_then(JsonValue::as_array)
                .and_then(|frames| frames.first())
                .and_then(|frame| frame.get("callFrameId"))
                .and_then(JsonValue::as_str)
                .map(str::to_string);
            return Ok(frame_id);
        }
    }
}

fn wait_for_response_id(
    ws: &mut WsClient,
    expected_id: u64,
    deadline: Instant,
    check_alive: &mut impl FnMut() -> Result<()>,
) -> Result<JsonValue> {
    loop {
        check_alive()?;
        let text = ws.recv_text(deadline, check_alive)?;
        let msg =
            JsonValue::parse(&text).context("invalid JSON received from Electron inspector")?;
        if msg.get("id").and_then(JsonValue::as_u64) == Some(expected_id) {
            return Ok(msg);
        }
    }
}

fn poll_inspector_ws_path(
    port: u16,
    deadline: Instant,
    check_alive: &mut impl FnMut() -> Result<()>,
) -> Result<String> {
    let mut last_err = None;
    loop {
        check_alive()?;
        let now = Instant::now();
        if now >= deadline {
            let detail = last_err
                .map(|err: anyhow::Error| format!(" ({err})"))
                .unwrap_or_default();
            bail!("timed out waiting for Electron inspector on 127.0.0.1:{port}{detail}");
        }
        let remaining = deadline.saturating_duration_since(now);
        match fetch_inspector_ws_path(port, remaining.min(Duration::from_millis(500))) {
            Ok(path) => return Ok(path),
            Err(err) => {
                last_err = Some(err);
                thread::sleep(
                    Duration::from_millis(50)
                        .min(deadline.saturating_duration_since(Instant::now())),
                );
            }
        }
    }
}

fn fetch_inspector_ws_path(port: u16, timeout: Duration) -> Result<String> {
    let deadline = Instant::now() + timeout;
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    let mut stream = TcpStream::connect_timeout(&addr.into(), timeout)?;
    stream.set_write_timeout(Some(timeout))?;
    let req =
        format!("GET /json/list HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes())?;
    stream.flush()?;

    let body = read_http_body(InspectorResponse { stream, deadline })?;
    let body_str = std::str::from_utf8(&body).context("inspector /json/list body is not UTF-8")?;
    let parsed = JsonValue::parse(body_str).context("invalid JSON from /json/list")?;
    let targets = parsed
        .as_array()
        .context("expected JSON array from /json/list")?;
    for target in targets {
        if let Some(url) = target
            .get("webSocketDebuggerUrl")
            .and_then(JsonValue::as_str)
        {
            return extract_ws_path(url);
        }
    }
    bail!("no target with webSocketDebuggerUrl in /json/list")
}

struct InspectorResponse {
    stream: TcpStream,
    deadline: Instant,
}

impl Read for InspectorResponse {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(remaining))?;
        self.stream.read(buf)
    }
}

fn read_http_line(reader: &mut impl BufRead) -> Result<String> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    ensure!(
        line.ends_with("\r\n"),
        "incomplete HTTP line from inspector"
    );
    line.truncate(line.len() - 2);
    Ok(line)
}

fn read_http_body(input: impl Read) -> Result<Vec<u8>> {
    // Node's inspector may keep the socket open even after Connection: close.
    // Only a response without framing needs EOF to delimit its body.
    let mut reader = BufReader::new(input).take(MAX_HTTP_BYTES as u64 + 1);
    let status_line = read_http_line(&mut reader)?;
    ensure!(
        status_line.split_whitespace().nth(1) == Some("200"),
        "inspector /json/list returned {status_line:?}"
    );

    let mut is_chunked = false;
    let mut content_length: Option<usize> = None;
    loop {
        let line = read_http_line(&mut reader)?;
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("transfer-encoding")
                && value.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            } else if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = Some(
                    value
                        .trim()
                        .parse()
                        .context("invalid inspector Content-Length")?,
                );
            }
        }
    }

    let mut body = Vec::new();
    if is_chunked {
        loop {
            let line = read_http_line(&mut reader)?;
            let size = usize::from_str_radix(line.split(';').next().unwrap_or_default().trim(), 16)
                .context("invalid inspector chunk size")?;
            if size == 0 {
                // Consume optional trailer fields and the terminating blank line.
                while !read_http_line(&mut reader)?.is_empty() {}
                break;
            }
            ensure!(
                size <= MAX_HTTP_BYTES - body.len(),
                "inspector chunk too large"
            );
            let start = body.len();
            body.resize(start + size, 0);
            reader
                .read_exact(&mut body[start..])
                .context("truncated inspector chunk")?;
            ensure!(
                read_http_line(&mut reader)?.is_empty(),
                "missing chunk trailing CRLF"
            );
        }
    } else if let Some(len) = content_length {
        ensure!(len <= MAX_HTTP_BYTES, "inspector Content-Length too large");
        body.resize(len, 0);
        reader
            .read_exact(&mut body)
            .context("truncated HTTP body from inspector")?;
    } else {
        reader.read_to_end(&mut body)?;
    }
    ensure!(reader.limit() > 0, "inspector HTTP response too large");
    Ok(body)
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|window| window == b"\r\n\r\n")
}

fn extract_ws_path(url: &str) -> Result<String> {
    let after_scheme = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"))
        .with_context(|| format!("unexpected webSocketDebuggerUrl {url:?}"))?;
    let slash = after_scheme
        .find('/')
        .with_context(|| format!("missing path in webSocketDebuggerUrl {url:?}"))?;
    Ok(after_scheme[slash..].to_string())
}

struct WsClient {
    stream: TcpStream,
    buf: Vec<u8>,
    pos: usize,
    mask_counter: u32,
}

impl WsClient {
    fn connect(port: u16, path: &str, deadline: Instant) -> Result<Self> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        ensure!(!remaining.is_zero(), "timed out before WebSocket handshake");
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
        let mut stream = TcpStream::connect_timeout(&addr.into(), remaining)?;
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(remaining))?;
        stream.set_read_timeout(Some(remaining.min(Duration::from_millis(500))))?;

        let upgrade = format!(
            "GET {path} HTTP/1.1\r\n\
Host: 127.0.0.1:{port}\r\n\
Upgrade: websocket\r\n\
Connection: Upgrade\r\n\
Sec-WebSocket-Key: {WS_KEY}\r\n\
Sec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(upgrade.as_bytes())?;
        stream.flush()?;

        let mut buf = Vec::new();
        let mut tmp = [0u8; 4096];
        let header_end = loop {
            if Instant::now() >= deadline {
                bail!("timed out during inspector WebSocket handshake");
            }
            match stream.read(&mut tmp) {
                Ok(0) => bail!("inspector closed connection during WebSocket handshake"),
                Ok(n) => {
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(end) = find_header_end(&buf) {
                        break end;
                    }
                    ensure!(
                        buf.len() <= 64 * 1024,
                        "inspector WebSocket handshake headers too large"
                    );
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(err) => return Err(err.into()),
            }
        };

        let headers = String::from_utf8_lossy(&buf[..header_end]);
        let status_line = headers.lines().next().unwrap_or_default();
        ensure!(
            status_line.contains(" 101 "),
            "inspector WebSocket upgrade failed: {status_line:?}"
        );

        Ok(Self {
            stream,
            buf,
            pos: header_end + 4,
            mask_counter: 0x5A3C_9E17,
        })
    }

    fn send_text(&mut self, text: &str) -> Result<()> {
        self.send_frame(0x1, text.as_bytes())
    }

    fn close(mut self) {
        let _ = self.send_frame(0x8, &[]);
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }

    fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<()> {
        self.mask_counter = self
            .mask_counter
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let mask = self.mask_counter.to_be_bytes();
        let frame = encode_ws_client_frame(opcode, payload, mask);
        self.stream.write_all(&frame)?;
        self.stream.flush()?;
        Ok(())
    }

    fn read_exact_buffered(
        &mut self,
        dest: &mut [u8],
        deadline: Instant,
        check_alive: &mut impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let mut filled = 0;
        while filled < dest.len() {
            let available = self.buf.len() - self.pos;
            if available > 0 {
                let take = available.min(dest.len() - filled);
                dest[filled..filled + take].copy_from_slice(&self.buf[self.pos..self.pos + take]);
                self.pos += take;
                filled += take;
                if self.pos == self.buf.len() {
                    self.buf.clear();
                    self.pos = 0;
                }
                continue;
            }
            check_alive()?;
            let now = Instant::now();
            if now >= deadline {
                bail!("timed out waiting for Electron inspector WebSocket message");
            }
            let remaining = deadline.saturating_duration_since(now);
            self.stream
                .set_read_timeout(Some(remaining.min(Duration::from_millis(250))))?;
            let mut tmp = [0u8; 4096];
            match self.stream.read(&mut tmp) {
                Ok(0) => bail!("inspector WebSocket closed unexpectedly"),
                Ok(n) => {
                    self.buf.extend_from_slice(&tmp[..n]);
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(err) => return Err(err.into()),
            }
        }
        Ok(())
    }

    fn recv_text(
        &mut self,
        deadline: Instant,
        check_alive: &mut impl FnMut() -> Result<()>,
    ) -> Result<String> {
        let mut message = Vec::new();
        let mut in_fragment = false;
        loop {
            let mut header = [0u8; 2];
            self.read_exact_buffered(&mut header, deadline, check_alive)?;
            let fin = (header[0] & 0x80) != 0;
            let opcode = header[0] & 0x0F;
            let masked = (header[1] & 0x80) != 0;
            let len7 = header[1] & 0x7F;
            let payload_len: usize = match len7 {
                0..=125 => usize::from(len7),
                126 => {
                    let mut ext = [0u8; 2];
                    self.read_exact_buffered(&mut ext, deadline, check_alive)?;
                    usize::from(u16::from_be_bytes(ext))
                }
                127 => {
                    let mut ext = [0u8; 8];
                    self.read_exact_buffered(&mut ext, deadline, check_alive)?;
                    let len64 = u64::from_be_bytes(ext);
                    usize::try_from(len64).context("WebSocket frame too large")?
                }
                _ => unreachable!(),
            };
            ensure!(
                payload_len <= MAX_WS_FRAME_BYTES,
                "WebSocket frame exceeds {MAX_WS_FRAME_BYTES} byte limit"
            );
            let mask_key = if masked {
                let mut key = [0u8; 4];
                self.read_exact_buffered(&mut key, deadline, check_alive)?;
                Some(key)
            } else {
                None
            };
            let mut payload = vec![0u8; payload_len];
            self.read_exact_buffered(&mut payload, deadline, check_alive)?;
            if let Some(key) = mask_key {
                for (index, byte) in payload.iter_mut().enumerate() {
                    *byte ^= key[index & 3];
                }
            }

            match opcode {
                0x9 => {
                    // Ping -> reply with Pong
                    self.send_frame(0xA, &payload)?;
                }
                0xA => {
                    // Pong -> ignore
                }
                0x8 => {
                    bail!("inspector WebSocket closed by peer");
                }
                0x1 | 0x2 => {
                    ensure!(
                        !in_fragment,
                        "unexpected new WebSocket frame inside fragment"
                    );
                    message.extend_from_slice(&payload);
                    if fin {
                        return String::from_utf8(message)
                            .context("inspector WebSocket message is not valid UTF-8");
                    }
                    in_fragment = true;
                }
                0x0 => {
                    ensure!(in_fragment, "unexpected WebSocket continuation frame");
                    message.extend_from_slice(&payload);
                    if fin {
                        return String::from_utf8(message)
                            .context("inspector WebSocket message is not valid UTF-8");
                    }
                }
                other => bail!("unsupported WebSocket opcode 0x{other:x}"),
            }
        }
    }
}

fn encode_ws_client_frame(opcode: u8, payload: &[u8], mask: [u8; 4]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + 14);
    frame.push(0x80 | (opcode & 0x0F));
    let len = payload.len();
    if len <= 125 {
        frame.push(0x80 | (len as u8));
    } else if len <= u16::MAX as usize {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(len as u64).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    for (index, &byte) in payload.iter().enumerate() {
        frame.push(byte ^ mask[index & 3]);
    }
    frame
}

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Debug, Clone, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    fn parse(input: &str) -> Result<Self> {
        let mut parser = JsonParser {
            bytes: input.as_bytes(),
            pos: 0,
        };
        let value = parser.parse_value()?;
        parser.skip_ws();
        ensure!(
            parser.pos == parser.bytes.len(),
            "trailing characters in JSON at byte {}",
            parser.pos
        );
        Ok(value)
    }

    fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    fn as_u64(&self) -> Option<u64> {
        match self {
            JsonValue::Number(n) if *n >= 0.0 && n.fract() == 0.0 => Some(*n as u64),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> Result<u8> {
        let b = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| anyhow!("unexpected end of JSON"))?;
        self.pos += 1;
        Ok(b)
    }

    fn parse_value(&mut self) -> Result<JsonValue> {
        self.skip_ws();
        match self
            .peek()
            .ok_or_else(|| anyhow!("unexpected end of JSON"))?
        {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => Ok(JsonValue::String(self.parse_string()?)),
            b't' => {
                self.expect_literal(b"true")?;
                Ok(JsonValue::Bool(true))
            }
            b'f' => {
                self.expect_literal(b"false")?;
                Ok(JsonValue::Bool(false))
            }
            b'n' => {
                self.expect_literal(b"null")?;
                Ok(JsonValue::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => bail!("unexpected byte 0x{other:02x} in JSON at {}", self.pos),
        }
    }

    fn expect_literal(&mut self, lit: &[u8]) -> Result<()> {
        ensure!(
            self.bytes[self.pos..].starts_with(lit),
            "expected literal in JSON at {}",
            self.pos
        );
        self.pos += lit.len();
        Ok(())
    }

    fn parse_object(&mut self) -> Result<JsonValue> {
        self.pos += 1; // '{'
        self.skip_ws();
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            ensure!(self.peek() == Some(b'"'), "expected JSON object key");
            let key = self.parse_string()?;
            self.skip_ws();
            ensure!(self.next_byte()? == b':', "expected ':' after JSON key");
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_ws();
            match self.next_byte()? {
                b',' => continue,
                b'}' => break,
                other => bail!("expected ',' or '}}' in JSON object, got 0x{other:02x}"),
            }
        }
        Ok(JsonValue::Object(entries))
    }

    fn parse_array(&mut self) -> Result<JsonValue> {
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.next_byte()? {
                b',' => continue,
                b']' => break,
                other => bail!("expected ',' or ']' in JSON array, got 0x{other:02x}"),
            }
        }
        Ok(JsonValue::Array(items))
    }

    fn parse_string(&mut self) -> Result<String> {
        ensure!(self.next_byte()? == b'"', "expected '\"'");
        let mut out = String::new();
        loop {
            let b = self.next_byte()?;
            if b == b'"' {
                return Ok(out);
            }
            if b == b'\\' {
                let esc = self.next_byte()?;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{08}'),
                    b'f' => out.push('\u{0C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            ensure!(
                                self.next_byte()? == b'\\' && self.next_byte()? == b'u',
                                "expected low surrogate in JSON string"
                            );
                            let low = self.parse_hex4()?;
                            ensure!(
                                (0xDC00..=0xDFFF).contains(&low),
                                "invalid low surrogate in JSON string"
                            );
                            let combined = 0x10000
                                + (((u32::from(code) - 0xD800) << 10) | (u32::from(low) - 0xDC00));
                            let ch = char::from_u32(combined).context("invalid unicode scalar")?;
                            out.push(ch);
                        } else {
                            let ch = char::from_u32(u32::from(code))
                                .context("invalid unicode escape")?;
                            out.push(ch);
                        }
                    }
                    other => bail!("invalid JSON escape \\0x{other:02x}"),
                }
            } else if b < 0x80 {
                out.push(b as char);
            } else {
                // Multi-byte UTF-8 sequence starting at pos - 1
                let start = self.pos - 1;
                let rest = std::str::from_utf8(&self.bytes[start..])
                    .context("invalid UTF-8 in JSON string")?;
                let ch = rest.chars().next().context("unexpected EOF in UTF-8")?;
                out.push(ch);
                self.pos = start + ch.len_utf8();
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u16> {
        ensure!(self.pos + 4 <= self.bytes.len(), "truncated \\u escape");
        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])?;
        self.pos += 4;
        u16::from_str_radix(hex, 16).context("invalid \\u hex escape")
    }

    fn parse_number(&mut self) -> Result<JsonValue> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if matches!(b, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos])?;
        let num: f64 = slice
            .parse()
            .with_context(|| format!("invalid JSON number {slice:?}"))?;
        Ok(JsonValue::Number(num))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::sync::{Arc, Mutex};

    #[test]
    fn font_stack_quotes_custom_names_and_preserves_generics() {
        assert_eq!(
            format_font_stack("IntelHY", SANS_FALLBACK),
            r#""IntelHY", system-ui, -apple-system, "Segoe UI", sans-serif"#
        );
        assert_eq!(
            format_font_stack("JetBrains Mono, sans-serif, 'PingFang SC'", MONO_FALLBACK),
            r#""JetBrains Mono", sans-serif, "PingFang SC", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"#
        );
    }

    #[test]
    fn build_css_contains_expected_variables_and_scale_math() {
        let cfg = Config::default();
        let css = build_css(&cfg.font);
        assert!(css.contains(r#"--font-sans: "HYTangMeiRen", "HYTangMeiRen 55W", system-ui, -apple-system, "Segoe UI", sans-serif !important;"#));
        assert!(css.contains(r#"--font-mono: "IntelHY", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace !important;"#));
        for name in [
            "--default-font-family",
            "--vscode-font-family",
            "--sdk-font-family",
        ] {
            assert!(css.contains(&format!(r#"{name}: "HYTangMeiRen", "HYTangMeiRen 55W","#)));
        }
        for name in [
            "--default-mono-font-family",
            "--editor-font-family",
            "--vscode-editor-font-family",
            "--sdk-font-family-mono",
        ] {
            assert!(css.contains(&format!(r#"{name}: "IntelHY","#)));
        }
        assert!(css.contains("--app-font-scale: 0.928571 !important;"));
        assert!(css.contains("--font-size: 13px !important;"));
        assert!(css.contains("html, body, body[data-agy-font]"));
        assert!(css.contains("font-family: var(--font-sans) !important;"));
        assert!(css.contains(r#"body[data-agy-font="google-sans"],"#));
        assert!(css.contains(r#"body[data-agy-font="google-sans"] :where(.font-sans)"#));
        assert!(css.contains("--font-weight-light: 300 !important;"));
        assert!(css.contains("--font-weight-normal: 400 !important;"));
        assert!(css.contains("--font-weight-medium: 500 !important;"));
        assert!(css.contains("--font-weight-semibold: 600 !important;"));
        assert!(css.contains("--font-weight-bold: 700 !important;"));
        assert!(css.contains("--font-weight-black: 900 !important;"));
        assert!(css.contains("--agy-gsf-bold-wght: 600 !important;"));
        assert!(css.contains("--agy-gsf-fvs: normal !important;"));
        assert!(css.contains("--agy-gsf-italic: italic !important;"));
        assert!(css.contains("font-variation-settings: normal !important;"));
        assert!(css.contains("font-variant-ligatures: normal !important;"));
        assert!(css.contains(r#"body[data-agy-font="google-sans"] :is(h1, h2, h3, h4, h5, h6)"#));

        let custom = Config::parse(
            "[font]\nfamily = \"Inter\"\nmono_family = \"Cascadia Code\"\nsize = 14\n",
        )
        .unwrap();
        let custom_css = build_css(&custom.font);
        assert!(custom_css.contains(r#"--font-sans: "Inter""#));
        assert!(custom_css.contains(r#"--font-mono: "Cascadia Code""#));
        assert!(custom_css.contains("--app-font-scale: 1 !important;"));
        assert!(custom_css.contains("--font-size: 14px !important;"));
    }

    #[test]
    fn json_escape_and_parser_round_trip() {
        let original = "line1\n\"quoted\"\\slash\t\u{2028}中文";
        let escaped = json_escape(original);
        assert!(escaped.contains("\\u2028"));
        let parsed = JsonValue::parse(&escaped).unwrap();
        assert_eq!(parsed.as_str(), Some(original));
    }

    #[test]
    fn ws_client_frame_encoding_masks_small_and_medium_payloads() {
        let mask = [0x12, 0x34, 0x56, 0x78];
        let small = encode_ws_client_frame(0x1, b"hello", mask);
        assert_eq!(small[0], 0x81);
        assert_eq!(small[1], 0x80 | 5);
        assert_eq!(&small[2..6], &mask);
        let decoded: Vec<u8> = small[6..]
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ mask[i & 3])
            .collect();
        assert_eq!(decoded, b"hello");

        let medium_payload = vec![b'a'; 300];
        let medium = encode_ws_client_frame(0x1, &medium_payload, mask);
        assert_eq!(medium[0], 0x81);
        assert_eq!(medium[1], 0x80 | 126);
        assert_eq!(u16::from_be_bytes([medium[2], medium[3]]), 300);
        assert_eq!(&medium[4..8], &mask);
        let decoded_medium: Vec<u8> = medium[8..]
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ mask[i & 3])
            .collect();
        assert_eq!(decoded_medium, medium_payload);
    }

    #[test]
    fn chunked_http_decoding_and_ws_path_extraction() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        let body = read_http_body(&raw[..]).unwrap();
        assert_eq!(body, b"hello world");
        assert_eq!(
            extract_ws_path("ws://127.0.0.1:9229/abc-123").unwrap(),
            "/abc-123"
        );
    }

    #[test]
    fn inspector_http_framing_handles_partial_reads_and_rejects_truncation() {
        struct Bytewise<'a>(&'a [u8]);
        impl Read for Bytewise<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let n = buf.len().min(1);
                self.0.read(&mut buf[..n])
            }
        }

        for raw in [
            "HTTP/1.0 200 OK\r\ncontent-length: 2\r\n\r\n[]extra",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1;ext=x\r\n[\r\n1\r\n]\r\n0\r\nX-Trailer: ok\r\n\r\n",
            "HTTP/1.0 200 OK\r\n\r\n[]",
        ] {
            assert_eq!(read_http_body(Bytewise(raw.as_bytes())).unwrap(), b"[]");
        }
        for raw in [
            "HTTP/1.0 200 OK\r\nContent-Length: 3\r\n\r\n[]",
            "HTTP/1.0 200 OK\r\nContent-Length: bad\r\n\r\n[]",
            "HTTP/1.0 200 OK\r\nContent-Length: 999999999\r\n\r\n[]",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n[]\r\n0\r\n",
            "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\n",
        ] {
            assert!(read_http_body(raw.as_bytes()).is_err(), "{raw:?}");
        }
    }

    fn read_client_ws_frame(stream: &mut TcpStream) -> (u8, Vec<u8>) {
        let mut hdr = [0u8; 2];
        stream.read_exact(&mut hdr).unwrap();
        let opcode = hdr[0] & 0x0F;
        let masked = (hdr[1] & 0x80) != 0;
        assert!(masked, "client WS frames must be masked");
        let len7 = hdr[1] & 0x7F;
        let len = match len7 {
            0..=125 => usize::from(len7),
            126 => {
                let mut ext = [0u8; 2];
                stream.read_exact(&mut ext).unwrap();
                usize::from(u16::from_be_bytes(ext))
            }
            127 => {
                let mut ext = [0u8; 8];
                stream.read_exact(&mut ext).unwrap();
                usize::try_from(u64::from_be_bytes(ext)).unwrap()
            }
            _ => unreachable!(),
        };
        let mut mask = [0u8; 4];
        stream.read_exact(&mut mask).unwrap();
        let mut payload = vec![0u8; len];
        stream.read_exact(&mut payload).unwrap();
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= mask[i & 3];
        }
        (opcode, payload)
    }

    fn write_server_ws_frame(stream: &mut TcpStream, fin: bool, opcode: u8, payload: &[u8]) {
        let mut out = Vec::with_capacity(payload.len() + 10);
        out.push((if fin { 0x80 } else { 0 }) | (opcode & 0x0F));
        let len = payload.len();
        if len <= 125 {
            out.push(len as u8);
        } else if len <= u16::MAX as usize {
            out.push(126);
            out.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            out.push(127);
            out.extend_from_slice(&(len as u64).to_be_bytes());
        }
        out.extend_from_slice(payload);
        stream.write_all(&out).unwrap();
        stream.flush().unwrap();
    }

    const PAUSED_CHILD: &str = "OH_MY_ANTIGRAVITY_TEST_PAUSED_CHILD";

    fn inject_with_test_child(port: u16, timeout: Duration) -> Result<()> {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "font::tests::inspector_timeout_reaps_paused_child",
            ])
            .env(PAUSED_CHILD, "1")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let result = inject_via_inspector(port, &mut child, &Config::default().font, timeout);
        let exited = child.try_wait().unwrap().is_some();
        if !exited {
            child.kill().unwrap();
            child.wait().unwrap();
        }
        assert_eq!(
            exited,
            result.is_err(),
            "unexpected child state for {result:?}"
        );
        result
    }

    #[test]
    fn inspector_timeout_reaps_paused_child() {
        // The nested test process stands in for the detached desktop process.
        if std::env::var_os(PAUSED_CHILD).is_some() {
            thread::sleep(Duration::from_secs(10));
            return;
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let err = inject_with_test_child(port, Duration::from_millis(200))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("timed out waiting for Electron inspector"),
            "{err}"
        );
    }

    #[test]
    fn loopback_mock_inspector_injects_css_handles_ping_fragments_and_resumes() {
        let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let captured_expr = Arc::new(Mutex::new(String::new()));
        let resumed = Arc::new(Mutex::new(false));
        let captured_clone = Arc::clone(&captured_expr);
        let resumed_clone = Arc::clone(&resumed);

        let server = thread::spawn(move || {
            // Connection 1: GET /json/list (chunked)
            let (mut http, _) = listener.accept().unwrap();
            let mut req_buf = [0u8; 1024];
            let n = http.read(&mut req_buf).unwrap();
            let req_str = String::from_utf8_lossy(&req_buf[..n]);
            assert!(req_str.starts_with("GET /json/list HTTP/1.1"));
            let json = format!(
                r#"[{{"id":"target-1","type":"node","webSocketDebuggerUrl":"ws://127.0.0.1:{port}/target-1"}}]"#
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n{:x}\r\n{json}\r\n0\r\n\r\n",
                json.len()
            );
            http.write_all(resp.as_bytes()).unwrap();
            // Keep HTTP open until the client recognizes the final chunk.
            let (mut ws, _) = listener.accept().unwrap();
            drop(http);
            let mut hs_buf = [0u8; 1024];
            let n = ws.read(&mut hs_buf).unwrap();
            let hs_str = String::from_utf8_lossy(&hs_buf[..n]);
            assert!(hs_str.starts_with("GET /target-1 HTTP/1.1"));
            // Coalesce HTTP 101 + an immediate server Ping frame in the same write!
            let mut first_packet = b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n".to_vec();
            first_packet.extend_from_slice(&[0x89, 0x04, b'p', b'i', b'n', b'g']);
            ws.write_all(&first_packet).unwrap();
            ws.flush().unwrap();

            // Expect Debugger.enable (id 1) and Runtime.runIfWaitingForDebugger (id 2)
            let (op1, msg1) = read_client_ws_frame(&mut ws);
            assert_eq!(op1, 0x1);
            assert!(String::from_utf8(msg1).unwrap().contains("Debugger.enable"));
            let (op2, msg2) = read_client_ws_frame(&mut ws);
            assert_eq!(op2, 0x1);
            assert!(
                String::from_utf8(msg2)
                    .unwrap()
                    .contains("Runtime.runIfWaitingForDebugger")
            );

            // Expect Pong for our coalesced Ping, then send fragmented Debugger.paused event
            let (op_pong, pong_data) = read_client_ws_frame(&mut ws);
            assert_eq!(op_pong, 0xA);
            assert_eq!(pong_data, b"ping");

            let paused = r#"{"method":"Debugger.paused","params":{"reason":"Break on start","callFrames":[{"callFrameId":"frame-0"}]}}"#;
            let (p1, p2) = paused.split_at(paused.len() / 2);
            write_server_ws_frame(&mut ws, false, 0x1, p1.as_bytes());
            write_server_ws_frame(&mut ws, true, 0x0, p2.as_bytes());

            // Expect Debugger.evaluateOnCallFrame (id 3)
            let (op3, msg3) = read_client_ws_frame(&mut ws);
            assert_eq!(op3, 0x1);
            let eval_msg = JsonValue::parse(&String::from_utf8(msg3).unwrap()).unwrap();
            assert_eq!(eval_msg.get("id").and_then(JsonValue::as_u64), Some(3));
            assert_eq!(
                eval_msg.get("method").and_then(JsonValue::as_str),
                Some("Debugger.evaluateOnCallFrame")
            );
            let params = eval_msg.get("params").unwrap();
            assert_eq!(
                params.get("callFrameId").and_then(JsonValue::as_str),
                Some("frame-0")
            );
            *captured_clone.lock().unwrap() = params
                .get("expression")
                .and_then(JsonValue::as_str)
                .unwrap()
                .to_string();

            let eval_reply = r#"{"id":3,"result":{"result":{"type":"string","value":"ok"}}}"#;
            write_server_ws_frame(&mut ws, true, 0x1, eval_reply.as_bytes());

            // Expect Debugger.resume (id 4)
            let (op4, msg4) = read_client_ws_frame(&mut ws);
            assert_eq!(op4, 0x1);
            let resume_msg = JsonValue::parse(&String::from_utf8(msg4).unwrap()).unwrap();
            assert_eq!(resume_msg.get("id").and_then(JsonValue::as_u64), Some(4));
            assert_eq!(
                resume_msg.get("method").and_then(JsonValue::as_str),
                Some("Debugger.resume")
            );
            *resumed_clone.lock().unwrap() = true;
            let resume_reply = r#"{"id":4,"result":{}}"#;
            write_server_ws_frame(&mut ws, true, 0x1, resume_reply.as_bytes());
        });

        inject_with_test_child(port, Duration::from_secs(5)).unwrap();
        server.join().unwrap();

        let expr = captured_expr.lock().unwrap();
        assert!(expr.contains("HYTangMeiRen 55W"));
        assert!(expr.contains("IntelHY"));
        assert!(expr.contains("--app-font-scale: 0.928571"));
        assert!(expr.contains("--font-size: 13px"));
        assert!(expr.contains("web-contents-created"));
        assert!(expr.contains("session.defaultSession"));
        assert!(expr.contains("insp.close()"));
        assert!(*resumed.lock().unwrap());
    }

    #[test]
    fn loopback_mock_inspector_reaps_child_on_eval_exception() {
        let err = mock_inspector_failure(true);
        assert!(err.contains("Error: boom"), "unexpected error: {err}");
    }

    #[test]
    fn loopback_mock_inspector_reaps_child_on_resume_error() {
        let err = mock_inspector_failure(false);
        assert!(err.contains("Debugger.resume failed: rejected"), "{err}");
    }

    fn mock_inspector_failure(fail_eval: bool) -> String {
        let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();

        let server = thread::spawn(move || {
            let (mut http, _) = listener.accept().unwrap();
            let mut req_buf = [0u8; 1024];
            let _ = http.read(&mut req_buf).unwrap();
            let json =
                format!(r#"[{{"id":"t1","webSocketDebuggerUrl":"ws://127.0.0.1:{port}/t1"}}]"#);
            let resp = format!(
                "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n{json}",
                json.len()
            );
            http.write_all(resp.as_bytes()).unwrap();
            let (mut ws, _) = listener.accept().unwrap();
            drop(http);
            let mut hs_buf = [0u8; 1024];
            let _ = ws.read(&mut hs_buf).unwrap();
            ws.write_all(
                b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n",
            )
            .unwrap();
            ws.flush().unwrap();

            let _ = read_client_ws_frame(&mut ws); // Debugger.enable
            let _ = read_client_ws_frame(&mut ws); // Runtime.runIfWaitingForDebugger

            // Send Debugger.paused with empty callFrames -> triggers Runtime.evaluate fallback
            let paused = r#"{"method":"Debugger.paused","params":{"callFrames":[]}}"#;
            write_server_ws_frame(&mut ws, true, 0x1, paused.as_bytes());

            let (_, msg3) = read_client_ws_frame(&mut ws);
            assert!(
                String::from_utf8(msg3)
                    .unwrap()
                    .contains("Runtime.evaluate")
            );
            if fail_eval {
                let exc_reply = r#"{"id":3,"result":{"exceptionDetails":{"text":"Uncaught","exception":{"description":"Error: boom"}}}}"#;
                write_server_ws_frame(&mut ws, true, 0x1, exc_reply.as_bytes());
                // The launcher must not resume a failed injection before cleanup.
                assert_eq!(ws.read(&mut [0u8; 1]).unwrap(), 0);
            } else {
                write_server_ws_frame(
                    &mut ws,
                    true,
                    0x1,
                    br#"{"id":3,"result":{"result":{"value":"ok"}}}"#,
                );
                let (_, msg4) = read_client_ws_frame(&mut ws);
                assert!(String::from_utf8(msg4).unwrap().contains("Debugger.resume"));
                write_server_ws_frame(
                    &mut ws,
                    true,
                    0x1,
                    br#"{"id":4,"error":{"message":"rejected"}}"#,
                );
            }
        });

        let err = inject_with_test_child(port, Duration::from_secs(5))
            .unwrap_err()
            .to_string();
        server.join().unwrap();
        err
    }
}
