// OCR runs entirely in-browser. No uploads, telemetry, object URLs, or image persistence.
const pasteHint = 'Paste the card text or enter details manually.';
const localAsset = name => new URL('./ocr/' + name, import.meta.url).href;
async function readPrintedText(canvas) {
  const {default: Tesseract} = await import('./ocr/tesseract.esm.min.js');
  const worker = await Tesseract.createWorker('eng', 1, {
    workerPath: localAsset('worker.min.js'), workerBlobURL: false,
    corePath: localAsset('tesseract-core-lstm.js'), langPath: localAsset(''),
    gzip: false, cacheMethod: 'none', errorHandler() {}
  });
  try {
    const result = await worker.recognize(canvas);
    return result.data.text.trim();
  } finally {
    await worker.terminate();
  }
}

export async function scanImage(file) {
  if (!(file instanceof Blob) || !file.size || !/^image\/(?:png|jpeg|webp|bmp)$/i.test(file.type)) {
    throw new Error('Choose a PNG, JPEG, WebP or BMP photo. ' + pasteHint);
  }
  if (file.size > 12 * 1024 * 1024) throw new Error('Crop the card below 12 MiB. ' + pasteHint);
  if (!globalThis.createImageBitmap || !globalThis.document) throw new Error('Browser image decoding unavailable. ' + pasteHint);
  let bitmap;
  try { bitmap = await createImageBitmap(file); }
  catch { throw new Error('Cannot decode this photo. ' + pasteHint); }
  const canvas = document.createElement('canvas');
  try {
    const ratio = Math.min(1, 2400 / Math.max(bitmap.width, bitmap.height));
    canvas.width = Math.max(1, Math.round(bitmap.width * ratio));
    canvas.height = Math.max(1, Math.round(bitmap.height * ratio));
    const ctx = canvas.getContext('2d', {alpha:false});
    ctx.fillStyle = '#fff';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    bitmap.close();
    bitmap = null;
    if (typeof globalThis.TextDetector === 'function') {
      try {
        const parts = await new globalThis.TextDetector().detect(canvas);
        const text = parts.map(part => part.rawValue?.trim()).filter(Boolean).join('\n');
        if (text) return text;
      } catch { /* Use same-origin WASM instead. */ }
    }
    const text = await readPrintedText(canvas);
    if (text) return text;
  } catch {
    throw new Error('Local OCR unavailable. Check bundled OCR assets and browser support. ' + pasteHint);
  } finally {
    bitmap?.close();
    canvas.width = canvas.height = 0;
  }
  throw new Error('No text detected. Try a clearer, tighter crop. ' + pasteHint);
}

const role = /\b(?:co[- ]?founder|founder|ceo|cto|cfo|coo|vp|chief|director|designer|manager|engineer|developer|president|analyst|consultant|partner|architect|executive|professor|head of|associate|lead|officer)\b/i;
const organization = /\b(?:pvt|ltd|limited|llp|llc|inc|corp|corporation|company|technologies|solutions|labs|studio|university|bank|systems|enterprises|gmbh|group)\b/i;
const uncertain = /(?:~~|[\u0335\u0336\u0337\u0338]|\b(?:old|former|changed|crossed[ -]?out|struck[ -]?(?:out|through)|strike[ -]?through|deleted|replace(?:d|ment)?|invalid|handwritten|obsolete|inactive|previous|cancelled|do not use)\b|<del\b|<s>)/i;
const uniquePush = (list, item) => { if (item && !list.includes(item)) list.push(item); };

// Candidates only. Never infer activity, ownership, or a replacement from visual order.
export function parseScan(text) {
  const out = {name:'', company:'', title:'', phones:[], emails:[], urls:[], warnings:[]};
  const free = [];
  // A card never needs more. The cap stops long pasted text from freezing the page.
  const lines = String(text ?? '').slice(0, 5000).normalize('NFC').split(/\r\n?|\n/).map(s=>s.trim()).filter(Boolean);
  if (String(text ?? '').length > 5000) out.warnings.push('Only the first 5,000 characters were read.');
  const manualReview = lines.some(line=>uncertain.test(line));
  if (manualReview) out.warnings.push('Possible correction or obsolete detail. All phone numbers withheld. Confirm manually from the original.');
  for (const line of lines) {
    if (uncertain.test(line)) continue;
    const labelled = line.match(/^(name|company|organi[sz]ation|employer|role|title|designation)\s*[:：]\s*(.+)$/i);
    if (labelled) {
      const target = /^name$/i.test(labelled[1]) ? 'name' : /^(?:role|title|designation)$/i.test(labelled[1]) ? 'title' : 'company';
      if (out[target] && out[target] !== labelled[2]) uniquePush(out.warnings,'Multiple names, roles or companies. Review remaining text manually.');
      else out[target] = labelled[2].trim();
      continue;
    }
    const remainder = line.replace(/[\p{L}\p{M}\d._%+'-]+@[\p{L}\p{M}\d.-]+\.[\p{L}]{2,}/gu, email=>{
      uniquePush(out.emails,email); return ' ';
    }).replace(/(?:https?:\/\/|www\.)[^\s<>"|]+|\b(?:[a-z0-9-]+\.)+[a-z]{2,}(?:\/[^\s<>"|]*)?/giu, raw=>{
      const value = raw.replace(/[),.;:!?]+$/,'');
      try {
        const url = new URL(/^https?:\/\//i.test(value) ? value : 'https://' + value);
        if (!url.username && !url.password) uniquePush(out.urls,url.href);
      } catch { uniquePush(out.warnings,'Check web address formatting.'); }
      return ' ';
    });
    if (line !== remainder && !/\d{3}/.test(remainder)) continue;
    if (/\d/.test(remainder)) {
      if (manualReview || /\b(?:PIN|DOB|GSTIN?|CIN|PAN|GST|zip|postal|fax|VAT|account|registration|employee id|street|address)\b/i.test(remainder)) continue;
      if (/(?:\d[ -]*[oOilISxX?][ -]*\d)|\b\d{4}[-/]\d{2}[-/]\d{2}\b/.test(remainder)) {
        uniquePush(out.warnings,'Unclear digits or date. Confirm from the original.'); continue;
      }
      for (const m of remainder.matchAll(/(?:\+\s*)?\(?\d[\d ().\-\u00a0]{4,}\d/g)) {
        const n = m[0].trim(), digits = n.replace(/\D/g,'');
        // A Canadian unit and street number, or a US ZIP+4 after its state, is not a phone.
        const before = remainder.slice(0, m.index), after = remainder.slice(m.index + m[0].length);
        if (/^\d{5}-\d{4}$/.test(n) && /\b[A-Z]{2}\s*$/.test(before)) continue;
        if (/^\d{1,5} ?- ?\d{1,5}$/.test(n) && /^\s*\p{L}.*\b(?:st|ave|avenue|rd|road|blvd|boulevard|dr|drive|way|lane|ln|cres|crescent|court|ct|hwy|highway|pl|place|sq|square|pkwy|parkway|terrace|trail)\b/iu.test(after)) continue;
        if (digits.length < 7 || digits.length > 15) {
          uniquePush(out.warnings,'Check incomplete or joined phone numbers.'); continue;
        }
        if (!out.phones.some(p=>p.replace(/\D/g,'') === digits)) out.phones.push(n);
      }
      continue;
    }
    if (!/\p{L}/u.test(line) || /[@:：]|^(?:contact|phone|mobile|tel|address|email|website|fax)$/i.test(line)) continue;
    if (!out.company && organization.test(line)) out.company = line;
    else if (!out.title && role.test(line)) out.title = line;
    else free.push(line);
  }
  if (!out.name) out.name = free.shift() ?? '';
  if (!out.company) out.company = free.shift() ?? '';
  if (!lines.length) out.warnings.push('No text provided.');
  if (out.phones.length) out.warnings.push('Confirm every digit. OCR can miss strikeouts or handwritten replacements.');
  if (lines.length) out.warnings.push('Review all fields against the original before saving.');
  return out;
}
