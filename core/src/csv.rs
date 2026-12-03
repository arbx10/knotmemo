use super::{input, validate_all, Contact, Result, MAX_CONTACTS, MAX_VALUES};
use std::collections::HashSet;

fn cell(out: &mut String, s: &str, phone: bool) -> Result<()> {
    let start = s.trim_start();
    let safe_plus = phone
        && start.starts_with('+')
        && start[1..]
            .chars()
            .all(|x| x.is_ascii_digit() || " ()-.".contains(x))
        && start[1..].chars().any(|x| x.is_ascii_digit());
    if start.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠']) && !safe_plus {
        return Err("possible spreadsheet formula, review field or use VCF");
    }
    out.push('"');
    out.push_str(&s.replace('"', "\"\""));
    out.push('"');
    Ok(())
}

pub fn write_google_csv(cards: &[Contact]) -> Result<String> {
    validate_all(cards)?;
    let widths = cards.iter().fold([1; 3], |[p, e, u], c| {
        [
            p.max(c.phones.len()),
            e.max(c.emails.len()),
            u.max(c.urls.len()),
        ]
    });
    let mut out = String::from("First Name,Organization Name,Organization Title");
    for (label, n) in ["Phone", "Email", "Website"].iter().zip(widths) {
        for i in 1..=n {
            out.push_str(&format!(",{label} {i} - Value"))
        }
    }
    out.push_str("\r\n");
    for c in cards {
        cell(&mut out, &c.name, false)?;
        for val in [&c.company, &c.title] {
            out.push(',');
            cell(&mut out, val, false)?
        }
        for (k, v) in [&c.phones, &c.emails, &c.urls].iter().enumerate() {
            for i in 0..widths[k] {
                out.push(',');
                cell(&mut out, v.get(i).map(String::as_str).unwrap_or(""), k == 0)?
            }
        }
        out.push_str("\r\n");
    }
    Ok(out)
}

fn rows(s: &str, mut visit: impl FnMut(&[String]) -> Result<()>) -> Result<()> {
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = s.chars().peekable();
    let (mut quoted, mut closed) = (false, false);
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"')
                } else {
                    quoted = false;
                    closed = true
                }
            } else {
                field.push(c)
            }
            continue;
        }
        if closed && !matches!(c, ',' | '\r' | '\n') {
            return Err("unexpected character after quoted CSV field");
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            '"' => return Err("quote inside unquoted CSV field"),
            ',' | '\r' | '\n' => {
                if row.len() >= 512 {
                    return Err("too many CSV columns");
                }
                row.push(std::mem::take(&mut field));
                closed = false;
                if c != ',' {
                    if c == '\r' && chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    if row.iter().any(|s| !s.trim().is_empty()) {
                        visit(&row)?
                    }
                    row.clear();
                }
            }
            _ => field.push(c),
        }
    }
    if quoted {
        return Err("unclosed CSV quote");
    }
    if row.len() >= 512 {
        return Err("too many CSV columns");
    }
    row.push(field);
    if row.iter().any(|s| !s.trim().is_empty()) {
        visit(&row)?
    }
    Ok(())
}

fn numbered(h: &str) -> Option<(&str, usize)> {
    let (label, rest) = h.split_once(' ')?;
    let n = rest.strip_suffix(" - value")?.parse::<usize>().ok()?;
    Some((label, n))
}

pub fn parse_google_csv(s: &str) -> Result<Vec<Contact>> {
    let mut headers: Vec<String> = Vec::new();
    let mut cards = Vec::new();
    rows(input(s)?, |row| {
        if headers.is_empty() {
            let mut distinct = HashSet::new();
            for h in row {
                let name = h.trim().to_ascii_lowercase();
                if !name.is_empty() && !distinct.insert(name.clone()) {
                    return Err("duplicate CSV header");
                }
                headers.push(name)
            }
            if !headers.iter().any(|x| {
                matches!(
                    x.as_str(),
                    "first name"
                        | "given name"
                        | "last name"
                        | "family name"
                        | "name"
                        | "full name"
                )
            }) {
                return Err("missing Google CSV name headers");
            }
            return Ok(());
        }
        if cards.len() >= MAX_CONTACTS {
            return Err("too many contacts");
        }
        if row.len() > headers.len() {
            return Err("CSV row wider than header");
        }
        let mut c = Contact::default();
        let mut names = [""; 5];
        let mut methods: [Vec<(usize, String)>; 3] = Default::default();
        for (h, v) in headers.iter().zip(row) {
            if v.trim().is_empty() {
                continue;
            }
            match h.as_str() {
                "name" | "full name" => c.name = v.clone(),
                "name prefix" => names[0] = v,
                "first name" | "given name" => names[1] = v,
                "middle name" | "additional name" => names[2] = v,
                "last name" | "family name" => names[3] = v,
                "name suffix" => names[4] = v,
                "organization name" | "organization 1 - name" => c.company = v.clone(),
                "organization title" | "organization 1 - title" => c.title = v.clone(),
                "notes" => c.notes = v.clone(),
                _ => {
                    if let Some((label, n)) = numbered(h) {
                        let k = match label {
                            "phone" => 0,
                            "email" | "e-mail" => 1,
                            "website" => 2,
                            _ => continue,
                        };
                        if !(1..=MAX_VALUES).contains(&n) {
                            return Err("value index out of range");
                        }
                        methods[k].push((n, v.clone()));
                    }
                }
            }
        }
        if c.name.is_empty() {
            c.name = names
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        }
        let [phones, emails, urls] = methods.map(|mut items| {
            items.sort_by_key(|x| x.0);
            items.into_iter().map(|x| x.1).collect()
        });
        c.phones = phones;
        c.emails = emails;
        c.urls = urls;
        c.validate()?;
        cards.push(c);
        Ok(())
    })?;
    if cards.is_empty() {
        return Err("empty Google CSV");
    }
    Ok(cards)
}
