//! Values as GLib writes them: what comes from D-Bus and from dconf. JSON is close enough to be read the same way.

/// Numbers of every size are one kind, texts and object paths as well, and what is packed in a variant is unpacked.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    None,
    Bool(bool),
    Int(i64),
    Real(f64),
    Text(String),
    /// An array or a tuple.
    List(Vec<Value>),
    Map(Vec<(Value, Value)>),
}
impl Value {
    pub fn parse(text: &str) -> Option<Value> {
        let mut r = Reader { text, at: 0 };
        let v = r.value()?;
        r.space();
        (r.at == text.len()).then_some(v)
    }
    /// What a dictionary has under this name.
    pub fn get(&self, name: &str) -> &Value {
        let Value::Map(m) = self else { return &Value::None };
        m.iter().find(|(k, _)| k.text() == name).map_or(&Value::None, |(_, v)| v)
    }
    pub fn at(&self, i: usize) -> &Value {
        self.list().get(i).unwrap_or(&Value::None)
    }
    /// Empty without a text.
    pub fn text(&self) -> &str {
        if let Value::Text(s) = self {
            s
        } else {
            ""
        }
    }
    pub fn int(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Real(f) => Some(*f as i64),
            _ => None,
        }
    }
    pub fn on(&self) -> bool {
        *self == Value::Bool(true)
    }
    pub fn list(&self) -> &[Value] {
        if let Value::List(l) = self {
            l
        } else {
            &[]
        }
    }
    pub fn map(&self) -> &[(Value, Value)] {
        if let Value::Map(m) = self {
            m
        } else {
            &[]
        }
    }
    /// Changes or adds an entry of a dictionary.
    pub fn set(&mut self, name: &str, v: Value) {
        if !matches!(self, Value::Map(_)) {
            *self = Value::Map(vec![]);
        }
        if let Value::Map(m) = self {
            match m.iter_mut().find(|(k, _)| k.text() == name) {
                Some(e) => e.1 = v,
                None => m.push((Value::Text(name.into()), v)),
            }
        }
    }
    pub fn json(&self) -> String {
        let all = |l: Vec<String>, a: &str, b: &str| format!("{a}{}{b}", l.join(","));
        match self {
            Value::None => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Real(f) => f.to_string(),
            Value::Text(s) => {
                let mut out = String::from("\"");
                for c in s.chars() {
                    match c {
                        '"' | '\\' => out.extend(['\\', c]),
                        c if c < ' ' => out += &format!("\\u{:04x}", c as u32),
                        c => out.push(c),
                    }
                }
                out + "\""
            }
            Value::List(l) => all(l.iter().map(Value::json).collect(), "[", "]"),
            Value::Map(m) => all(m.iter().map(|(k, v)| format!("{}:{}", k.json(), v.json())).collect(), "{", "}"),
        }
    }
}
/// Any text in GLib's notation.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\0', "").replace('\\', "\\\\").replace('\'', "\\'").replace('\n', "\\n"))
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}
impl Reader<'_> {
    fn space(&mut self) {
        self.at += self.rest().len() - self.rest().trim_start().len();
    }
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }
    fn eat(&mut self, c: char) -> bool {
        self.space();
        let yes = self.rest().starts_with(c);
        self.at += if yes { c.len_utf8() } else { 0 };
        yes
    }
    /// Letters, digits and signs up to the next separator.
    fn word(&mut self) -> &str {
        let from = self.at;
        self.at += self.rest().find(|c: char| !(c.is_ascii_alphanumeric() || "+-._".contains(c))).unwrap_or(self.rest().len());
        &self.text[from..self.at]
    }
    fn value(&mut self) -> Option<Value> {
        self.space();
        match self.rest().chars().next()? {
            '@' => {
                // a type before its value
                self.at += self.rest().find(' ')?;
                self.value()
            }
            '<' => {
                self.at += 1;
                let v = self.value()?;
                self.eat('>').then_some(v)
            }
            '\'' | '"' => self.string().map(Value::Text),
            '[' => self.all(']').map(Value::List),
            '(' => self.all(')').map(Value::List),
            '{' => {
                self.at += 1;
                let mut m = vec![];
                while !self.eat('}') {
                    let k = self.value()?;
                    if !self.eat(':') {
                        return None;
                    }
                    m.push((k, self.value()?));
                    self.eat(',');
                }
                Some(Value::Map(m))
            }
            _ => {
                let word = self.word().to_owned();
                match word.as_str() {
                    "true" => Some(Value::Bool(true)),
                    "false" => Some(Value::Bool(false)),
                    "null" | "nothing" => Some(Value::None),
                    "b" => self.string().map(Value::Text), // bytes that are a text
                    "" => None,
                    w if w.starts_with("0x") => i64::from_str_radix(&w[2..], 16).ok().map(Value::Int),
                    w if w.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c)) => {
                        w.parse().map(Value::Int).or_else(|_| w.parse().map(Value::Real)).ok()
                    }
                    _ => self.value(), // uint32, objectpath, just
                }
            }
        }
    }
    fn all(&mut self, end: char) -> Option<Vec<Value>> {
        self.at += 1;
        let mut l = vec![];
        while !self.eat(end) {
            l.push(self.value()?);
            self.eat(',');
        }
        Some(l)
    }
    fn string(&mut self) -> Option<String> {
        let mut c = self.text[self.at..].char_indices();
        let end = c.next()?.1;
        let mut out = String::new();
        while let Some((i, x)) = c.next() {
            match x {
                x if x == end => {
                    self.at += i + x.len_utf8();
                    return Some(out);
                }
                '\\' => match c.next()?.1 {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    u @ ('u' | 'U') => {
                        let hex: String = c.by_ref().take(if u == 'u' { 4 } else { 8 }).map(|c| c.1).collect();
                        out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?).unwrap_or('\u{fffd}'));
                    }
                    x => out.push(x),
                },
                x => out.push(x),
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_the_phone_says() {
        let v = Value::parse(
            "([(objectpath '/a/b', {'Name': <'it\\'s \\u00e9 \"x\"'>, 'On': <true>, 'Strength': <byte 0x2a>, 'Tags': <@as []>}), ('/c', {})], uint32 7, -3, 2.5)",
        )
        .unwrap();
        let first = v.at(0).at(0);
        assert_eq!((first.at(0).text(), first.at(1).get("Name").text()), ("/a/b", "it's é \"x\""));
        assert!(first.at(1).get("On").on() && first.at(1).get("Tags") == &Value::List(vec![]) && first.at(1).get("No") == &Value::None);
        assert_eq!(
            (first.at(1).get("Strength").int(), v.at(1).int(), v.at(2).int(), v.at(3)),
            (Some(42), Some(7), Some(-3), &Value::Real(2.5))
        );
        assert_eq!(Value::parse("[b'/run/media', b\"it's\"]").unwrap().at(1).text(), "it's");
        for bad in ["", "[1", "{1}", "'a", "1 2", "<1", "uint32", "{'a' 1}"] {
            assert_eq!(Value::parse(bad), None, "{bad}");
        }
    }
    #[test]
    fn texts_and_json_survive() {
        for s in ["it's a \\ name", "Zoë 🐧\nnew", "\"", ""] {
            assert_eq!(Value::parse(&quote(s)).unwrap().text(), s);
            let json = Value::Text(s.into()).json();
            assert_eq!(Value::parse(&json).unwrap().text(), s, "{json}");
        }
        let json = r#"{"a":[1,2.5,null,true],"b":{"c":"x"}}"#;
        let mut v = Value::parse(json).unwrap();
        assert_eq!(v.json(), json);
        v.set("a", Value::Int(1));
        v.set("d", Value::Bool(false));
        assert_eq!(v.json(), r#"{"a":1,"b":{"c":"x"},"d":false}"#);
    }
}
