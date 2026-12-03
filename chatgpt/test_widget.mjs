/** Execute the bundled widget script in a test-only in-memory DOM adapter. */
import assert from "node:assert/strict";
import vm from "node:vm";
import {execFileSync} from "node:child_process";
import {fileURLToPath} from "node:url";
const html=execFileSync(process.env.PYTHON || "python3",["-B","-c","import server; print(server.widget())"],{cwd:fileURLToPath(new URL(".",import.meta.url)),encoding:"utf8"});
const els={}, sent=[];
let receive, downloaded, clicked=false;
const element=id=>els[id]??={addEventListener(k,handler){this[k]=handler},getBoundingClientRect(){return {height:500}}};
const parent={postMessage:m=>sent.push(m)};
const env={parent, window:{}, Blob, URL:{createObjectURL(b){downloaded=b;return "blob:test"},revokeObjectURL(){}},
    addEventListener:(k,fn)=>{receive=fn},setTimeout:fn=>fn(),ResizeObserver:class {observe(){}},
    document:{getElementById:element,querySelector:element,createElement:()=>({remove(){},click(){clicked=true}}),body:{append(){}}}};
vm.runInNewContext(html.match(/<script>([\s\S]+?)<\/script>/)[1],env);
assert.equal(sent[0].method,"ui/initialize");
const deliver=data=>receive({source:parent,data:{jsonrpc:"2.0",...data}});
deliver({id:1,result:{}});
assert.equal(sent[1].method,"ui/notifications/initialized");
const preset=value=>deliver({method:"ui/notifications/tool-result",params:{structuredContent:{demo:"knotmemo-v1",preset:value}}});
assert.match(els.vcf.textContent,/EMAIL/);
assert.doesNotMatch(els.vcf.textContent,/TEL;/);
preset("minimal");
assert.doesNotMatch(els.vcf.textContent,/EMAIL/);
els.tel.checked=true;els.fieldset.change();preset("work");
els.download.onclick();
assert(clicked);
const text=await downloaded.text();
assert.equal(text,"BEGIN:VCARD\r\nVERSION:3.0\r\nN:Sample;Mira;;;\r\nFN:Mira Sample\r\nTEL;TYPE=CELL:+12025550142\r\nEND:VCARD\r\n");
assert.doesNotMatch(text,/NOTE|12025550111/);
els.minimal.onclick();
assert.doesNotMatch(els.vcf.textContent,/TEL;/);
console.log("PASS  widget mock host, presets, replacement opt-in, exact VCF bytes, privacy, reset");
