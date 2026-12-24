# NODO: scope

Read from the code on 25 Dec 2026. Update this file when the code changes.

## What it does and who uses it

- A visiting card demo. It scans a sample, checks fields and shares chosen details.
- It shares through a QR code or a vCard file.
- Users: developers and testers. It is a preview for fictional contacts only.

## Stack and hosting

- Web preview: plain JavaScript with bundled Tesseract text recognition.
- Converter: Rust. Mobile source: Flutter. Android test wrapper: Java.
- Chat widget: a Python MCP server for local use, and a JavaScript worker.
- The web preview runs on your own computer.
- GitHub Pages serves the fixed-text demo from `arbx10/favstar-christmas`.
- A private chat adapter is deployed. This repo does not name its host.

## Data it stores

- No contact database. Edits stay in memory and clear on reload.
- Exported files and clipboard text stay on your device.
- The chat adapter code stores nothing. Its host can still log connection details.

## Logins, payments and outside APIs

- Logins: none.
- Payments: none.
- Outside APIs: none in the web preview. It loads files from its own address.
- The chat adapter accepts two fixed sample choices and no contact details.

## What worries us most

- People may enter real contacts, although this build is not cleared for them.
- Text recognition misreads cards. Crossed-out or handwritten numbers need a human check.
- Four clients repeat the same export rules, so they can drift apart.
- Real phones, native builds and live chat display remain unverified.

## What users should not touch

- Real contact records. Use fictional examples only.
- The release gates in `docs/release.md`. Do not skip them.
- Files in `web/ocr`, and their paths. Scanning depends on both.
- The skill ZIPs in `downloads/`. Both names must hold the same file.
- Field exclusion rules, unless every client and its tests change together.
