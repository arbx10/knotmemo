import {makeVCard,makeCSV,readVCards,readCSV} from './cards.js'
import {qr} from './qr.js'
import {parseScan,scanImage} from './scan.js'
const $=id=>document.getElementById(id)
const paths={
 plus:'M12 4v16M4 12h16',import:'M12 16V3m-6 6 6-6 6 6M4 15v5h16v-5',
 scan:'M3 8V4h5M16 4h5v4M3 16v4h5M16 20h5v-4M4 12h16',
 search:'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6',
 sort:'M4 6h11M4 12h8M4 18h5M18 5v14l-3-3M18 19l3-3',
 close:'M5 5l14 14M19 5 5 19',back:'M15 5l-7 7 7 7',next:'M9 5l7 7-7 7',
 copy:'M9 9h11v12H9zM15 6V3H4v12h2',edit:'M4 16L17 3l4 4L8 20l-5 1zM14 6l4 4',
 qr:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM15 14h2v3h4M15 20v1M21 21h-2',
 mail:'M2 5h20v14H2zM2 5l10 8L22 5',download:'M12 3v12l-5-5m5 5 5-5M4 16v5h16v-5',
 phone:'M4 3h5l1 5-3 2c2 4 3 5 7 7l2-3 5 1v5c0 3-7 1-10-1-6-4-10-13-7-16z',
 globe:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2q-8 10 0 20 8-10 0-20',
 lock:'M5 10h14v11H5zM8 10V7a4 4 0 1 1 8 0v3M12 14v3',
 trash:'M3 6h18M6 6l1 15h10l1-15M10 3h4M10 10v7m4-7v7'}
const icon=k=>'<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="'+paths[k]+'"/></svg>'
document.querySelectorAll('[data-i]').forEach(e=>e.insertAdjacentHTML('afterbegin',icon(e.dataset.i)))
const esc=s=>String(s??'').replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
let contacts=[
 ['Aiko Mori','Art Director','Fieldwork Studio','Tokyo design meetup. Ask about her next print exhibition.'],
 ['Dev Kapoor','Engineer','Copper Labs','Met at an open-source workshop.'],
 ['Leena Shah','Architect','Studio North','Introduced by Dev at the design fair.'],
 ['Maya Chen','Product Designer','Paper Plane','Discussed accessible typography.'],
 ['Noah Ellis','Photographer','Still Light','Send the exhibition list.'],
 ['Priya Rao','Editor','Common Press','Met at the book fair.'],
 ['Sam Rivera','Illustrator','Offset Studio','Ask about the new portfolio.']
].map(([name,title,company,notes],i)=>({name,title,company,notes,phones:['+1 202 555 010'+i],emails:[name.split(' ')[0].toLowerCase()+'@example.com'],urls:['https://'+company.replaceAll(' ','').toLowerCase()+'.example.org']}))
let selected=contacts[0],direction=1,timer
const fields={phones:['phone','Phone'],emails:['mail','Email'],urls:['globe','Website']}
function toast(s){$('toast').textContent=s;clearTimeout(timer);timer=setTimeout(()=>$('toast').textContent='',3200)}
function modal(title,html){
 $('modalTitle').textContent=title;$('content').innerHTML=html;$('error').textContent=''
 if(!$('modal').open)$('modal').showModal();else $('close').focus()
}
const close=()=>$('modal').close()
$('close').onclick=close
$('modal').onclose=()=>{$('content').replaceChildren()}
function choose(c){selected=c;$('query').value='';document.body.classList.add('detail');render();$('back').focus();window.scrollTo(0,0)}
function list(){
 const q=$('query').value.toLowerCase().trim()
 const visible=contacts.filter(c=>[c.name,c.company,c.title,c.notes,...c.emails,...c.phones,...c.urls].join(' ').toLowerCase().includes(q)).sort((a,b)=>direction*a.name.localeCompare(b.name))
 $('count').textContent=visible.length
 $('list').innerHTML=visible.map(c=>`<button class="row ${selected===c?'active':''}" aria-pressed="${selected===c}"><span class="avatar">${esc(c.name.split(/\s+/).slice(0,2).map(v=>Array.from(v)[0]).join('').toUpperCase())}</span><span class="who"><b>${esc(c.name)}</b><small>${esc(c.company||c.title||c.emails[0])}</small></span>${selected===c?icon('next'):''}</button>`).join('')||'<p class="empty">No contacts found.</p>'
 Array.from($('list').querySelectorAll('button')).forEach((b,i)=>b.onclick=()=>choose(visible[i]))
}
$('query').oninput=list
$('sort').onclick=()=>{direction*=-1;$('sort').ariaLabel=direction===1?'Sort descending':'Sort ascending';list()}
function render(){
 list();const c=selected
 if(!c){$('profile').innerHTML='<h2>Add your first sample contact</h2>';document.body.classList.remove('detail');return}
 const art=Array.from({length:32},(_,i)=>`<ellipse cx="170" cy="170" rx="137" ry="64" transform="rotate(${i*5.625} 170 170)"/>`).join('')
 const vals=Object.keys(fields).flatMap(k=>c[k].map(value=>[...fields[k],value]))
 $('profile').innerHTML=`<button class="back ghost" id="back">${icon('back')}All contacts</button>
 <div class="card"><svg class="art" aria-hidden="true" viewBox="0 0 340 340" fill="none" stroke="#1a70ca" stroke-width="1.3" opacity=".8">${art}</svg>
 <div class="eyebrow">Contact card</div><div><h1>${esc(c.name)}</h1><p>${esc(c.title)}</p><p>${esc(c.company)}</p></div></div>
 <div class="toolbar"><button id="share" class="primary">${icon('qr')}Share card</button><button id="export">${icon('download')}Export</button><button id="edit">${icon('edit')}Edit</button><button class="ghost" id="remove" aria-label="Delete contact">${icon('trash')}</button></div>
 ${vals.map(([k,label,val])=>`<div class="field"><div class="cell"><span>${icon(k)}</span><div><small>${label}</small>${esc(val)}</div></div><button class="ghost copy" aria-label="Copy ${label.toLowerCase()}">${icon('copy')}</button></div>`).join('')}
 <div class="note"><div class="line">${icon('lock')}Private note</div>${esc(c.notes||'No notes yet.')}</div>`
 $('back').onclick=()=>{document.body.classList.remove('detail');$('list').querySelector('.active').focus()}
 document.querySelectorAll('.copy').forEach((b,i)=>b.onclick=async()=>{try{await navigator.clipboard.writeText(vals[i][2]);toast('Copied')}catch{toast('Select the text to copy it manually.')}})
 $('share').onclick=()=>share(c);$('edit').onclick=()=>edit(c)
 $('remove').onclick=()=>{modal('Delete this contact?',`<p>Remove ${esc(c.name)} from this session?</p><button class="danger" id="confirm">Delete contact</button>`);$('confirm').onclick=()=>{contacts=contacts.filter(v=>v!==c);selected=contacts[0];close();render();($('back')||$('add')).focus()}}
 $('export').onclick=()=>{modal('Export contacts',`<p>Files include all contact fields except private notes. Keep exported files private.</p><div class="stack"><button id="one">This contact · VCF</button><button id="all">All ${contacts.length} contacts · VCF</button><button id="csv">All ${contacts.length} contacts · Google CSV</button></div>`);$('one').onclick=()=>save(makeVCard(c),'contact.vcf');$('all').onclick=()=>save(contacts.map(makeVCard).join(''),'contacts.vcf');$('csv').onclick=()=>{try{save(makeCSV(contacts),'contacts.csv')}catch(err){$('error').textContent=err.message}}}
}
function save(data,name){
 const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([data],{type:name.endsWith('csv')?'text/csv;charset=utf-8':'text/vcard;charset=utf-8'}));a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),10000)
}
function edit(c={},scan=false){
 const existing=contacts.includes(c), labels={name:'Full name',title:'Job title',company:'Company',phones:'Phones',emails:'Emails',urls:'Websites',notes:'Private note'}
 modal(scan?'Review scan':existing?'Edit contact':'New contact',`<p>Use fictional data only. Enter multiple values on separate lines.</p>
 <form id="form" autocomplete="off" spellcheck="false">${scan?'<div class="note">'+esc(c.warnings.join(' '))+'</div>':''}
 ${Object.entries(labels).map(([k,l])=>`<label>${l}${k in fields||k==='notes'?`<textarea rows="2" name="${k}" maxlength="4096">${esc(Array.isArray(c[k])?c[k].join('\n'):c[k])}</textarea>`:`<input name="${k}" value="${esc(c[k])}" maxlength="200" ${k==='name'?'required':''}>`}</label>`).join('')}
 ${scan?'<label class="pick"><input required type="checkbox">I checked the fields and removed cancelled numbers.</label>':''}
 <button class="primary">Save contact</button></form>`)
 $('form').onsubmit=e=>{e.preventDefault();try{
 const values=Object.fromEntries(new FormData(e.target));values.name=values.name.trim()
 if(!values.name)throw Error('Enter a name.')
 for(const k in fields)values[k]=values[k].split('\n').map(s=>s.trim()).filter(Boolean)
 makeVCard(values);Object.assign(c,values);delete c.warnings
 if(!existing)contacts.push(c)
 close();choose(c);toast('Saved for this session')
 }catch(err){$('error').textContent=err.message}}
}
$('add').onclick=()=>edit()
function share(c){
 const options=['title','company',...Object.keys(fields)].flatMap(k=>[c[k]].flat().filter(Boolean).map(v=>[k,v]))
 modal('Share card',`<p>${esc(c.name)} will be included. Select the other details to share.</p><div class="stack">${options.map(([k,v],i)=>`<label class="pick"><input type="checkbox" value="${i}">${esc(v)}</label>`).join('')}<button id="generate" class="primary">Show QR code</button></div>`)
 $('generate').onclick=()=>{
 const out={name:c.name,phones:[],emails:[],urls:[]}
 for(const cb of $('content').querySelectorAll('input:checked')){const [k,v]=options[cb.value];if(k in fields)out[k].push(v);else out[k]=v}
 const v=makeVCard(out)
 modal('Scan to save',`<p>Nearby cameras can read the selected fields. Private notes stay out.</p><div id="code"></div><div class="stack"><button id="vcf" class="primary">Download VCF</button><button id="again">Change fields</button></div>`)
 $('vcf').onclick=()=>save(v,'contact.vcf');$('again').onclick=()=>share(c)
 try{const m=qr(v),n=m.length+8;let path=''
 m.forEach((row,y)=>row.forEach((on,x)=>{if(on)path+='M'+(x+4)+' '+(y+4)+'h1v1h-1z'}))
 $('code').innerHTML=`<svg id="qr" role="img" aria-label="Contact QR code" viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges"><rect width="100%" height="100%" fill="white"/><path d="${path}"/></svg>`
 }catch(err){$('error').textContent=err.message}}
}
$('import').onclick=()=>{
 modal('Import contacts','<p>Choose a fictional VCF or Google CSV under 5 MB. Imported notes are discarded.</p><input id="file" type="file" aria-label="Contact file" accept=".csv,.vcf"><div id="review"></div>')
 $('file').onchange=async e=>{const f=e.target.files[0],review=$('review');review.replaceChildren();$('error').textContent='';if(!f)return
 try{if(f.size>5e6)throw Error('File too large.');const s=await f.text();const items=/\.csv$/i.test(f.name)?readCSV(s):readVCards(s)
 if(!items.length)throw Error('No valid contacts.')
 review.innerHTML=`<p>${items.slice(0,5).map(x=>esc(x.name)).join(', ')}${items.length>5?'…':''}</p><button id="accept">Add ${items.length} as new contacts</button>`
 review.querySelector('button').onclick=()=>{for(const item of items)contacts.push(item);close();choose(items[0])}
 }catch(err){if($('review')===review)$('error').textContent=err.message}}
}
$('scan').onclick=()=>{
 modal('Scan a card',`<p>Use fictional English cards only. Recognition runs here. Check handwriting and strikeouts manually.</p><div class="stack"><button id="sample">Scan a sample card</button><input type="file" id="photo" aria-label="Card photo" accept="image/png,image/jpeg,image/webp"><textarea rows="5" id="raw" aria-label="Card text" placeholder="Or paste card text"></textarea><button id="parse" class="primary">Review fields</button><p role="status" id="reading"></p></div>`)
 const raw=$('raw'),read=async file=>{const status=$('reading'),from=document.activeElement;if(!file||!status)return
 status.textContent='Reading printed text locally…';$('error').textContent=''
 const controls=[$('sample'),$('photo'),$('parse'),raw];controls.forEach(el=>el.disabled=true)
 try{raw.value=await scanImage(file);status.textContent='Check the text, then review fields.'}catch(err){if($('raw')===raw)$('error').textContent=err.message;status.textContent=''}finally{controls.forEach(el=>el.disabled=false);if(document.activeElement===document.body)from.focus()}}
 $('photo').onchange=e=>read(e.target.files[0])
 $('sample').onclick=()=>{const canvas=document.createElement('canvas');canvas.width=900;canvas.height=410
 const ctx=canvas.getContext('2d');ctx.fillStyle='white';ctx.fillRect(0,0,900,410);ctx.fillStyle='black';ctx.font='40px Arial'
 ;['Iris Park','Designer','Iris Studio','iris@example.com','+1 202 555 0189'].forEach((s,i)=>ctx.fillText(s,55,75+i*68));canvas.toBlob(read)}
 $('parse').onclick=()=>{if(!raw.value.trim()){$('error').textContent='Add an image or paste text first.';return}edit(parseScan(raw.value),true)}
}
render()
