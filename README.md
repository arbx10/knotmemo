# NODO

Public source · Private developer preview · 0.1.0 · Fictional contacts only

> Made for India, the USA, the UK, the EU, Singapore and Canada only. We do not offer it for use in any other place. We do not offer it for use in Quebec. This notice does not change the MIT licence.

Scan a printed sample. Review the fields. Share selected details through QR or vCard.

## Try the contact book

Run from the repository root using Python 3.

```sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory web
```

Open http://127.0.0.1:8080/ on the same computer.

1. Choose **Scan card** and **Scan a sample card**.
2. Review the recognised name, company, email and phone.
3. Confirm the fields, then save. Search for Iris.
4. Choose **Share card**, tick only email, then show the QR.
5. Download the VCF. Inspect the text to confirm exclusions.

The web preview keeps edits in memory. Reloading clears them. No contact database, advertising or analytics. Exported copies and clipboard data can persist. Browser assets require a reachable host. The manifest alone does not provide a fully offline installation. Host infrastructure can process connection metadata. Never use real contact records in this build.

## Source map

- web/ contains the contact book, bundled OCR and QR code generator.
- core/ is a standalone Rust converter. See core/README.md.
- mobile/ contains Flutter source, bootstrap and tests. See mobile/README.md.
- chatgpt/ contains an MCP widget and a private hosted adapter.
- skill/ contains the current fictional-only Rust skill. Legacy Python fixtures remain for compatibility.
- [All skills and reproducible downloads](https://github.com/arbx10/mukt) include the same Rust skill.
- docs/ contains OCR limitations, notices and release gates.

## Verification

Use Node 22+, Python 3.12 and a current Rust toolchain. Flutter needs its own SDK.

```sh
node --test tests/*.test.mjs
(cd skill/scripts && python3 -B test_contacts.py)
(cd skill && rustc --edition=2021 --test scripts/contacts.rs -o tests-rust && ./tests-rust)
(cd core && cargo test --offline --locked && cargo build --release --offline --locked && node tests/web-parity.mjs)
(cd chatgpt && python3 -m pip install -r requirements.txt && python3 -B test_demo.py && node test_widget.mjs && node test_worker.mjs)
```

Use a dedicated virtual environment for the ChatGPT tests. Follow mobile/README.md for native builds.
The JavaScript, Python and Dart clients do not yet invoke the Rust library. Maintain shared parity cases before adding fields.

## Source control

This snapshot contains no deployment credentials. The fixed-text demo below is public.
Keep other demo builds private. See docs/release.md before any distribution.

Original project code uses the MIT license. Bundled assets retain their upstream notices.
See [NOTICE.md](NOTICE.md) for trade marks and fonts.

## Try NODO

- [Public demo](https://arbx10.github.io/favstar-christmas/nodo-demo/) uses preset fictional text. It accepts no uploads.
- [Download the skill ZIP](https://github.com/arbx10/knotmemo/raw/refs/heads/main/downloads/NODO-skill.zip) or [inspect its source](skill/).
  The ZIP leaves out two old Python files.
- KnotMemo is now NODO. The old ZIP link, `downloads/KnotMemo-skill.zip`, still works and gives the same file.
- [Android test wrapper](android-preview/) bundles the web preview for offline use. The Flutter project remains separate.

Use fictional examples only. The public walkthrough simulates the handwritten correction.

## Credits

Made by Raj Basu (Aparajit Basu).

Raj is a pretty weird and goofy guy. Raj keeps trying different things: daydreaming, design, business and building silly little things. Raj keeps having good luck.

- LinkedIn: <https://www.linkedin.com/in/rajbasu>
- Email: <contactrajbasu@gmail.com>
- Business phone: +91 99586 25568

Free and open source, under the MIT licence. See [CREDITS.md](CREDITS.md).

Made for India, the USA, the UK, the EU, Singapore and Canada only. We do not offer it for use in any other place. We do not offer it for use in Quebec. This notice does not change the MIT licence.
