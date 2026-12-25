//! Offline conversion for fictional contact fixtures. No third-party dependencies.
//! rustc --edition=2021 -O scripts/contacts.rs -o nodo
//! rustc --edition=2021 --test scripts/contacts.rs -o test-nodo
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

mod contact_json;

type Res<T> = Result<T, &'static str>;
type Warnings = BTreeSet<&'static str>;
const INPUT_LIMIT: usize = 4 * 1024 * 1024;
const OUTPUT_LIMIT: usize = 16 * 1024 * 1024;
const FIELDS: [&str; 3] = ["Phone", "Email", "Website"];
const TAGS: [&str; 3] = ["TEL", "EMAIL", "URL"];
const HEADERS: [&str; 7] = [
    "Name Prefix",
    "First Name",
    "Middle Name",
    "Last Name",
    "Name Suffix",
    "Organization Name",
    "Organization Title",
];

#[derive(Debug, Default, PartialEq)]
struct Card {
    name: String,
    prefix: String,
    first: String,
    middle: String,
    last: String,
    suffix: String,
    org: String,
    title: String,
    methods: [Vec<Method>; 3],
}

#[derive(Debug, Default, PartialEq)]
struct Method {
    label: String,
    value: String,
}

// Deliberately narrow fixture conventions. These cannot authenticate synthetic origin.
fn fixture_domain(domain: &str) -> bool {
    ["example.org", "example.net", "example.com"]
        .iter()
        .any(|item| domain.eq_ignore_ascii_case(item))
}

fn valid_method(kind: usize, value: &str) -> bool {
    match kind {
        0 => {
            let raw = value.strip_prefix('+').unwrap_or(value);
            if !raw
                .bytes()
                .all(|b| b.is_ascii_digit() || b" ()-.".contains(&b))
            {
                return false;
            }
            let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
            match digits.len() {
                4 => digits.starts_with("01"),
                7 => digits.starts_with("55501"),
                10 => digits[3..].starts_with("55501"),
                11 => digits.starts_with('1') && digits[4..].starts_with("55501"),
                _ => false,
            }
        }
        1 => match value.split_once('@') {
            Some((local, domain)) => {
                !local.is_empty() && fixture_domain(domain) && !value.contains(char::is_whitespace)
            }
            None => false,
        },
        2 => match value.split_once("://") {
            Some((scheme, tail)) => {
                let host = tail
                    .split(|c| c == '/' || c == '?' || c == '#')
                    .next()
                    .unwrap_or_default();
                (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
                    && fixture_domain(host)
                    && !tail.contains(char::is_whitespace)
                    && !tail.contains('\\')
            }
            None => false,
        },
        _ => false,
    }
}

fn clean(s: &mut String) -> Res<()> {
    if s.len() > 16384
        || s.chars()
            .any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
    {
        return Err("Expected one text line per field, at most 16 KiB");
    }
    *s = s.trim().to_owned();
    Ok(())
}

impl Card {
    fn full_name(&self) -> String {
        self.fields()[..5]
            .iter()
            .copied()
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn fields(&self) -> [&str; 7] {
        [
            &self.prefix,
            &self.first,
            &self.middle,
            &self.last,
            &self.suffix,
            &self.org,
            &self.title,
        ]
    }

    fn validate(&mut self) -> Res<()> {
        for field in [
            &mut self.name,
            &mut self.prefix,
            &mut self.first,
            &mut self.middle,
            &mut self.last,
            &mut self.suffix,
            &mut self.org,
            &mut self.title,
        ] {
            clean(field)?;
        }
        if self.name.is_empty() {
            self.name = self.full_name();
        }
        if self.name.is_empty() {
            self.name = self.org.clone();
        }
        if self.name.is_empty() || self.name.len() > 16384 {
            return Err("Provide a fictional name or organisation up to 16 KiB");
        }
        for (kind, methods) in self.methods.iter_mut().enumerate() {
            if methods.len() > 64 {
                return Err("Maximum 64 entries per method type");
            }
            for item in methods.iter_mut() {
                clean(&mut item.label)?;
                clean(&mut item.value)?;
                if !item.value.is_empty() && !valid_method(kind, &item.value) {
                    return Err("Use only example.org, example.net, example.com and fictional 555-01xx numbers");
                }
            }
            methods.retain(|v| !v.value.is_empty());
        }
        Ok(())
    }
}

// vCard text escapes affect semicolon-separated components, except URI-valued properties.
fn components(s: &str, structured: bool) -> Res<Vec<String>> {
    let mut result = Vec::new();
    let mut part = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(c @ ('\\' | ';' | ',')) => part.push(c),
                _ => return Err("Unsupported escape or multiline vCard field"),
            },
            ';' if structured => {
                if result.len() >= 64 {
                    return Err("Too many vCard components");
                }
                result.push(std::mem::take(&mut part));
            }
            _ => part.push(c),
        }
    }
    result.push(part);
    Ok(result)
}

// A quoted parameter may hold a colon. The property ends at the first one outside quotes.
fn property(line: &str) -> Option<(&str, &str)> {
    let mut quoted = false;
    let end = line.find(|c| {
        quoted ^= c == '"';
        c == ':' && !quoted
    })?;
    Some((&line[..end], &line[end + 1..]))
}

fn parse_vcf(input: &str, warnings: &mut Warnings) -> Res<Vec<Card>> {
    let mut cards = Vec::new();
    let mut current: Option<Card> = None;
    let mut seen = BTreeSet::new();
    let unfolded = input
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    for line in unfolded.lines().filter(|s| !s.is_empty()) {
        if line.eq_ignore_ascii_case("BEGIN:VCARD") {
            if current.is_some() {
                return Err("Nested vCards");
            }
            current = Some(Card::default());
            seen.clear();
            continue;
        }
        if line.eq_ignore_ascii_case("END:VCARD") {
            if !seen.contains("VERSION") {
                return Err("Missing vCard version");
            }
            if cards.len() >= 10000 {
                return Err("Maximum 10000 contacts");
            }
            cards.push(current.take().ok_or("Missing BEGIN:VCARD")?);
            continue;
        }
        let card = current.as_mut().ok_or("Missing BEGIN:VCARD")?;
        let (head, raw) = property(line).ok_or("Invalid vCard line")?;
        let mut params = head.split(';');
        let key = params
            .next()
            .unwrap_or_default()
            .rsplit('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        if (key == "CLASS" && !raw.eq_ignore_ascii_case("PUBLIC"))
            || ["X-PRIVATE", "X-SHARE", "X-STATUS"].contains(&key.as_str())
        {
            return Err("Excluded non-public vCard. Review fixture before conversion");
        }
        if !["N", "FN", "ORG", "TITLE", "VERSION"].contains(&key.as_str())
            && !TAGS.contains(&key.as_str())
        {
            warnings.insert("Omitted unsupported vCard fields");
            continue;
        }
        let mut label = String::new();
        for param in params {
            // vCard 2.1 allows the encoding's bare name, with no ENCODING= before it.
            if ["QUOTED-PRINTABLE", "BASE64"]
                .iter()
                .any(|v| param.eq_ignore_ascii_case(v))
            {
                return Err("Use plain UTF-8 vCard fields");
            }
            if let Some((name, val)) = param.split_once('=') {
                if name.eq_ignore_ascii_case("ENCODING")
                    || (name.eq_ignore_ascii_case("CHARSET")
                        && !["UTF-8", "US-ASCII"]
                            .iter()
                            .any(|v| val.trim_matches('"').eq_ignore_ascii_case(v)))
                {
                    return Err("Use plain UTF-8 vCard fields");
                }
                if name.eq_ignore_ascii_case("TYPE") {
                    for tag in val.trim_matches('"').split(',') {
                        if ["VOICE", "INTERNET", "PREF"]
                            .iter()
                            .any(|v| tag.eq_ignore_ascii_case(v))
                        {
                            continue;
                        }
                        if label.is_empty() {
                            label = tag.to_owned();
                        } else {
                            warnings.insert("Kept first contact label per method");
                        }
                    }
                }
            }
        }
        if let Some(kind) = TAGS.iter().position(|&tag| tag == key) {
            let mut value = if kind == 2 {
                raw.to_owned()
            } else {
                components(raw, false)?.remove(0)
            };
            if kind == 0
                && value
                    .get(..4)
                    .map_or(false, |v| v.eq_ignore_ascii_case("tel:"))
            {
                value.replace_range(..4, "");
            }
            if card.methods[kind].len() >= 64 {
                return Err("Maximum 64 entries per method type");
            }
            card.methods[kind].push(Method { label, value });
            continue;
        }
        if !seen.insert(key.clone()) {
            return Err("Duplicate vCard property");
        }
        match key.as_str() {
            "VERSION" if raw != "3.0" && raw != "4.0" => return Err("Use vCard 3.0 or 4.0"),
            "N" => {
                let parts = components(raw, true)?;
                if parts.len() > 5 {
                    return Err("Invalid vCard N property");
                }
                for (field, value) in [
                    &mut card.last,
                    &mut card.first,
                    &mut card.middle,
                    &mut card.prefix,
                    &mut card.suffix,
                ]
                .into_iter()
                .zip(parts)
                {
                    *field = value;
                }
            }
            "FN" => card.name = components(raw, false)?.remove(0),
            "ORG" => {
                let mut parts = components(raw, true)?;
                if parts.len() > 1 {
                    warnings.insert("Omitted organisation hierarchy");
                }
                card.org = parts.remove(0);
            }
            "TITLE" => card.title = components(raw, false)?.remove(0),
            _ => (),
        }
    }
    if current.is_some() {
        return Err("Missing END:VCARD");
    }
    Ok(cards)
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
}

fn line(output: &mut String, field: &str) {
    let mut len = 0;
    for c in field.chars() {
        if len + c.len_utf8() > 75 {
            output.push_str("\r\n ");
            len = 1;
        }
        output.push(c);
        len += c.len_utf8();
    }
    output.push_str("\r\n");
}

fn vcf(cards: &[Card], warnings: &mut Warnings) -> Res<String> {
    let mut output = String::new();
    for card in cards {
        output.push_str("BEGIN:VCARD\r\nVERSION:3.0\r\n");
        line(&mut output, &format!("FN:{}", escape(&card.name)));
        let first = if card.full_name().is_empty() {
            &card.name
        } else {
            &card.first
        };
        let parts: Vec<_> = [&card.last, first, &card.middle, &card.prefix, &card.suffix]
            .iter()
            .map(|s| escape(s))
            .collect();
        line(&mut output, &format!("N:{}", parts.join(";")));
        for (tag, value) in [("ORG", &card.org), ("TITLE", &card.title)] {
            if !value.is_empty() {
                line(&mut output, &format!("{}:{}", tag, escape(value)));
            }
        }
        for (kind, items) in card.methods.iter().enumerate() {
            for item in items {
                let mut tag = TAGS[kind].to_owned();
                let mut label = item.label.to_ascii_uppercase();
                if label == "MOBILE" {
                    label = "CELL".to_owned();
                }
                if !label.is_empty() {
                    if kind != 2
                        && label
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                    {
                        tag.push_str(";TYPE=");
                        tag.push_str(&label);
                    } else {
                        warnings.insert("Omitted incompatible vCard labels");
                    }
                }
                let value = if kind == 2 {
                    item.value.clone()
                } else {
                    escape(&item.value)
                };
                line(&mut output, &format!("{}:{}", tag, value));
            }
        }
        output.push_str("END:VCARD\r\n");
        if output.len() > OUTPUT_LIMIT {
            return Err("Output exceeds 16 MiB");
        }
    }
    Ok(output)
}

// Keep quoted commas and double quotes intact. Refuse broken CSV quoting.
fn read_row(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Res<Option<Vec<String>>> {
    while matches!(chars.peek().copied(), Some('\r' | '\n')) {
        chars.next();
    }
    if chars.peek().is_none() {
        return Ok(None);
    }
    let mut row = Vec::new();
    loop {
        if row.len() >= 512 {
            return Err("Too many CSV columns");
        }
        let mut field = String::new();
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next().ok_or("Unclosed CSV quote")? {
                    '"' if chars.peek() == Some(&'"') => {
                        chars.next();
                        field.push('"');
                    }
                    '"' => break,
                    c => field.push(c),
                }
            }
        } else {
            while let Some(&c) = chars.peek() {
                if c == '"' {
                    return Err("Unexpected CSV quote");
                }
                if matches!(c, ',' | '\r' | '\n') {
                    break;
                }
                field.push(c);
                chars.next();
            }
        }
        row.push(field);
        match chars.next() {
            Some(',') => (),
            Some('\r' | '\n') | None => return Ok(Some(row)),
            _ => return Err("Unexpected characters after CSV quote"),
        }
    }
}

type Row<'a> = BTreeMap<&'a str, String>;

fn take(row: &mut Row<'_>, names: &[&str]) -> String {
    for &name in names {
        if let Some(value) = row.remove(name) {
            if !value.is_empty() {
                return value;
            }
        }
    }
    String::new()
}

fn parse_csv(input: &str, warnings: &mut Warnings) -> Res<Vec<Card>> {
    let mut chars = input.chars().peekable();
    let headers = read_row(&mut chars)?.ok_or("Missing CSV headers")?;
    if headers.iter().any(|h| h.len() > 256)
        || headers.iter().collect::<BTreeSet<_>>().len() != headers.len()
    {
        return Err("Duplicate or overlong CSV headers");
    }
    let mut methods = Vec::new();
    for header in &headers {
        if ["share", "status", "private", "privacy"].iter().any(|v| {
            header
                .rsplit(" - ")
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case(v)
        }) {
            return Err("Use reviewed JSON for records with sharing controls");
        }
        if let Some(prefix) = header.strip_suffix("Value") {
            if let Some((group, index)) = prefix.strip_suffix(" - ").and_then(|s| s.split_once(' '))
            {
                let group = if group == "E-mail" { "Email" } else { group };
                if let Some(kind) = FIELDS.iter().position(|&field| field == group) {
                    if !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit()) {
                        methods.push((
                            kind,
                            header.as_str(),
                            format!("{}Label", prefix),
                            format!("{}Type", prefix),
                        ));
                    }
                }
            }
        }
    }
    let mut cards = Vec::new();
    while let Some(values) = read_row(&mut chars)? {
        if values.len() != headers.len() {
            return Err("Mismatched CSV column count");
        }
        if cards.len() >= 10000 {
            return Err("Maximum 10000 contacts");
        }
        let mut row: Row<'_> = headers.iter().map(String::as_str).zip(values).collect();
        let mut card = Card {
            name: take(&mut row, &["Name"]),
            prefix: take(&mut row, &[HEADERS[0]]),
            first: take(&mut row, &[HEADERS[1], "Given Name"]),
            middle: take(&mut row, &[HEADERS[2]]),
            last: take(&mut row, &[HEADERS[3], "Family Name"]),
            suffix: take(&mut row, &[HEADERS[4]]),
            org: take(&mut row, &[HEADERS[5], "Organization 1 - Name"]),
            title: take(&mut row, &[HEADERS[6], "Organization 1 - Title"]),
            ..Card::default()
        };
        for (kind, key, label, alias) in &methods {
            let value = take(&mut row, &[*key]);
            if !value.is_empty() {
                card.methods[*kind].push(Method {
                    value,
                    label: take(&mut row, &[label, alias]),
                });
            }
        }
        if row.values().any(|val| !val.is_empty()) {
            warnings.insert("Omitted unsupported CSV columns");
        }
        cards.push(card);
    }
    Ok(cards)
}

fn cell(out: &mut String, raw: &str, phone: bool) -> Res<()> {
    let text =
        raw.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}' || c == '\u{200b}');
    if matches!(
        text.chars().next(),
        Some('=' | '-' | '+' | '@' | '＝' | '－' | '＋' | '＠')
    ) && !(phone && text.starts_with('+') && valid_method(0, text))
    {
        return Err("Possible spreadsheet formula. Review input or use VCF");
    }
    // Some regions split CSV on semicolons, even inside quotes. Check each later part as a cell.
    if raw.split(';').skip(1).any(|part| {
        part.trim_start_matches(|c: char| {
            c.is_whitespace() || matches!(c, '"' | '\u{feff}' | '\u{200b}')
        })
        .starts_with(['=', '-', '+', '@', '＝', '－', '＋', '＠'])
    }) {
        return Err("Possible spreadsheet formula after a semicolon. Review input or use VCF");
    }
    out.push('"');
    for c in raw.chars() {
        if c == '"' {
            out.push('"');
        }
        out.push(c);
    }
    out.push('"');
    Ok(())
}

fn csv(cards: &[Card], warnings: &mut Warnings) -> Res<String> {
    let mut out = HEADERS.join(",");
    let mut counts = [0; 3];
    for (kind, field) in FIELDS.iter().enumerate() {
        counts[kind] = cards
            .iter()
            .map(|card| card.methods[kind].len())
            .max()
            .unwrap_or(0);
        for i in 1..=counts[kind] {
            out.push_str(&format!(",{0} {1} - Label,{0} {1} - Value", field, i));
        }
    }
    out.push_str("\r\n");
    for card in cards {
        let mut values = card.fields();
        let parts = card.full_name();
        if parts.is_empty() {
            values[1] = &card.name;
        } else if parts != card.name {
            warnings.insert("CSV uses structured names instead of custom display names");
        }
        for (index, val) in values.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            cell(&mut out, val, false)?;
        }
        for (kind, count) in counts.iter().enumerate() {
            for i in 0..*count {
                if let Some(item) = card.methods[kind].get(i) {
                    out.push(',');
                    cell(&mut out, &item.label, false)?;
                    out.push(',');
                    cell(&mut out, &item.value, kind == 0)?;
                } else {
                    out.push_str(",,");
                }
            }
        }
        out.push_str("\r\n");
        if out.len() > OUTPUT_LIMIT {
            return Err("Output exceeds 16 MiB");
        }
    }
    Ok(out)
}

fn convert(input: &str, src: &str, dest: &str) -> Res<(String, usize, Warnings)> {
    if input.len() > INPUT_LIMIT {
        return Err("Input exceeds 4 MiB");
    }
    let mut warnings = Warnings::new();
    let text = input.trim_start_matches('\u{feff}');
    let mut cards = match src {
        "json" => contact_json::parse(text, &mut warnings)?,
        "csv" => parse_csv(text, &mut warnings)?,
        "vcf" => parse_vcf(text, &mut warnings)?,
        _ => return Err("Expected .json, .vcf or .csv input"),
    };
    if cards.is_empty() || cards.len() > 10000 {
        return Err("Expected 1 to 10000 exportable contacts");
    }
    for card in &mut cards {
        card.validate()?;
    }
    let out = match dest {
        "json" => contact_json::export(&cards)?,
        "csv" => csv(&cards, &mut warnings)?,
        "vcf" => vcf(&cards, &mut warnings)?,
        _ => return Err("Expected .json, .vcf or .csv output"),
    };
    if out.len() > OUTPUT_LIMIT {
        return Err("Output exceeds 16 MiB");
    }
    if out.len() > INPUT_LIMIT {
        warnings.insert("Output exceeds 4 MiB, so this tool cannot read it back. Split the contacts to avoid that");
    }
    Ok((out, cards.len(), warnings))
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn save(dest: &Path, bytes: &[u8]) -> Res<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut writer = options
        .open(dest)
        .map_err(|_| "Choose a new, writable output file")?;
    writer
        .write_all(bytes)
        .and_then(|_| writer.sync_all())
        .map_err(|_| "Write failed. Remove partial output before retrying")
}

// The output file is already safe by now. So a closed or full stdout must not look like a failed run.
fn say(out: &mut impl Write, text: &str) {
    if let Err(e) = writeln!(out, "{text}").and_then(|_| out.flush()) {
        if e.kind() != io::ErrorKind::BrokenPipe {
            let _ = writeln!(io::stderr(), "Cannot print to standard output: {e}");
        }
    }
}

fn run(args: &[std::ffi::OsString]) -> Res<()> {
    if args.len() == 1 && args[0] == "--help" {
        say(
            &mut io::stdout(),
            "Usage: nodo --fictional-only INPUT OUTPUT\n\
             Use synthetic UTF-8 .json, .csv or .vcf files only.\n\
             Use example.org, example.net, example.com and synthetic +1 202 555 01xx numbers.\n\
             Review free text manually. New output file required.",
        );
        return Ok(());
    }
    if args.len() != 3 || args[0] != "--fictional-only" {
        return Err("Usage: nodo --fictional-only INPUT OUTPUT");
    }
    let src = Path::new(&args[1]);
    let dest = Path::new(&args[2]);
    if !src.is_file() {
        return Err("Expected a regular input file");
    }
    let file = File::open(src).map_err(|_| "Cannot open input file")?;
    let mut input = String::new();
    file.take(INPUT_LIMIT as u64 + 1)
        .read_to_string(&mut input)
        .map_err(|_| "Cannot read input as UTF-8 within size limit")?;
    let (out, count, warnings) = convert(&input, &extension(src), &extension(dest))?;
    save(dest, out.as_bytes())?;
    say(
        &mut io::stdout(),
        &format!("{count} fictional contact(s) written"),
    );
    for warning in warnings {
        let _ = writeln!(io::stderr(), "{warning}");
    }
    Ok(())
}

fn main() {
    if let Err(message) = run(&std::env::args_os().skip(1).collect::<Vec<_>>()) {
        eprintln!("{}", message);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_names_and_selective_sharing() {
        let input = r#"[{"name":"মীরা", "org":"Example, Studio; \"東京\"",
            "phones":["+1 202 555 0101",{"value":"0102","status":"old"},
            {"value":"0103","share":false},{"label":"Work","value":"0104"}],
            "emails":["mira@example.org","other@example.org"],"notes":"PRIVATE",
            "urls":["https://example.org/1","https://example.org/2"]},
            {"first":"Example","last":"Person","title":"Designer"}]"#;
        let (vcf, count, warnings) = convert(input, "json", "vcf").unwrap();
        assert_eq!(count, 2);
        assert_eq!(warnings.len(), 2);
        assert!(!vcf.contains("PRIVATE") && !vcf.contains("0102") && !vcf.contains("0103"));
        let csv = convert(&vcf, "vcf", "csv").unwrap().0;
        let json = convert(&csv, "csv", "json").unwrap().0;
        let cards = contact_json::parse(&json, &mut Warnings::new()).unwrap();
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].name, "মীরা");
        assert_eq!(cards[0].org, "Example, Studio; \"東京\"");
        assert_eq!(cards[0].methods[0][0].value, "+1 202 555 0101");
        assert_eq!(cards[0].methods[0][1].label, "WORK");
        assert!(cards[0].methods.iter().all(|items| items.len() == 2));
        assert_eq!(cards[1].title, "Designer");
    }

    #[test]
    fn vcard_fold_uses_octets_and_preserves_multibyte_characters() {
        let name = "東京".repeat(100);
        let source = format!("First Name\r\n{}\r\n", name);
        let vcf = convert(&source, "csv", "vcf").unwrap().0;
        assert!(vcf.contains("\r\n "));
        assert!(vcf.split("\r\n").all(|s| s.len() <= 75));
        let result = convert(&vcf, "vcf", "json").unwrap().0;
        assert!(result.contains(&name));
    }

    #[test]
    fn apple_group_and_csv_aliases() {
        let vcf = "BEGIN:VCARD\nVERSION:4.0\nFN:Alice Example\nitem1.TEL;TYPE=cell:tel:+12025550101\nNOTE:PRIVATE\nEND:VCARD\n";
        let csv = convert(vcf, "vcf", "csv").unwrap().0;
        assert!(csv.contains("+12025550101") && !csv.contains("PRIVATE"));
        let csv = "\u{feff}Given Name,Family Name,E-mail 1 - Type,E-mail 1 - Value,Notes\r\nAlice,Example,Work,a@example.org,\"PRIVATE\nNOTE\"\r\n";
        let out = convert(csv, "csv", "vcf").unwrap().0;
        assert!(out.contains("EMAIL;TYPE=WORK:a@example.org"));
        assert!(out.contains("FN:Alice Example"));
        assert!(!out.contains("PRIVATE"));
    }

    #[test]
    fn both_email_header_spellings_round_trip() {
        for word in ["Email", "E-mail"] {
            let src = format!(
                "First Name,{0} 1 - Label,{0} 1 - Value\r\nMira,Work,mira@example.org\r\n",
                word
            );
            let first = convert(&src, "csv", "csv").unwrap().0;
            assert_eq!(convert(&first, "csv", "csv").unwrap().0, first);
            let json = convert(&first, "csv", "json").unwrap().0;
            assert!(json.contains(r#"{"label": "Work", "value": "mira@example.org"}"#));
        }
    }

    #[test]
    fn reject_unsafe_or_ambiguous_fields() {
        for src in [
            r#"{"name":"=1+2"}"#,
            r#"{"name":"\ufeff+1"}"#,
            r#"{"name":"X\nN:other"}"#,
            r#"{"name":"X","phones":["+12025550101*2"]}"#,
            r#"{"name":"X","emails":["a@invalid.test"]}"#,
            r#"{"name":"X","urls":["https://example.org@invalid.test/"]}"#,
            r#"{"name":"X","urls":["https://example.org.invalid.test/"]}"#,
            r#"{"name":"X","urls":["javascript:void(0)"]}"#,
            r#"{"name":"X","phones":[{"value":"0101","label":"=1+2"}]}"#,
            r#"{"name":"X","org":"A;=1+2;B"}"#,
            r#"{"name":"X","org":"A; \"=1+2&\""}"#,
            r#"{"name":"X","share":false}"#,
            "[]",
        ] {
            assert!(convert(src, "json", "csv").is_err());
        }
        assert!(convert(r#"{"name":"X","org":"A; \"B\"; C-D"}"#, "json", "csv").is_ok());
        for src in [
            "First Name,First Name\nX,X",
            "First Name\nX,Y",
            "Name\n\"X",
            "Name\n\"X\"Y",
            "Name,Share\nX,false",
            "Name\n\"X\r\nY\"",
        ] {
            assert!(convert(src, "csv", "json").is_err());
        }
        for body in [
            "VERSION:2.1",
            "VERSION:3.0\nCLASS:PRIVATE",
            "VERSION:4.0\nFN:Y",
            "VERSION:4.0\nBEGIN:VCARD",
            "VERSION:3.0\nTEL;ENCODING=b:AAAA",
        ] {
            let input = format!("BEGIN:VCARD\nFN:X\n{}\nEND:VCARD", body);
            assert!(convert(&input, "vcf", "json").is_err());
        }
        assert!(convert("BEGIN:VCARD\nVERSION:4.0\nFN:X", "vcf", "json").is_err());
    }

    #[test]
    fn encoded_fields_are_refused_and_quoted_colons_kept() {
        let read = |line: &str| {
            let input = format!("BEGIN:VCARD\nVERSION:3.0\n{}\nEND:VCARD\n", line);
            convert(&input, "vcf", "json").map(|out| out.0)
        };
        for line in [
            "FN;QUOTED-PRINTABLE:=41=42",
            "FN;BASE64:QUI=",
            "FN;X=1;quoted-Printable:=41",
            "FN;QUOTED-\r PRINTABLE:=41",
            "FN;X=\"a:b\";BASE64:QUI=",
            "FN;CHARSET=ISO-8859-1:Mira",
        ] {
            assert_eq!(read(line), Err("Use plain UTF-8 vCard fields"), "{}", line);
        }
        for line in [
            "FN:Mira",
            "FN;X=\"a:b\":Mira",
            "FN;CHARSET=US-ASCII:Mira",
            "FN;CHARSET=\"UTF-8\":Mira",
        ] {
            assert!(read(line).unwrap().contains("\"Mira\""), "{}", line);
        }
        assert!(read("FN;X=\"a:Mira").is_err());
    }

    #[test]
    fn ten_thousand_records_read_back() {
        let mut csv = String::from("First Name,Phone 1 - Value,E-mail 1 - Value\n");
        for i in 0..10000 {
            csv.push_str(&format!("P{i},0101,p{i}@example.org\n"));
        }
        let json = convert(&csv, "csv", "json").unwrap().0;
        assert_eq!(convert(&json, "json", "vcf").unwrap().1, 10000);
    }

    #[test]
    fn output_too_large_to_read_back_warns() {
        let warns = |rows: usize| {
            let mut csv = String::from("First Name,Last Name,Phone 1 - Value,E-mail 1 - Value\n");
            let last = "x".repeat(200);
            for i in 0..rows {
                csv.push_str(&format!("P{i},{last},0101,p{i}@example.org\n"));
            }
            let (json, _, warnings) = convert(&csv, "csv", "json").unwrap();
            let large = json.len() > INPUT_LIMIT;
            assert_eq!(convert(&json, "json", "vcf").is_err(), large);
            assert_eq!(warnings.iter().any(|w| w.contains("read it back")), large);
            large
        };
        assert!(warns(10000));
        assert!(!warns(10));
    }

    #[test]
    fn a_closed_or_full_stdout_never_panics() {
        struct Shut(io::ErrorKind);
        impl Write for Shut {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(self.0.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        say(&mut Shut(io::ErrorKind::BrokenPipe), "x");
        say(&mut Shut(io::ErrorKind::Other), "x");
    }

    #[test]
    fn guard_limits_and_no_overwrite() {
        assert!(run(&["input.json".into(), "output.vcf".into()]).is_err());
        assert!(convert(&"x".repeat(INPUT_LIMIT + 1), "json", "vcf").is_err());
        let dir = std::env::temp_dir().join(format!("nodo-fixtures-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let dest = dir.join("result.vcf");
        save(&dest, b"original").unwrap();
        assert!(save(&dest, b"replacement").is_err());
        assert_eq!(std::fs::read(&dest).unwrap(), b"original");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(dest.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
        std::fs::remove_file(dest).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
