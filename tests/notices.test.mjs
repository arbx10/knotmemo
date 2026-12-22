import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

const PLACES='Made for India, the USA, the UK, the EU and Singapore only. We do not offer it for use in any other place. This notice does not change the MIT licence.';
const MAKER='Made by Raj Basu. Free and open source, MIT licence.';

test('each page shows the places notice and its maker once',async()=>{
 for(const page of ['web/index.html','demo/index.html','chatgpt/widget.html','mobile/lib/main.dart']){
  const html=(await readFile(new URL('../'+page,import.meta.url),'utf8')).replace(/<!--[\s\S]*?-->/g,'');
  for(const line of [PLACES,MAKER]) assert.equal(html.split(line).length-1,1,page+': '+line);
 }
});

test('each README shows the places notice near the top',async()=>{
 for(const folder of ['','android-preview/','chatgpt/','core/','mobile/']){
  const text=await readFile(new URL('../'+folder+'README.md',import.meta.url),'utf8');
  assert.ok(text.split('\n').slice(0,5).includes('> '+PLACES),folder+'README.md');
 }
});
