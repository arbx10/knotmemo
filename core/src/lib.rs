//! Offline, dependency-free contact interchange. Both exporters omit notes.
#![forbid(unsafe_code)]

mod csv;
mod vcard;
pub use csv::{parse_google_csv, write_google_csv};
pub use vcard::{parse_vcards, write_vcards, Version};

pub type Result<T> = std::result::Result<T, &'static str>;
pub const MAX_INPUT: usize = 5_000_000;
const MAX_CONTACTS: usize = 3_000;
const MAX_VALUES: usize = 32;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Contact {
    pub name: String,
    pub company: String,
    pub title: String,
    pub phones: Vec<String>,
    pub emails: Vec<String>,
    pub urls: Vec<String>,
    /// Local only. Never serialized in shared exports.
    pub notes: String,
}

/// Contact methods are selected by zero-based index, not by category.
/// Default exports only the display name.
#[derive(Default)]
pub struct Selection {
    pub company: bool,
    pub title: bool,
    pub phones: Vec<usize>,
    pub emails: Vec<usize>,
    pub urls: Vec<usize>,
}

impl Contact {
    pub fn select(&self, fields: &Selection) -> Result<Self> {
        fn pick(v: &[String], indices: &[usize]) -> Result<Vec<String>> {
            if indices.len() > MAX_VALUES {
                return Err("too many selected values");
            }
            indices
                .iter()
                .map(|&i| v.get(i).cloned().ok_or("selection out of range"))
                .collect()
        }
        Ok(Self {
            name: self.name.clone(),
            company: if fields.company {
                self.company.clone()
            } else {
                String::new()
            },
            title: if fields.title {
                self.title.clone()
            } else {
                String::new()
            },
            phones: pick(&self.phones, &fields.phones)?,
            emails: pick(&self.emails, &fields.emails)?,
            urls: pick(&self.urls, &fields.urls)?,
            notes: String::new(),
        })
    }

    fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty() {
            return Err("missing contact name");
        }
        for values in [&self.phones, &self.emails, &self.urls] {
            if values.len() > MAX_VALUES {
                return Err("too many values in a contact field");
            }
            if values
                .iter()
                .any(|x| x.trim().is_empty() || x.chars().any(char::is_control))
            {
                return Err("empty or invalid contact method");
            }
        }
        for s in [&self.name, &self.company, &self.title] {
            if s.chars()
                .any(|x| x.is_control() && !matches!(x, '\n' | '\r' | '\t'))
            {
                return Err("invalid control character");
            }
        }
        for u in &self.urls {
            let Some((scheme, rest)) = u.split_once("://") else {
                return Err("expected web URL");
            };
            if !(scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
                || rest.is_empty()
                || rest.starts_with(['/', '?', '#'])
                || rest
                    .split(['/', '?', '#'])
                    .next()
                    .unwrap_or_default()
                    .contains('@')
                || u.contains('\\')
                || u.chars().any(char::is_whitespace)
            {
                return Err("expected HTTP(S) link without whitespace");
            }
        }
        Ok(())
    }
}

fn input(s: &str) -> Result<&str> {
    if s.len() > MAX_INPUT {
        return Err("input exceeds 5 MB");
    }
    if s.contains('\0') {
        return Err("unexpected NUL");
    }
    Ok(s.trim_start_matches('\u{feff}'))
}

const PRIVATE: &str = "marked private, remove it or its mark before conversion";

// Name the contact by its place in the file. Never repeat its data.
fn locate(error: &'static str, finished: usize) -> String {
    if error == PRIVATE {
        format!("contact {} is {error}", finished + 1)
    } else {
        error.to_owned()
    }
}

// The sharing marks that the skill converters know. An unclear value counts as private.
fn marked_private(marker: &str, value: &str) -> bool {
    let public: &[&str] = match marker {
        "CLASS" | "privacy" => &["public"],
        "X-SHARE" | "share" => &["true", "yes", "y", "on", "1"],
        "X-PRIVATE" | "private" => &["false", "no", "n", "off", "0"],
        "X-STATUS" | "status" => &["current", ""],
        _ => return false,
    };
    !public.iter().any(|x| value.trim().eq_ignore_ascii_case(x))
}

fn validate_all(cards: &[Contact]) -> Result<()> {
    if cards.is_empty() || cards.len() > MAX_CONTACTS {
        return Err("expected 1 to 3000 contacts");
    }
    cards.iter().try_for_each(Contact::validate)
}

fn clean_lines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}
