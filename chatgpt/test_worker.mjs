import {execFileSync} from 'node:child_process'
import assert from 'node:assert/strict'
const source=execFileSync(process.env.PYTHON||'python3',['-B','build_worker.py'],{cwd:new URL('.',import.meta.url)})
const {default:app}=await import('data:text/javascript;base64,'+source.toString('base64'))
const call=async(method,params={})=>(await (await app.fetch(new Request('https://example.org/mcp',{method:'POST',body:JSON.stringify({jsonrpc:'2.0',method,id:1,params})}))).json()).result
assert.ok((await call('server/discover')).capabilities.tools)
const [tool]=(await call('tools/list')).tools
assert.equal(tool.name,'review_sample')
assert.match((await call('resources/read',{uri:tool._meta.ui.resourceUri})).contents[0].text,/Mira Sample/)
assert.ok((await call('tools/call',{name:tool.name,arguments:{email:'x'}})).isError)
assert.equal((await call('tools/call',{name:tool.name,arguments:{preset:'minimal'}})).structuredContent.preset,'minimal')
const page=await app.fetch(new Request('https://example.org/')),csp=page.headers.get('Content-Security-Policy')
assert.match(csp,/script-src 'sha256-[^']+'; style-src 'sha256-/)
assert.doesNotMatch(csp,/unsafe|__/)
assert.ok((await page.text()).includes(csp.replace("; frame-ancestors 'none'",'')))
assert.equal((await app.fetch(new Request('https://example.org/mcp',{method:'POST',body:'x',headers:{'content-length':'65537'}}))).status,413)
const post=(body,headers={})=>app.fetch(new Request('https://example.org/mcp',{method:'POST',body,headers,duplex:'half'}))
const ping=size=>JSON.stringify({jsonrpc:'2.0',method:'ping',id:'é'}).padEnd(size-1)
// Send small parts, with no stated size. Count how many the worker takes.
let taken,cancelled
const stream=text=>{const bytes=new TextEncoder().encode(text);taken=0;cancelled=false;return new ReadableStream({
 pull(c){const part=bytes.slice(taken,taken+=1021);part.length?c.enqueue(part):c.close()},cancel(){cancelled=true}},{highWaterMark:0})}
let reply=await post(stream(ping(65536)))
assert.equal(reply.status,200)
assert.deepEqual(await reply.json(),{jsonrpc:'2.0',id:'é',result:{}})
assert.equal((await post(ping(65536))).status,200)
assert.equal((await post(stream(ping(65537)))).status,413)
assert.equal((await post(stream(ping(5e6)))).status,413)
assert.ok(cancelled&&taken<70000,'the worker must stop reading at the limit')
assert.equal((await post(stream(ping(65537)),{'content-length':'10'})).status,413)
for(const body of ['x','','null','[]',undefined])assert.equal((await (await post(body)).json()).error.message,'Invalid request',body)
assert.equal((await post('{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":1}}')).status,202)
const get=await app.fetch(new Request('https://example.org/mcp'))
assert.equal(get.status,405);assert.equal(get.headers.get('allow'),'POST')
assert.equal((await app.fetch(new Request('https://example.org/other'))).status,404)
console.log('PASS  worker discovery, resource, preset, input rejection and transport rules')
