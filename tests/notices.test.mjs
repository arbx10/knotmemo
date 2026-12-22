import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

const PLACES='Made for India, the USA, the UK, the EU and Singapore only.';
const MAKER='Made by Raj Basu. Free and open source, MIT licence.';

test('each page shows the places notice and its maker once',async()=>{
 for(const page of ['web/index.html','demo/index.html','chatgpt/widget.html']){
  const html=await readFile(new URL('../'+page,import.meta.url),'utf8');
  for(const line of [PLACES,MAKER]) assert.equal(html.split(line).length-1,1,page+': '+line);
 }
});
