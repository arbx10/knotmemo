// Runs the real web/app.js against a stub page. No browser, fictional data only.
import test from 'node:test'
import assert from 'node:assert/strict'
const els={}
const el=id=>els[id]??={focus(){},innerHTML:'',textContent:'',value:'',insertAdjacentHTML(){},replaceChildren(){this.innerHTML=''},
 querySelectorAll:()=>[],querySelector(){return this.child??={focus(){}}},showModal(){this.open=true},close(){this.open=false}}
globalThis.document={getElementById:el,querySelectorAll:()=>[],body:{classList:{add(){},remove(){}}},createElement:()=>({click(){}})}
globalThis.window={scrollTo(){}}
await import('../web/app.js')
async function importFile(name,text){
 el('import').onclick()
 await el('file').onchange({target:{files:[{name,size:text.length,text:async()=>text}]}})
 const review=el('review').innerHTML
 el('review').child.onclick()
 return review
}
const hostile='<img src=x onerror=alert(1)>"\'><script>alert(2)</script>'
test('Imported and scanned text never becomes live markup',async()=>{
 const seen={review:await importFile('a.vcf',`BEGIN:VCARD\nVERSION:3.0\nFN:${hostile}\nORG:${hostile}\nTITLE:${hostile}\nTEL:${hostile}\nEMAIL:${hostile}\nURL:https://example.org/${hostile.replaceAll(' ','')}\nEND:VCARD`)}
 seen.list=el('list').innerHTML;seen.profile=el('profile').innerHTML
 for(const id of ['share','edit','remove']){el(id).onclick();seen[id]=el('content').innerHTML}
 el('scan').onclick();el('raw').value=`Name: ${hostile}\nCompany: ${hostile}`;el('parse').onclick();seen.scan=el('content').innerHTML
 for(const [view,html] of Object.entries(seen)){
  assert.doesNotMatch(html,/<(?:img|script)/i,view)
  assert.ok(html.includes('&lt;img src=x onerror=alert(1)&gt;&quot;'),view)
 }
})
test('A contact book past the CSV limit shows why nothing was saved',async()=>{
 await importFile('b.csv','First Name\n'+Array.from({length:3000},(_,i)=>'Mira '+i).join('\n'))
 el('export').onclick()
 assert.doesNotThrow(()=>el('csv').onclick())
 assert.match(el('error').textContent,/3,000 contacts/)
})
test('The contact form, with its private note, turns the spellchecker off',()=>{
 for(const id of ['edit','add']){el(id).onclick();assert.match(el('content').innerHTML,/<form [^>]*spellcheck="false"[^>]*>[^]*name="notes"/,id)}
})
