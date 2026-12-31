//! The little JSON the engine reads itself: the header of a tajweed scheme. The crate takes no
//! dependency for it.

/// A JSON value. An object keeps the order of its file.
#[derive(Debug, PartialEq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

/// How deep a value may stand in others.
const MAX_DEPTH: u32 = 32;

impl Value {
    /// The value `text` holds, or `None` when it is not one JSON value.
    pub fn parse(text: &str) -> Option<Value> {
        let mut p = Parser { s: text, at: 0 };
        let v = p.value(0)?;
        p.space();
        (p.at == text.len()).then_some(v)
    }
    /// The value of an object's key.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.object().iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn object(&self) -> &[(String, Value)] {
        match self {
            Value::Object(o) => o,
            _ => &[],
        }
    }
    #[cfg(test)]
    pub fn array(&self) -> &[Value] {
        match self {
            Value::Array(a) => a,
            _ => &[],
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }
}

struct Parser<'a> {
    s: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.at).copied()
    }
    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let found = self.peek() == Some(c);
        if found {
            self.at += 1;
        }
        found
    }
    fn value(&mut self, depth: u32) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.space();
        match self.peek()? {
            b'"' => self.string().map(Value::String),
            b'[' => {
                self.at += 1;
                let mut a = Vec::new();
                if self.eat(b']') {
                    return Some(Value::Array(a));
                }
                loop {
                    a.push(self.value(depth + 1)?);
                    if !self.eat(b',') {
                        return self.eat(b']').then_some(Value::Array(a));
                    }
                }
            }
            b'{' => {
                self.at += 1;
                let mut o = Vec::new();
                if self.eat(b'}') {
                    return Some(Value::Object(o));
                }
                loop {
                    self.space();
                    let key = self.string()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    o.push((key, self.value(depth + 1)?));
                    if !self.eat(b',') {
                        return self.eat(b'}').then_some(Value::Object(o));
                    }
                }
            }
            _ => self.word(),
        }
    }
    fn word(&mut self) -> Option<Value> {
        let rest = &self.s[self.at..];
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c))).unwrap_or(rest.len());
        let word = &rest[..end];
        self.at += end;
        match word {
            "null" => Some(Value::Null),
            "true" => Some(Value::Bool(true)),
            "false" => Some(Value::Bool(false)),
            _ if word.starts_with(|c: char| c == '-' || c.is_ascii_digit()) => word.parse().ok().map(Value::Number),
            _ => None,
        }
    }
    fn hex(&mut self) -> Option<u32> {
        let h = self.s.get(self.at..self.at + 4).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))?;
        self.at += 4;
        u32::from_str_radix(h, 16).ok()
    }
    fn string(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            let c = self.s[self.at..].chars().next()?;
            self.at += c.len_utf8();
            match c {
                '"' => return Some(out),
                '\\' => {
                    let e = self.peek()?;
                    self.at += 1;
                    out.push(match e {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let mut code = self.hex()?;
                            // a character past U+FFFF is written as two halves
                            if (0xd800..0xdc00).contains(&code) {
                                if !self.s[self.at..].starts_with("\\u") {
                                    return None;
                                }
                                self.at += 2;
                                let low = self.hex()?.checked_sub(0xdc00).filter(|l| *l < 0x400)?;
                                code = 0x10000 + ((code - 0xd800) << 10) + low;
                            }
                            char::from_u32(code)?
                        }
                        _ => return None,
                    });
                }
                c if c < ' ' => return None,
                c => out.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Value;

    #[test]
    fn reads_a_header() {
        let v =
            Value::parse(r#" {"a": [1, -2.5, true, null], "n": {"ar": "مد \u0041\ud83d\ude00\n"}, "e": {}} "#).unwrap();
        assert_eq!(v.get("a").unwrap().array().len(), 4);
        assert_eq!(v.get("a").unwrap().array()[1].number(), Some(-2.5));
        assert_eq!(v.get("n").unwrap().get("ar").unwrap().str(), Some("مد A😀\n"));
        assert!(v.get("e").unwrap().object().is_empty());
        let deep = "[".repeat(100) + &"]".repeat(100);
        for bad in ["", "{", "[1,]", "{\"a\":}", "{a:1}", "\"x", "1 2", "nul", "\"\\ud800\"", "\"\\x\"", deep.as_str()]
        {
            assert_eq!(Value::parse(bad), None, "{bad}");
        }
    }
}
