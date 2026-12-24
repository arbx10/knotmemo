import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

const PLACES='Made for India, the USA, the UK, the EU, Singapore and Canada only. We do not offer it for use in any other place. We do not offer it for use in Quebec. This notice does not change the MIT licence.';
const MAKER='Made by Raj Basu. Free and open source, MIT licence.';

test('each page shows the places notice and its maker once',async()=>{
 for(const page of ['web/index.html','demo/index.html','chatgpt/widget.html','mobile/lib/main.dart']){
  const html=(await readFile(new URL('../'+page,import.meta.url),'utf8')).replace(/<!--[\s\S]*?-->/g,'');
  for(const line of [PLACES,MAKER]) assert.equal(html.split(line).length-1,1,page+': '+line);
 }
});

test('every notice names Canada and leaves out Quebec',async()=>{
 for(const file of ['CREDITS.md','NOTICE.md','README.md','skill/CREDITS.md','web/index.html','demo/index.html','chatgpt/widget.html','mobile/lib/main.dart']){
  const notice=(await text(file)).match(/Made for India.*?MIT licence\./g);
  assert.ok(notice,file);
  for(const line of notice)for(const part of [' Canada only.','We do not offer it for use in Quebec.'])assert.ok(line.includes(part),file+': '+part);
 }
});

test('each README shows the places notice near the top',async()=>{
 for(const folder of ['','android-preview/','chatgpt/','core/','mobile/']){
  const text=await readFile(new URL('../'+folder+'README.md',import.meta.url),'utf8');
  assert.ok(text.split('\n').slice(0,5).includes('> '+PLACES),folder+'README.md');
 }
});

const text=file=>readFile(new URL('../'+file,import.meta.url),'utf8');

test('the OCR notices name every bundled library with its licence text',async()=>{
 const notices=await text('web/ocr/THIRD-PARTY-NOTICES.txt');
 for(const name of ['Tesseract','Leptonica','Independent JPEG Group library (libjpeg)','libpng','libtiff','libwebp','zlib','giflib','OpenLibm',
  'Emscripten','musl','LLVM libc++','LLVM libc++abi','LLVM compiler-rt','regenerator-runtime','buffer','ieee754','zlib.js (zlibjs)','base64-js',
  'bmp-js','is-url','idb-keyval','wasm-feature-detect']){
  const start=notices.split('\n').findIndex(line=>line.replace(/^\d+\. /,'')===name&&/^\d/.test(line));
  assert.ok(start>0,name);
  assert.match(notices.split('\n').slice(start,start+45).join('\n'),/Source: https:[\s\S]*(?:Permission|Redistribution|TERMS AND CONDITIONS|Apache License|provided\s+that|dual licensed|2 licenses|NO WARRANTY|MIT)/i,name);
 }
 for(const line of ['Copyright (C) 2001-2020 Leptonica.  All rights reserved.','copyright (C) 1991-2014, Thomas G. Lane, Guido Vollbeding.',
  'Copyright (c) 1988-1997 Sam Leffler','Copyright (c) 2010, Google Inc.','Copyright (C) 1995-2022 Jean-loup Gailly and Mark Adler','Copyright 2008 Fair Oaks Labs, Inc.'])
  assert.ok(notices.includes(line),line);
});

test('both notice pages credit the QR mark and the project it came through',async()=>{
 for(const page of ['docs/notices.md','web/NOTICE.txt']){
  const notice=await text(page);
  for(const line of ['QR Code is a registered trade mark of DENSO WAVE INCORPORATED.','That project is under the Apache Licence 2.0.','A copy of that licence is in web/ocr/LICENSE.'])
   assert.ok(notice.includes(line),page+': '+line);
 }
 assert.match(await text('web/ocr/LICENSE'),/Apache License\s+Version 2\.0, January 2004/);
});

test('both notice pages point at the OCR notices',async()=>{
 for(const page of ['docs/notices.md','web/NOTICE.txt']){
  const notice=await text(page);
  assert.ok(notice.includes('This software is based in part on the work of the Independent JPEG Group.'),page);
  assert.ok(notice.includes('Notices for the libraries inside the OCR engine are in web/ocr/THIRD-PARTY-NOTICES.txt.'),page);
 }
 assert.ok((await text('docs/ocr.md')).includes('web/ocr/THIRD-PARTY-NOTICES.txt'));
});
