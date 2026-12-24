# Visiting card OCR

Serve the web directory over HTTPS or localhost. Run `node --test tests/scan.test.mjs` from the repository root.

## Integration

1. Pass one JPEG, PNG, WebP or BMP photo to `await scanImage(file)`. Limit 12 MiB. Crop before scanning. Longest processed edge is 2,400 pixels.
2. Show returned text in an editable textarea. Accept pasted text there without requiring an image.
3. Pass edited text to `parseScan(text)`. Render its candidates and warnings as text, never HTML.
4. Compare against the original. Confirm every phone number before saving. Never enable automatic messaging.
5. Clear the file input and discard previews, temporary text and candidates after saving or cancelling.

This module saves no images or OCR results. A browser-provided TextDetector runs first when available. Otherwise, the bundled English printed-text model runs in a same-origin WebAssembly worker. The model downloads only when needed. The app sends no photo to any service. Browser and OS implementations of native text detection vary. Disable native detection where independently auditable processing is required.

## Review constraints

The parser withholds all numbers when explicit correction markers appear. It cannot reliably detect visual strikeouts, decipher handwriting, prove identity or establish which number works. A single apparent number still requires review. Never reconstruct obscured digits. Treat names, roles, addresses and URLs as suggestions. English label rules are heuristic. Pasted Unicode text retains original scripts. One card per scan.

Test glare, rotated cards, low light, unusual labels and mixed scripts manually. Track exact field matches and wrong active-number selection separately. No performance or accuracy claim follows from unit tests.

## Assets and hosting

The web/ocr directory includes Tesseract.js 7.0.0, tesseract.js-core 7.0.0 portable LSTM WASM and the English tessdata_fast model. Apache-2.0 licence and attribution files accompany these assets. Notices for the libraries inside them are in [THIRD-PARTY-NOTICES.txt](../web/ocr/THIRD-PARTY-NOTICES.txt). Upstream projects are [Tesseract.js](https://github.com/naptha/tesseract.js), [Tesseract.js-core](https://github.com/naptha/tesseract.js-core) and [tessdata_fast](https://github.com/tesseract-ocr/tessdata_fast). Keep asset paths unchanged. Serve JavaScript, application/wasm and binary traineddata correctly. Permit same-origin workers, same-origin asset requests and WebAssembly compilation. No CDN required. First offline scan needs previously cached OCR assets.

Browser acceptance test: serve the app locally, block third-party requests, disable TextDetector, and scan a synthetic printed card. Verify the worker, WASM and English model load locally. Check that only static assets were fetched. Inspect returned candidates before saving. Repeat on real Android and iOS hardware.
