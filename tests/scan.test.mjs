import {test} from 'node:test';
import assert from 'node:assert/strict';
import {scanImage,parseScan} from '../web/scan.js';
import {readFile} from 'node:fs/promises';

test('printed details, multiple numbers, email, social URLs and no duplicate numbers',()=>{
 const data=parseScan('Mira Bose\nProduct Manager\nLotus Labs\n+91 98765 43210 | +1 (415) 555-0100\nTel: +919876543210\nmira@example.com\nlinkedin.com/in/mira\nhttps://example.org');
 assert.equal(data.name,'Mira Bose');
 assert.equal(data.company,'Lotus Labs');
 assert.equal(data.title,'Product Manager');
 assert.deepEqual(data.phones,['+91 98765 43210','+1 (415) 555-0100']);
 assert.deepEqual(data.emails,['mira@example.com']);
 assert.deepEqual(data.urls,['https://linkedin.com/in/mira','https://example.org/']);
 assert.ok(data.warnings.length);
});
test('explicit corrections quarantine all phone candidates',()=>{
 for(const marker of ['OLD','crossed out','~~','handwritten','\u0336','<del>']){
  const data=parseScan('Arun\n'+marker+' 1234567890\n9876543210');
  assert.deepEqual(data.phones,[]);
  assert.match(data.warnings[0],/withheld/);
 }
});
test('preserve original multilingual scripts and omit unrelated numbers',()=>{
 const data=parseScan('Name: মীরা\nCompany: 東京\nTitle: இயக்குநர்\nGSTIN: 123456789012345\nDOB: 2000-01-01\nPhone 9876O43210');
 assert.equal(data.name,'মীরা'); assert.equal(data.company,'東京');assert.equal(data.title,'இயக்குநர்');
 assert.deepEqual(data.phones,[]);
});
test('invalid input has manual fallback',async()=>{
 assert.ok(parseScan('').warnings.length);
 await assert.rejects(scanImage(new Blob(['x'],{type:'image/svg+xml'})),/Paste/);
});
test('native detection closes image and resets canvas',async t=>{
 const canvas={getContext:()=>({drawImage(){},fillRect(){}})};
 let closed=0;
 const globals={TextDetector:class{async detect(){return [{rawValue:'Asha'},{rawValue:'Bose'}];}},document:{createElement:()=>canvas},createImageBitmap:async()=>({width:800,height:500,close(){closed++}})};
 for(const [key,value] of Object.entries(globals)){
  const prev=Object.getOwnPropertyDescriptor(globalThis,key);
  Object.defineProperty(globalThis,key,{value,configurable:true});
  t.after(()=>{if(prev) Object.defineProperty(globalThis,key,prev);else delete globalThis[key]});
 }
 assert.equal(await scanImage(new Blob(['x'],{type:'image/png'})),'Asha\nBose');
 assert.equal(closed,1);assert.equal(canvas.width,0);assert.equal(canvas.height,0);
});
test('packaged engine is valid WASM and has local training data',async()=>{
 const load=filename=>readFile(new URL('../web/ocr/'+filename,import.meta.url));
 assert.equal(WebAssembly.validate(await load('tesseract-core-lstm.wasm')),true);
 assert.ok((await load('eng.traineddata')).length>1000000);
});
test('a street number or ZIP+4 is not a phone, and real numbers stay',()=>{
 const phones=s=>parseScan('Mira Bose\n'+s).phones;
 for(const s of ['1200 - 100 King St W, Toronto ON M5H 1A1','200-1055 W Hastings St, Vancouver BC','San Francisco, CA 94105-1234']) assert.deepEqual(phones(s),[],s);
 for(const s of ['(416) 555-0142','98765-43210 Mob','6123-4567 HP','1234-5678 HQ']) assert.equal(phones(s).length,1,s);
});
test('long pasted text cannot freeze the parser',()=>{
 const start=performance.now();
 for(const s of ['a'.repeat(4e5),'a.'.repeat(2e5)+'1','1 '.repeat(2e5)]) parseScan(s);
 assert.ok(performance.now()-start<4000);
});

// A maxlength would cut a paste before parseScan could warn about it.
test('the paste field lets the parser do the capping',async()=>{
 const app=await readFile(new URL('../web/app.js',import.meta.url),'utf8');
 assert.doesNotMatch(app.match(/<textarea[^>]*id="raw"[^>]*>/)[0],/maxlength/i);
});
