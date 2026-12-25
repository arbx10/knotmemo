use nodo_core::*;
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
        "BEGIN:VCARD\nVERSION:3.0\nFN;QUOTED-PRINTABLE:=41\nEND:VCARD",
        "BEGIN:VCARD\nVERSION:3.0\nFN;CHARSET=ISO-8859-1:X\nEND:VCARD",
        "BEGIN:VCARD\nVERSION:3.0\nTEL;CELL;base64:MQ==\nFN:X\nEND:VCARD",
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
    a.title = "CEO Founder".into(); // CSV export turns the line break into a space.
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
    assert!(write_google_csv(&[c.clone()]).is_err());
    for name in ["A;=1+2;B", "A; \"=1+2&\"", "A;\u{ff1d}1+2"] {
        c.name = name.into();
        assert!(write_google_csv(&[c.clone()]).is_err(), "{name}");
    }
    c.name = "A; \"B\"; C-D".into();
    c.phones = vec!["+1 202 555 0101;ext=12".into()];
    assert!(write_google_csv(&[c]).is_ok());
}
#[test]
fn csv_cells_hold_no_line_break_or_tab() {
    for mark in ["\n", "\r", "\r\n", "\t", "\n\t\n", "\u{2028}", "\u{2029}"] {
        let mut c = sample();
        for text in ["=1+2", "@SUM(1)", "- Founder"] {
            c.title = format!("A{mark}{text}");
            let out = write_google_csv(&[c.clone()]).unwrap();
            assert!(out.contains(&format!(",\"A {text}\",")), "{mark:?}{text}");
            // Only the two row ends may break a line.
            assert_eq!(out.matches(['\n', '\r', '\u{2028}', '\u{2029}']).count(), 4);
            assert!(!out.contains('\t'));
            for bad in [format!("{mark}{text}"), format!("A;{mark}{text}")] {
                c.title = bad;
                assert!(write_google_csv(&[c.clone()]).is_err(), "{:?}", c.title);
            }
        }
    }
}
#[test]
fn headers_cannot_hide_a_privacy_mark() {
    for head in [
        "\u{feff}\u{feff}Share,Name",
        "\u{feff}\u{feff}\u{feff}Share,Name",
        "\"\"\"Share\"\"\",Name",
        "Share\",Name",
    ] {
        assert!(parse_google_csv(&format!("{head}\nfalse,A\n")).is_err());
    }
    let src = "\u{feff}\u{feff}BEGIN:VCARD\nVERSION:3.0\nFN:A\nEND:VCARD";
    assert_eq!(parse_vcards(src).unwrap().len(), 1);
}
#[test]
fn contacts_marked_private_are_refused() {
    let vcard = |mark: &str| {
        let ok = "BEGIN:VCARD\nVERSION:3.0\nFN:A\nEND:VCARD";
        parse_vcards(&format!(
            "{ok}\nBEGIN:VCARD\nVERSION:3.0\nFN:B\n{mark}\nEND:VCARD"
        ))
    };
    for mark in [
        "CLASS:PRIVATE",
        "item1.class:confidential",
        "CLASS:",
        "X-SHARE:false",
        "X-PRIVATE:true",
        "X-STATUS:previous",
        // No standard defines this value, and both skill converters refuse it.
        "CLASS:Default",
    ] {
        let error = vcard(mark).err().unwrap();
        assert!(error.starts_with("contact 2 is marked private"), "{mark}");
    }
    for mark in [
        "CLASS:Public",
        "X-SHARE:TRUE",
        "X-SHARE:on",
        "X-PRIVATE:false",
        "X-STATUS:Current",
        "X-STATUS:",
    ] {
        assert!(vcard(mark).unwrap().len() == 2, "{mark}");
    }
    let csv = |head: &str, v: &str| parse_google_csv(&format!("Name,{head}\nA,\nB,{v}\n"));
    for (head, v) in [
        ("Share", "false"),
        (" SHARE ", "No"),
        ("Share", "?"),
        ("Phone 1 - Share", "false"),
        ("Private", "yes"),
        ("Privacy", "private"),
        ("Status", "previous"),
        ("Phone 1 - Status", "old"),
        ("Share", "Off"),
        ("Private", "Y"),
    ] {
        let error = csv(head, v).err().unwrap();
        assert!(
            error.starts_with("contact 2 is marked private"),
            "{head}={v}"
        );
    }
    for (head, v) in [
        ("Share", "TRUE"),
        ("Share", "Y"),
        ("Share", "on"),
        ("Private", "false"),
        ("Private", "n"),
        ("Private", "Off"),
        ("Status", "Current"),
        ("Privacy", "Public"),
    ] {
        assert!(csv(head, v).unwrap().len() == 2, "{head}={v}");
    }
}
#[test]
fn cli_uses_stdio_without_leaking_notes() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_nodo-core"))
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
#[test]
fn csv_reads_both_email_header_spellings() {
    for word in ["Email", "E-mail"] {
        let src =
            format!("First Name,{word} 1 - Label,{word} 1 - Value\nMira,Work,m@example.org\n");
        let cards = parse_google_csv(&src).unwrap();
        assert_eq!(cards[0].emails, ["m@example.org"]);
        let out = write_google_csv(&cards).unwrap();
        assert!(parse_google_csv(&out).unwrap() == cards);
    }
}
#[test]
fn csv_guard_sees_through_invisible_characters() {
    for name in ["\u{feff}=1+1", "\u{200b}=1+1", "\t@x", "＝1", "-1"] {
        let c = Contact {
            name: name.into(),
            ..Default::default()
        };
        assert!(write_google_csv(&[c]).is_err());
    }
}
#[test]
fn csv_keeps_real_phones_bare() {
    let mut c = Contact {
        name: "Mira".into(),
        phones: [
            "+1 202 555 0100",
            "+(1) 202-555-0100",
            "+1 202 555 0100 ext. 5",
            "+12025550100;ext=42",
            "+1 202 555 0100 x7",
            "+1 202 555 0100;ext=5",
            "+1 202 555 0100 x5",
        ]
        .map(String::from)
        .to_vec(),
        ..Default::default()
    };
    let out = write_google_csv(&[c.clone()]).unwrap();
    assert!(out.contains("\"+1 202 555 0100\""));
    assert!(parse_google_csv(&out).unwrap() == [c.clone()]);
    for bad in [
        "+SUM(1)", "+1+1", "+1 cmd", "+", "+()", "+1 x", "+1 x5!A1", "+1-x5", "+1-ext5", "+(1)-x7",
        "+0-ext 5", "=1",
    ] {
        c.phones = vec![bad.into()];
        assert!(write_google_csv(&[c.clone()]).is_err(), "{bad}");
    }
}
#[test]
fn csv_reads_web_marks_and_grouped_values() {
    let v = parse_google_csv(
        "First Name,Phone 1 - Value\r\n'=1+1,+1 202 555 0100 ::: +1 202 555 0101\r\n",
    )
    .unwrap();
    assert_eq!(v[0].name, "=1+1");
    assert_eq!(v[0].phones, ["+1 202 555 0100", "+1 202 555 0101"]);
    assert_eq!(
        parse_google_csv("Name\n'Oumuamua").unwrap()[0].name,
        "'Oumuamua"
    );
    // An honest apostrophe before a sign goes too. The CSV writer then refuses the name.
    let v = parse_google_csv("First Name\n'-Dash").unwrap();
    assert_eq!(v[0].name, "-Dash");
    assert!(write_google_csv(&v).is_err());
    assert!(write_vcards(&v, Version::V3).unwrap().contains("FN:-Dash"));
}
#[test]
fn vcard_escapes_unicode_line_separators_and_reads_mailto() {
    let c = Contact {
        name: "Mira\u{2028}TEL:1\u{2029}URL:x".into(),
        ..Default::default()
    };
    let out = write_vcards(&[c], Version::V3).unwrap();
    assert!(!out.contains(['\u{2028}', '\u{2029}']));
    let v = parse_vcards("BEGIN:VCARD\nVERSION:3.0\nFN:M\nEMAIL:mailto:m@example.org\nEND:VCARD");
    assert_eq!(v.unwrap()[0].emails, ["m@example.org"]);
}
#[test]
fn hostile_files_end_quickly() {
    let big = 4_000_000;
    for s in [
        format!("First Name\n\"{}", "a".repeat(big)),
        ",".repeat(big),
        "First Name\na\0".into(),
        format!("First Name\n{}", "\n".repeat(big)),
    ] {
        assert!(parse_google_csv(&s).is_err());
    }
    let folds = format!(
        "BEGIN:VCARD\nVERSION:3.0\nFN:a{}\nEND:VCARD",
        "\n b".repeat(1_000_000)
    );
    assert_eq!(parse_vcards(&folds).unwrap()[0].name.len(), 1_000_001);
}
