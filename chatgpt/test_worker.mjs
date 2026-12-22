import {execFileSync} from 'node:child_process'
import assert from 'node:assert/strict'
const source=execFileSync('python3',['-B','build_worker.py'],{cwd:new URL('.',import.meta.url)})
const {default:app}=await import('data:text/javascript;base64,'+source.toString('base64'))
const call=async(method,params={})=>(await (await app.fetch(new Request('https://example.org/mcp',{method:'POST',body:JSON.stringify({jsonrpc:'2.0',method,id:1,params})}))).json()).result
assert.ok((await call('server/discover')).capabilities.tools)
const [tool]=(await call('tools/list')).tools
assert.equal(tool.name,'review_sample')
assert.match((await call('resources/read',{uri:tool._meta.ui.resourceUri})).contents[0].text,/Mira Sample/)
assert.ok((await call('tools/call',{name:tool.name,arguments:{email:'x'}})).isError)
assert.equal((await call('tools/call',{name:tool.name,arguments:{preset:'minimal'}})).structuredContent.preset,'minimal')
console.log('PASS  worker discovery, resource, preset and input rejection')
