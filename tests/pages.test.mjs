import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

const read=page=>readFile(new URL('../'+page,import.meta.url),'utf8');

test('web and demo pages keep a closed policy with no inline code',async()=>{
 for(const page of ['web/index.html','demo/index.html']){
  const html=await read(page),csp=html.match(/http-equiv="Content-Security-Policy" content="([^"]+)"/)[1];
  assert.match(csp,/default-src 'none'/,page);
  assert.match(csp,/base-uri 'none'; form-action 'none'/,page);
  assert.doesNotMatch(csp,/unsafe-inline|'unsafe-eval'|https?:|\*/,page);
  assert.doesNotMatch(html,/<style|\sstyle=|\son\w+=|<script(?![^>]*src=)/,page);
 }
});

test('the OCR setup names only local files',async()=>{
 const scan=await read('web/scan.js');
 assert.doesNotMatch(scan,/cdn|jsdelivr/i);
 for(const part of ["workerPath: localAsset(","corePath: localAsset(","langPath: localAsset(","cacheMethod: 'none'","workerBlobURL: false"])
  assert.ok(scan.includes(part),part);
});

test('an open contact has its own top heading, since the list heading is hidden',async()=>{
 assert.match(await read('web/app.js'),/<h1>\$\{esc\(c\.name\)\}<\/h1>/);
 const css=await read('web/style.css');
 assert.ok(css.includes('.detail aside{display:none}'));
 assert.doesNotMatch(css,/\.card h2/);
});

test('every field in the import and scan dialogs has a name',async()=>{
 const app=await read('web/app.js');
 for(const id of ['file','photo','raw'])assert.match(app.match(new RegExp(`<(?:input|textarea)[^>]* id="${id}"[^>]*>`))[0],/ aria-label="[^"]+"/,id);
});

test('keyboard focus moves on when its control goes away',async()=>{
 const app=await read('web/app.js');
 for(const part of ["else $('close').focus()","render();$('back').focus()","querySelector('.active').focus()","($('back')||$('add')).focus()","if(document.activeElement===document.body)from.focus()"])
  assert.ok(app.includes(part),part);
});

test('the demo card says in text which number was crossed out',async()=>{
 const html=await read('demo/index.html');
 assert.doesNotMatch(html,/<(?:del|ins)\b[^>]*aria-label/);
 assert.ok(html.includes('<del><span class="sr">Crossed out phone number: </span>+1 202 555 0111</del>'));
 assert.ok(html.includes('<ins><span class="sr">Handwritten replacement: </span>+1 202 555 0142</ins>'));
 assert.match(await read('demo/style.css'),/\.sr\{position:absolute;clip-path:inset\(50%\);width:1px;height:1px;overflow:hidden;white-space:nowrap\}/);
});
