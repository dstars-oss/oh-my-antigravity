use anyhow::{Context, Result, anyhow, bail, ensure};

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
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn parse(input: &str) -> Result<Self> {
        Self::parse_with_options(input, false)
    }

    pub fn parse_jsonc(input: &str) -> Result<Self> {
        let stripped = strip_jsonc_comments(input)?;
        Self::parse_with_options(&stripped, true)
    }

    fn parse_with_options(input: &str, allow_trailing_commas: bool) -> Result<Self> {
        let input = input.strip_prefix('\u{feff}').unwrap_or(input);
        let mut parser = JsonParser {
            bytes: input.as_bytes(),
            pos: 0,
            allow_trailing_commas,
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

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, JsonValue)]> {
        match self {
            JsonValue::Object(entries) => Some(entries.as_slice()),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            JsonValue::Number(n) if *n >= 0.0 && n.fract() == 0.0 => Some(*n as u64),
            _ => None,
        }
    }
}

fn strip_jsonc_comments(input: &str) -> Result<String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let mut in_string = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            out.push(b);
            if b == b'\\' && i + 1 < bytes.len() {
                i += 1;
                out.push(bytes[i]);
            } else if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }

        if b == b'"' {
            in_string = true;
            out.push(b);
            i += 1;
            continue;
        }

        if b == b'/' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'/' => {
                    i += 2;
                    while i < bytes.len() && bytes[i] != b'\n' {
                        i += 1;
                    }
                    continue;
                }
                b'*' => {
                    i += 2;
                    let mut closed = false;
                    while i + 1 < bytes.len() {
                        if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                            i += 2;
                            closed = true;
                            break;
                        }
                        if bytes[i] == b'\n' {
                            out.push(b'\n');
                        }
                        i += 1;
                    }
                    ensure!(closed, "unterminated block comment in JSONC");
                    continue;
                }
                _ => {}
            }
        }

        out.push(b);
        i += 1;
    }

    String::from_utf8(out).context("invalid UTF-8 after stripping JSONC comments")
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    allow_trailing_commas: bool,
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
            if self.allow_trailing_commas && self.peek() == Some(b'}') {
                self.pos += 1;
                break;
            }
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
            self.skip_ws();
            if self.allow_trailing_commas && self.peek() == Some(b']') {
                self.pos += 1;
                break;
            }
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

    #[test]
    fn jsonc_supports_comments_and_trailing_commas_while_preserving_strings() {
        let raw = r#"
        // leading comment
        {
          "name": "demo", /* inline comment */
          "url": "https://example.com//not-a-comment",
          "items": [
            "a",
            "b",
          ],
        }
        "#;
        let parsed = JsonValue::parse_jsonc(raw).unwrap();
        assert_eq!(parsed.get("name").and_then(JsonValue::as_str), Some("demo"));
        assert_eq!(
            parsed.get("url").and_then(JsonValue::as_str),
            Some("https://example.com//not-a-comment")
        );
        assert_eq!(
            parsed
                .get("items")
                .and_then(JsonValue::as_array)
                .map(<[JsonValue]>::len),
            Some(2)
        );
        assert!(JsonValue::parse(raw).is_err());
    }
}
