use knotmemo_core::*;
fn sample() -> Contact {
    Contact {
        name: "তামিল 日本語 தமிழ் राज, A;B \\ Q".repeat(5),
        company: "K, \"Open\";公司".into(),
        title: "CEO\nFounder".into(),
        phones: vec!["+91 90000 00000".into(), "00123".into()],
        emails: vec!["one@example.org".into(), "two@example.org".into()],
        urls: vec![
            "https://example.org/a,b;c?d=1&x=2".into(),
            "https://example.org/portfolio".into(),
        ],
        notes: "CONFIDENTIAL".into(),
    }
}
#[test]
fn vcard_versions_unicode_and_folds() {
    let mut c = sample();
    for version in [Version::V3, Version::V4] {
        let out = write_vcards(&[c.clone(), c.clone()], version).unwrap();
        assert!(out.ends_with("\r\n"));
        assert!(out.split("\r\n").all(|line| line.len() <= 75));
        assert!(out.contains("\r\n "));
        assert!(!out.contains("CONFIDENTIAL"));
        let mut public = c.clone();
        public.notes.clear();
        assert!(parse_vcards(&out).unwrap() == vec![public.clone(), public]);
        c.name.push('亜');
    }
}
#[test]
fn parse_folded_and_grouped_properties() {
    let s="\u{feff}begin:vcard\nversion:4.0\nFN:São\n\t Paulo\nitem1.TEL;X-AB=\"x:y\";VALUE=uri:tel:+12025550123;ext=42\nNOTE:only local\nPHOTO:data:image/png;base64,ABC\nX-HIDDEN:secret\nend:vcard";
    let v = parse_vcards(s).unwrap();
    assert_eq!(v[0].name, "São Paulo");
    assert_eq!(v[0].phones, ["+12025550123;ext=42"]);
    assert_eq!(v[0].notes, "only local");
    let out = write_vcards(&v, Version::V3).unwrap();
    for private in ["only local", "PHOTO", "secret", "X-HIDDEN"] {
        assert!(!out.contains(private))
    }
}
#[test]
fn structured_name_and_department() {
    let cs =
        parse_vcards("BEGIN:VCARD\rVERSION:3.0\rN:Tan;An;Lee;Dr.;Jr.\rORG:A\\;B;Dept\rEND:VCARD")
            .unwrap();
    assert_eq!(cs[0].name, "Dr. An Lee Tan Jr.");
    assert_eq!(cs[0].company, "A;B")
}
#[test]
fn malformed_vcards_fail() {
    for src in [
        "",
        "BEGIN:VCARD\nVERSION:3.0\nFN:X",
        "BEGIN:VCARD\nVERSION:2.1\nFN:X\nEND:VCARD",
        "BEGIN:VCARD\nVERSION:4.0\nNOTE:x\nEND:VCARD",
        "BEGIN:VCARD\nVERSION:3.0\nFN;ENCODING=QUOTED-PRINTABLE:X\nEND:VCARD",
        "BEGIN:VCARD\nBEGIN:VCARD\nVERSION:3.0\nFN:X\nEND:VCARD",
    ] {
        assert!(parse_vcards(src).is_err())
    }
}
#[test]
fn csv_round_trip_ragged_contacts() {
    let mut a = sample();
    let b = Contact {
        name: "K".to_owned(),
        ..Default::default()
    };
    let out = write_google_csv(&[a.clone(), b.clone()]).unwrap();
    assert!(out.contains("Email 2 - Value,Website 1 - Value"));
    assert!(!out.contains("CONFIDENTIAL"));
    a.notes.clear();
    assert!(parse_google_csv(&out).unwrap() == [a, b]);
}
#[test]
fn csv_columns_order_and_quoted_multiline() {
    let s="\u{feff}Last Name,First Name,Phone 2 - Value,Notes,Phone 1 - Value,E-mail 1 - Value\r\nO'Brien,Mia,012,\"a\r\nb\",+00123,m@example.org";
    let v = parse_google_csv(s).unwrap();
    assert_eq!(v[0].name, "Mia O'Brien");
    assert_eq!(v[0].notes, "a\r\nb");
    assert_eq!(v[0].phones, ["+00123", "012"]);
    assert_eq!(v[0].emails, ["m@example.org"]);
}
#[test]
fn invalid_csv_fails() {
    for s in [
        "Name,Name\nX,X",
        "Name\n\"A\"B",
        "Name\n\"A",
        "Name\na,b",
        "Unknown\nX",
        "Name,Phone 65 - Value\na,2",
        "Name\n",
    ] {
        assert!(parse_google_csv(s).is_err())
    }
}
#[test]
fn sharing_is_explicit_and_private_fields_stay_local() {
    let c = sample();
    let minimal = c.select(&Selection::default()).unwrap();
    assert!(
        minimal
            == Contact {
                name: c.name.clone(),
                ..Default::default()
            }
    );
    let selected = c
        .select(&Selection {
            phones: vec![1],
            company: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(selected.phones, ["00123"]);
    assert!(selected.urls.is_empty() && selected.notes.is_empty() && selected.emails.is_empty());
    assert!(c
        .select(&Selection {
            emails: vec![2],
            ..Default::default()
        })
        .is_err());
}
#[test]
fn guard_property_and_formula_injection() {
    let mut c = sample();
    c.title = "a\r\nNOTE:foo".to_string();
    assert!(!write_vcards(&[c.clone()], Version::V4)
        .unwrap()
        .contains("\r\nNOTE:"));
    c.urls = vec!["https://example.org/\r\nTEL:123".into()];
    assert!(write_vcards(&[c.clone()], Version::V4).is_err());
    c.urls = vec!["javascript:void(0)".into()];
    assert!(write_vcards(&[c.clone()], Version::V4).is_err());
    c.urls.clear();
    c.name = "   =1+1".into();
    assert!(write_google_csv(&[c]).is_err());
}
#[test]
fn cli_uses_stdio_without_leaking_notes() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_knotmemo-core"))
        .args(["csv", "vcf4"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"First Name,Notes\r\nMira,PRIVATE\r\n")
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(
        result.stdout,
        b"BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Mira\r\nEND:VCARD\r\n"
    )
}
#[test]
fn reject_embedded_url_credentials_and_limits() {
    let mut c = sample();
    c.urls = vec!["https://alice:private@example.org/".into()];
    assert!(write_google_csv(&[c.clone()]).is_err());
    c.urls.clear();
    c.phones = vec!["1".into(); 33];
    assert!(write_vcards(&[c], Version::V3).is_err());
    assert!(parse_google_csv(&"a".repeat(MAX_INPUT + 1)).is_err());
}
