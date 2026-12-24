// JSON for fictional contact fixtures. Keep diagnostics independent of field values.
use super::*;
use std::collections::BTreeMap;
use std::iter::Peekable;
use std::str::Chars;

type Object = BTreeMap<String, Value>;
enum Value {
    Null,
    Bool(bool),
    Number, // Validate numbers in ignored metadata without converting them.
    Text(String),
    List(Vec<Value>),
    Map(Object),
}

const INVALID: &str = "Malformed JSON";
const METHODS: [&str; 3] = ["phones", "emails", "urls"];
const OMITTED: &str = "Omitted private or unsupported JSON fields";
// Our export needs over 10 bytes per value, so this covers any export up to 4 MiB.
const MAX_VALUES: usize = 500_000;

struct Parser<'a> {
    chars: Peekable<Chars<'a>>,
    remaining: usize,
}

impl Parser<'_> {
    fn eat(&mut self, c: char) -> bool {
        if self.chars.peek() == Some(&c) {
            self.chars.next();
            true
        } else {
            false
        }
    }

    fn space(&mut self) {
        while matches!(self.chars.peek().copied(), Some(' ' | '\n' | '\r' | '\t')) {
            self.chars.next();
        }
    }

    fn expect(&mut self, c: char) -> Res<()> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(INVALID)
        }
    }

    fn hex4(&mut self) -> Res<u32> {
        let mut n = 0;
        for _ in 0..4 {
            n = n * 16
                + self
                    .chars
                    .next()
                    .and_then(|c| c.to_digit(16))
                    .ok_or(INVALID)?;
        }
        Ok(n)
    }

    fn escape(&mut self) -> Res<char> {
        match self.chars.next().ok_or(INVALID)? {
            c @ ('"' | '/' | '\\') => Ok(c),
            'b' => Ok('\x08'),
            'f' => Ok('\x0c'),
            'n' => Ok('\n'),
            'r' => Ok('\r'),
            't' => Ok('\t'),
            'u' => {
                let mut code = self.hex4()?;
                if (0xd800..=0xdbff).contains(&code) {
                    self.expect('\\')?;
                    self.expect('u')?;
                    let low = self.hex4()?;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err(INVALID);
                    }
                    code = 0x10000 + (code - 0xd800) * 1024 + (low - 0xdc00);
                }
                char::from_u32(code).ok_or(INVALID)
            }
            _ => Err(INVALID),
        }
    }

    fn string(&mut self) -> Res<String> {
        self.expect('"')?;
        let mut value = String::new();
        loop {
            match self.chars.next().ok_or(INVALID)? {
                '"' => return Ok(value),
                '\\' => value.push(self.escape()?),
                '\0'..='\x1f' => return Err(INVALID),
                ch => value.push(ch),
            }
        }
    }

    fn digits(&mut self) -> Res<()> {
        if !matches!(self.chars.peek().copied(), Some('0'..='9')) {
            return Err(INVALID);
        }
        while matches!(self.chars.peek().copied(), Some('0'..='9')) {
            self.chars.next();
        }
        Ok(())
    }

    fn number(&mut self) -> Res<Value> {
        self.eat('-');
        if !self.eat('0') {
            self.digits()?;
        }
        if self.eat('.') {
            self.digits()?;
        }
        if self.eat('e') || self.eat('E') {
            if !self.eat('-') {
                self.eat('+');
            }
            self.digits()?;
        }
        Ok(Value::Number)
    }

    fn literal(&mut self, token: &str, value: Value) -> Res<Value> {
        for ch in token.chars() {
            self.expect(ch)?;
        }
        Ok(value)
    }

    fn value(&mut self, depth: usize) -> Res<Value> {
        if depth > 24 || self.remaining == 0 {
            return Err("JSON fixture exceeds nesting or item limit");
        }
        self.remaining -= 1;
        self.space();
        match self.chars.peek().copied().ok_or(INVALID)? {
            '"' => self.string().map(Value::Text),
            'n' => self.literal("null", Value::Null),
            't' => self.literal("true", Value::Bool(true)),
            'f' => self.literal("false", Value::Bool(false)),
            '-' | '0'..='9' => self.number(),
            '[' => {
                self.expect('[')?;
                let mut items = Vec::new();
                self.space();
                if !self.eat(']') {
                    loop {
                        items.push(self.value(depth + 1)?);
                        self.space();
                        if self.eat(']') {
                            break;
                        }
                        self.expect(',')?;
                    }
                }
                Ok(Value::List(items))
            }
            '{' => {
                self.expect('{')?;
                let mut fields = Object::new();
                self.space();
                if !self.eat('}') {
                    loop {
                        self.space();
                        let key = self.string()?;
                        self.space();
                        self.expect(':')?;
                        if fields.insert(key, self.value(depth + 1)?).is_some() {
                            return Err("Duplicate JSON key");
                        }
                        self.space();
                        if self.eat('}') {
                            break;
                        }
                        self.expect(',')?;
                    }
                }
                Ok(Value::Map(fields))
            }
            _ => Err(INVALID),
        }
    }
}

// Apply exclusions before reading any display data. Null and mistyped flags deny export.
fn allowed(fields: &mut Object) -> bool {
    let share = matches!(fields.remove("share"), None | Some(Value::Bool(true)));
    let current = match fields.remove("status") {
        None => true,
        Some(Value::Text(s)) => s == "current",
        _ => false,
    };
    // Refuse ambiguous privacy markers, including mis-cased duplicates.
    let ambiguous = fields.keys().any(|key| {
        let name = key.trim();
        name.eq_ignore_ascii_case("share")
            || name.eq_ignore_ascii_case("status")
            || name.eq_ignore_ascii_case("private")
    });
    share && current && !ambiguous
}

fn take_text(fields: &mut Object, key: &str) -> Res<String> {
    match fields.remove(key) {
        Some(Value::Text(text)) => Ok(text),
        Some(Value::Null) | None => Ok(String::new()),
        _ => Err("Expected a JSON string"),
    }
}

fn methods(values: Value, warnings: &mut Warnings) -> Res<Vec<Method>> {
    let entries = match values {
        Value::List(items) => items,
        _ => return Err("Use arrays for phones, emails and urls"),
    };
    let mut result = Vec::new();
    for item in entries {
        let method = match item {
            Value::Text(value) => Method {
                label: String::new(),
                value,
            },
            Value::Map(mut fields) => {
                if !allowed(&mut fields) {
                    warnings.insert("Excluded historical, uncertain or private contact methods");
                    continue;
                }
                let label = take_text(&mut fields, "label")?;
                let value = take_text(&mut fields, "value")?;
                if !fields.is_empty() {
                    warnings.insert(OMITTED);
                }
                Method { label, value }
            }
            _ => return Err("Expected a string or labelled contact method"),
        };
        if !method.value.trim().is_empty() {
            result.push(method);
        } else {
            warnings.insert("Omitted empty contact methods");
        }
    }
    Ok(result)
}

pub(super) fn parse(input: &str, warnings: &mut Warnings) -> Res<Vec<Card>> {
    let mut parser = Parser {
        chars: input.trim_start_matches('\u{feff}').chars().peekable(),
        remaining: MAX_VALUES,
    };
    let records = match parser.value(0)? {
        Value::List(entries) => entries,
        other => vec![other],
    };
    parser.space();
    if parser.chars.next().is_some() {
        return Err(INVALID);
    }
    let mut cards = Vec::new();
    for record in records {
        let mut fields = match record {
            Value::Map(fields) => fields,
            _ => return Err("Expected a JSON contact object"),
        };
        if !allowed(&mut fields) {
            warnings.insert("Excluded historical, uncertain or private contacts");
            continue;
        }
        let mut card = Card {
            name: take_text(&mut fields, "name")?,
            prefix: take_text(&mut fields, "prefix")?,
            first: take_text(&mut fields, "first")?,
            middle: take_text(&mut fields, "middle")?,
            last: take_text(&mut fields, "last")?,
            suffix: take_text(&mut fields, "suffix")?,
            org: take_text(&mut fields, "org")?,
            title: take_text(&mut fields, "title")?,
            ..Card::default()
        };
        for (index, key) in METHODS.iter().enumerate() {
            if let Some(items) = fields.remove(*key) {
                card.methods[index] = methods(items, warnings)?;
            }
        }
        if !fields.is_empty() {
            warnings.insert(OMITTED);
        }
        cards.push(card);
    }
    Ok(cards)
}

fn quoted(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\0'..='\x1f' => out.push_str(&format!("\\u{:04x}", ch as u32)),
            _ => out.push(ch),
        }
    }
    out.push('"');
}

pub(super) fn export(cards: &[Card]) -> Res<String> {
    let mut out = String::from("[");
    for (i, card) in cards.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        out.push_str("\n  {\"name\": ");
        quoted(&mut out, &card.name);
        for (key, value) in [
            ("prefix", &card.prefix),
            ("first", &card.first),
            ("middle", &card.middle),
            ("last", &card.last),
            ("suffix", &card.suffix),
            ("org", &card.org),
            ("title", &card.title),
        ] {
            out.push_str(", ");
            quoted(&mut out, key);
            out.push_str(": ");
            quoted(&mut out, value);
        }
        for (index, key) in METHODS.iter().enumerate() {
            out.push_str(",\n   ");
            quoted(&mut out, key);
            out.push_str(": [");
            for (j, item) in card.methods[index].iter().enumerate() {
                if j != 0 {
                    out.push_str(", ");
                }
                out.push_str("{\"label\": ");
                quoted(&mut out, &item.label);
                out.push_str(", \"value\": ");
                quoted(&mut out, &item.value);
                out.push('}');
            }
            out.push(']');
        }
        out.push('}');
    }
    out.push_str("\n]\n");
    Ok(out)
}

#[cfg(test)]
mod json_tests {
    use super::*;

    #[test]
    fn excludes_private_and_uncertain_values() {
        let raw = r#"[{"name":"omitted","share":false},
            {"name":"Example","phones":[
                {"share":false,"value":"secret"},
                {"share":"true","value":"secret"},
                {"status":"previous","value":"secret"},
                {"status":null,"value":"secret"},
                {"Share":false,"value":"secret"},
                {"private":true,"value":"secret"},
                {"share":true,"status":"current","value":"+1 202 555 0101"}
            ],"notes":{"extra":[-5.2e+4,"secret"]}}]"#;
        let mut warnings = Warnings::new();
        let cards = parse(raw, &mut warnings).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].methods[0].len(), 1);
        assert_eq!(cards[0].methods[0][0].value, "+1 202 555 0101");
        assert!(!export(&cards).unwrap().contains("secret"));
        assert_eq!(warnings.len(), 3);
    }

    #[test]
    fn unicode_and_escapes_round_trip() {
        let input = r#"{"name":"মীরা \ud834\udd1e","org":"\"A\\B\"","emails":["a@example.org"]}"#;
        let cards = parse(input, &mut Warnings::new()).unwrap();
        assert_eq!(cards[0].name, "মীরা 𝄞");
        let out = export(&cards).unwrap();
        assert_eq!(parse(&out, &mut Warnings::new()).unwrap(), cards);
    }

    #[test]
    fn invalid_json_is_rejected_even_in_skipped_fields() {
        for input in [
            r#"{"name":"Example","name":null}"#,
            r#"{"phones":[{"share":false,"sh\u0061re":true}]}"#,
            r#"{"x":01}"#,
            r#"{"x":1e}"#,
            r#"{"x":0.}"#,
            r#"{"x":"\ud800"}"#,
            r#"{"x":"\udc00"}"#,
            r#"{"x":"\uD800\u0041"}"#,
            r#"{"x":"\v"}"#,
            r#"{"x":true,}"#,
            "[{},]",
            "{} {}",
            "[1]",
            "{\"x\":\"\n\"}",
        ] {
            assert!(parse(input, &mut Warnings::new()).is_err());
        }
        let deep = format!("{{\"x\":{}0{}}}", "[".repeat(40), "]".repeat(40));
        assert!(parse(&deep, &mut Warnings::new()).is_err());
    }
}
