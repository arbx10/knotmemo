# NODO contact interchange

> Made for India, the USA, the UK, the EU and Singapore only. We do not offer it for use in any other place. This notice does not change the MIT licence.

Dependency-free Rust library and command-line converter. Processes UTF-8 text entirely in memory.
No network calls, model calls, persistence or address-book permissions.
The web client has its own JavaScript implementation.

## Build and test

Run from the core directory with Rust and Cargo installed.
The optional parity test needs Node.js and the neighbouring web directory.

```sh
cargo test --locked --offline
cargo build --release --locked --offline
node tests/web-parity.mjs
```

## Convert locally

```sh
target/release/nodo-core csv vcf3 < contacts.csv > shared.vcf
target/release/nodo-core vcf csv < contacts.vcf > google.csv
target/release/nodo-core vcf vcf4 < contacts.vcf > converted.vcf
```

Choose distinct output paths. Shell redirection truncates existing output files immediately.
A failed conversion returns a nonzero status and writes diagnostics to stderr.

## Sharing rules

The CLI converts every supported public field. Review selections before distributing output.
Import stores notes only in the in-memory library model. Both writers discard notes.
No export includes photos, unknown extensions or raw input.
The library supports per-value selection. A default selection exports only the display name.

```rust
use nodo_core::{parse_vcards, Selection, Version, write_vcards};

let cards = parse_vcards("BEGIN:VCARD\nVERSION:4.0\nFN:Mira\nTEL:00123\nEND:VCARD")?;
let selected = cards[0].select(&Selection {
    phones: vec![0],
    ..Default::default()
})?;
let share = write_vcards(&[selected], Version::V3)?;
assert!(share.contains("TEL:00123"));
Ok::<(), &'static str>(())
```

## Interchange limits

- Maximum 5,000,000 input bytes and 3,000 contacts per conversion.
- Up to 32 phones, 32 emails and 32 HTTP(S) links per person.
- Accepts UTF-8 BOM, folded Unicode lines, grouped properties and quoted CSV fields.
- Preserves display names without guessing family names. CSV uses First Name for display.
- Requires a name. Structured names fall back to prefix, given, middle, family, suffix.
- Keeps first organisation name and first title. Labels and departments are omitted.
- Expects UTF-8 text. Legacy vCard 2.1 and encoded text fields are unsupported.
- vCard 4 exports telephone values as text, preserving original number formatting.
- CSV rejects likely spreadsheet formulas, except conventional international dial strings.
- Import CSV directly into Google Contacts. Spreadsheets may reinterpret leading zeros.
- URLs receive scheme and credential checks only. No remote validation occurs.
- This subset is unsuitable for lossless backups. Keep original files separately.

## References

- [vCard 3.0](https://www.rfc-editor.org/rfc/rfc2426.html)
- [vCard 4.0](https://www.rfc-editor.org/rfc/rfc6350.html)
- [CSV quoting](https://www.rfc-editor.org/rfc/rfc4180.html)
- [Google Contacts import headers](https://support.google.com/contacts/answer/15147365?hl=en&co=GENIE.Platform%3DDesktop)
