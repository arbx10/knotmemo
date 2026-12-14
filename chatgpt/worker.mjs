// Build injects the same fictional fixture and interface used by the local MCP server.
const html = __WIDGET__, card=__CARD__
const uri='ui://knotmemo/review-v1.html', mimeType='text/html;profile=mcp-app'
const tool={name:'review_sample',title:'Review a KnotMemo sample',description:'Show a fictional visiting card. Review a corrected phone number before exporting a vCard. Never supply personal information.',inputSchema:{type:'object',properties:{preset:{type:'string',enum:['work','minimal']}},additionalProperties:false},annotations:{readOnlyHint:true,destructiveHint:false,openWorldHint:false,idempotentHint:true},_meta:{ui:{resourceUri:uri},'openai/outputTemplate':uri}}
export default {async fetch(request){
 const path=new URL(request.url).pathname
 if(path==='/' && request.method==='GET')return new Response(html,{headers:{'Content-Type':'text/html;charset=UTF-8','Cache-Control':'no-store','Referrer-Policy':'no-referrer','Content-Security-Policy':"default-src 'none'; style-src 'unsafe-inline'; font-src data:; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"}})
 if(path!=='/mcp'||request.method!=='POST')return new Response(null,{status:404})
 const msg=await request.json().catch(()=>null)
 const respond=x=>Response.json({jsonrpc:'2.0',id:msg?.id??null,...x},{headers:{'Cache-Control':'no-store'}})
 const err=(code,message)=>respond({error:{code,message}}),ok=result=>respond({result})
 if(msg?.jsonrpc!=='2.0'||typeof msg.method!=='string')return err(-32600,'Invalid request')
 const caps={tools:{},resources:{}},p=msg.params||{}
 switch(msg.method){
 case 'server/discover':return ok({supportedVersions:['2026-07-28'],capabilities:caps,serverInfo:{name:'KnotMemo',version:'0.1.0'}})
 case 'initialize':return ok({protocolVersion:'2025-11-25',capabilities:caps,serverInfo:{name:'KnotMemo',version:'0.1.0'}})
 case 'notifications/initialized':return new Response(null,{status:202})
 case 'ping':return ok({})
 case 'tools/list':return ok({tools:[tool]})
 case 'resources/list':return ok({resources:[{uri,name:'KnotMemo sample',mimeType}]})
 case 'resources/read':return p.uri===uri?ok({contents:[{uri,mimeType,text:html,_meta:{ui:{csp:{connectDomains:[],resourceDomains:[]}}}}]}):err(-32602,'Unknown resource')
 case 'tools/call':{
   const a=p.arguments??{},preset=a.preset??'work'
   if(p.name!==tool.name||typeof a!=='object'||Array.isArray(a)||Object.keys(a).some(k=>k!=='preset')||!['work','minimal'].includes(preset))return ok({isError:true,content:[{type:'text',text:'Choose work or minimal. Use fictional samples only.'}]})
   const summary=preset==='minimal'?card.name:[card.name,card.title,card.company,card.email,card.site].join(' · ')
   return ok({content:[{type:'text',text:'Fictional card: '+summary+'. Review the replacement number before sharing. No phone included by default.'}],structuredContent:{demo:'knotmemo-v1',preset},_meta:{'openai/outputTemplate':uri}})
 }
 default:return err(-32601,'Method not found')
 }
}}
