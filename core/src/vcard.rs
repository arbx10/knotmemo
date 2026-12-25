use super::{
    clean_lines, input, locate, marked_private, validate_all, Contact, Result, MAX_CONTACTS,
    MAX_VALUES, PRIVATE,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Version {
    V3,
    V4,
}

fn text(s: &str) -> String {
    // Some readers treat U+2028 and U+2029 as line ends. Escape them too.
    clean_lines(s)
        .replace(['\u{2028}', '\u{2029}'], "\n")
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(';', "\\;")
        .replace(',', "\\,")
}

fn untext(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => out.push('\n'),
            Some(c @ (';' | ',' | '\\' | ':')) => out.push(c),
            Some(c) => {
                out.push('\\');
                out.push(c)
            }
            None => out.push('\\'),
        }
    }
    out
}

fn components(s: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let (mut start, mut escaped) = (0, false);
    for (i, c) in s.char_indices() {
        if !escaped && c == ';' {
            fields.push(untext(&s[start..i]));
            if fields.len() >= 5 {
                return fields;
            }
            start = i + 1;
        }
        escaped = !escaped && c == '\\';
    }
    fields.push(untext(&s[start..]));
    fields
}

fn line(out: &mut String, key: &str, value: &str) {
    let mut len = 0;
    for c in key.chars().chain(std::iter::once(':')).chain(value.chars()) {
        if len + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            len = 1
        }
        out.push(c);
        len += c.len_utf8();
    }
    out.push_str("\r\n");
}

pub fn write_vcards(cards: &[Contact], version: Version) -> Result<String> {
    validate_all(cards)?;
    let mut out = String::new();
    for c in cards {
        line(&mut out, "BEGIN", "VCARD");
        line(
            &mut out,
            "VERSION",
            match version {
                Version::V3 => "3.0",
                Version::V4 => "4.0",
            },
        );
        let name = text(&c.name);
        line(&mut out, "FN", &name);
        // vCard 3 requires N. Never guess family names from whitespace.
        if version == Version::V3 {
            line(&mut out, "N", &format!(";{name};;;"))
        }
        if !c.company.is_empty() {
            line(&mut out, "ORG", &text(&c.company))
        }
        if !c.title.is_empty() {
            line(&mut out, "TITLE", &text(&c.title))
        }
        for s in &c.phones {
            let key = if version == Version::V4 {
                "TEL;VALUE=text"
            } else {
                "TEL"
            };
            line(&mut out, key, &text(s));
        }
        for s in &c.emails {
            line(
                &mut out,
                if version == Version::V3 {
                    "EMAIL;TYPE=INTERNET"
                } else {
                    "EMAIL"
                },
                &text(s),
            )
        }
        for u in &c.urls {
            line(&mut out, "URL", u)
        }
        line(&mut out, "END", "VCARD");
    }
    Ok(out)
}

// A quoted parameter, unlike the property delimiter, may contain a colon.
fn property(raw: &str) -> Result<(&str, &str)> {
    let mut quoted = false;
    for (i, c) in raw.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => return Ok((&raw[..i], &raw[i + 1..])),
            _ => {}
        }
    }
    Err("missing vCard property delimiter")
}

#[derive(Default)]
struct Draft {
    card: Contact,
    version: bool,
    fallback: String,
}

fn push(v: &mut Vec<String>, s: String) -> Result<()> {
    if v.len() >= MAX_VALUES {
        return Err("too many contact values");
    }
    if !s.trim().is_empty() {
        v.push(s)
    }
    Ok(())
}

fn consume(raw: &str, draft: &mut Option<Draft>, cards: &mut Vec<Contact>) -> Result<()> {
    if raw.is_empty() {
        return Ok(());
    }
    let (header, value) = property(raw)?;
    if header.eq_ignore_ascii_case("BEGIN") && value.eq_ignore_ascii_case("VCARD") {
        if draft.is_some() {
            return Err("nested vCard");
        }
        if cards.len() >= MAX_CONTACTS {
            return Err("too many contacts");
        }
        *draft = Some(Draft::default());
        return Ok(());
    }
    if header.eq_ignore_ascii_case("END") && value.eq_ignore_ascii_case("VCARD") {
        let mut d = draft.take().ok_or("unmatched END")?;
        if !d.version {
            return Err("missing VERSION");
        }
        if d.card.name.trim().is_empty() {
            d.card.name = d.fallback
        }
        d.card.validate()?;
        cards.push(d.card);
        return Ok(());
    }
    let d = draft.as_mut().ok_or("content outside a vCard")?;
    let prop = header
        .split(';')
        .next()
        .unwrap_or("")
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    let c = &mut d.card;
    match prop.as_str() {
        "VERSION" => {
            if d.version || !matches!(value, "3.0" | "4.0") {
                return Err("unsupported or duplicate VERSION");
            }
            d.version = true
        }
        "FN" | "N" | "ORG" | "TITLE" | "TEL" | "EMAIL" | "URL" | "NOTE" => {
            // vCard 2.1 allows the encoding's bare name, with no ENCODING= before it.
            if header.split(';').any(|p| {
                let p = p.to_ascii_uppercase();
                p.starts_with("ENCODING=")
                    || matches!(p.as_str(), "QUOTED-PRINTABLE" | "BASE64")
                    || p.strip_prefix("CHARSET=")
                        .is_some_and(|v| !matches!(v.trim_matches('"'), "UTF-8" | "US-ASCII"))
            }) {
                return Err("encoded text unsupported, supply UTF-8");
            }
            match prop.as_str() {
                "FN" if c.name.is_empty() => c.name = untext(value),
                "N" if d.fallback.is_empty() => {
                    let a = components(value);
                    d.fallback = [3, 1, 2, 0, 4]
                        .iter()
                        .filter_map(|&i| a.get(i))
                        .map(|x| x.trim())
                        .filter(|x| !x.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");
                }
                "ORG" if c.company.is_empty() => {
                    c.company = components(value).into_iter().next().unwrap_or_default()
                }
                "TITLE" if c.title.is_empty() => c.title = untext(value),
                "TEL" => {
                    let val = if value
                        .get(..4)
                        .is_some_and(|p| p.eq_ignore_ascii_case("tel:"))
                    {
                        &value[4..]
                    } else {
                        value
                    };
                    push(&mut c.phones, untext(val))?
                }
                "EMAIL" => {
                    let val = if value
                        .get(..7)
                        .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
                    {
                        &value[7..]
                    } else {
                        value
                    };
                    push(&mut c.emails, untext(val))?
                }
                "URL" => push(&mut c.urls, value.to_owned())?,
                "NOTE" => {
                    if !c.notes.is_empty() {
                        c.notes.push('\n')
                    }
                    c.notes.push_str(&untext(value))
                }
                _ => {}
            }
        }
        _ if marked_private(&prop, value) => return Err(PRIVATE),
        _ => {} // Never retain photos, unknown extension fields or binary attachments.
    }
    Ok(())
}

pub fn parse_vcards(s: &str) -> std::result::Result<Vec<Contact>, String> {
    let mut cards = Vec::new();
    let mut draft = None;
    let mut logical = String::new();
    for physical in clean_lines(input(s)?).split('\n') {
        if let Some(tail) = physical.strip_prefix([' ', '\t']) {
            if logical.is_empty() {
                return Err("orphan vCard continuation".into());
            }
            logical.push_str(tail);
        } else {
            consume(&logical, &mut draft, &mut cards).map_err(|e| locate(e, cards.len()))?;
            logical.clear();
            logical.push_str(physical);
        }
    }
    consume(&logical, &mut draft, &mut cards).map_err(|e| locate(e, cards.len()))?;
    if draft.is_some() {
        return Err("unterminated vCard".into());
    }
    if cards.is_empty() {
        return Err("no vCards".into());
    }
    Ok(cards)
}
