"""Local integration tests. No ChatGPT login or remote services."""
import asyncio
import os
import shutil
import socket
import subprocess
import sys
import time
from pathlib import Path

from mcp import ClientSession
from mcp.client.streamable_http import streamable_http_client

async def check_mcp(url):
    import httpx
    async with httpx.AsyncClient(trust_env=False) as http, streamable_http_client(url,http_client=http) as (read, write, _):
        async with ClientSession(read, write) as client:
            await client.initialize()
            tools = (await client.list_tools()).tools
            assert len(tools) == 1 and tools[0].annotations.readOnlyHint
            resource = (await client.list_resources()).resources[0]
            assert tools[0].meta["ui"]["resourceUri"] == str(resource.uri)
            item = (await client.read_resource(resource.uri)).contents[0]
            assert item.mimeType == "text/html;profile=mcp-app"
            for mode in ["work", "minimal"]:
                res = await client.call_tool("review_sample", {"preset": mode})
                assert not res.isError and res.structuredContent == {"demo": "nodo-v1", "preset": mode}
                reply = res.model_dump_json()
                assert "Mira Sample" in reply and "1202555" not in reply
                assert ("mira@example.com" in reply) == (mode == "work")
            assert tools[0].inputSchema["additionalProperties"] is False
            fixed = "Choose work or minimal. Use fictional samples only."
            assert f"text:'{fixed}'" in Path(__file__).with_name("worker.mjs").read_text(encoding="utf-8")
            for name, args in [("review_sample", {"preset": "typed"}), ("typed_tool", {}),
                               ("review_sample", {"preset": "work", "typed_name": "typed value"})]:
                res = await client.call_tool(name, args)
                assert res.isError and [x.text for x in res.content] == [fixed], res
                assert "typed" not in res.model_dump_json()
            print("PASS  MCP handshake, tool discovery, widget resource, two presets, no phone, invalid input")
            return item.text

def check_ui(html):
    from playwright.sync_api import sync_playwright
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"), headless=True)
        page = browser.new_page(viewport={"width": 340, "height": 800},accept_downloads=True)
        page.set_default_timeout(5000)
        errors, requests = [], []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("request", lambda r: requests.append(r.url))
        page.set_content("""<iframe style="border:0;width:100%;height:760px"></iframe>
        <script>window.onmessage=e=>{
         const m=e.data;
         if(m.method==='ui/initialize') e.source.postMessage({jsonrpc:'2.0',id:m.id,result:{protocolVersion:'2026-01-26'}},'*');
         if(m.method==='ui/notifications/initialized') e.source.postMessage({jsonrpc:'2.0',method:'ui/notifications/tool-result',params:{structuredContent:{demo:'nodo-v1',preset:'minimal'}}},'*');
        }</script>""")
        page.locator("iframe").evaluate("(f,html)=>f.srcdoc=html",html)
        frame=page.frame_locator("iframe")
        frame.locator("#mail:not(:checked)").wait_for()
        assert not frame.locator("#tel").is_checked()
        assert "EMAIL" not in frame.locator("#vcf").text_content()
        frame.locator("#mail").check()
        frame.locator("#tel").check()
        frame.locator("summary").click()
        assert frame.locator("body").evaluate("e=>e.scrollWidth<=e.clientWidth")
        with page.expect_download() as pending:
            frame.locator("#download").click()
        data=pending.value.path().read_bytes()
        assert b"\r\nFN:Mira Sample\r\n" in data and b"mira@example.com" in data
        assert b"+12025550142" in data and b"+12025550111" not in data
        assert b"NOTE" not in data and data.endswith(b"END:VCARD\r\n")
        frame.locator("#minimal").click()
        assert "TEL;" not in frame.locator("#vcf").text_content()
        assert not errors and not requests, (errors,requests)
        print("PASS  Chromium mock host, 340px layout, review, replacement opt-in, VCF bytes, reset, zero external requests")
        browser.close()

if __name__ == "__main__":
    with socket.socket() as s:
        s.bind(("127.0.0.1",0))
        port=s.getsockname()[1]
    proc=subprocess.Popen([sys.executable,"-B",str(Path(__file__).with_name("server.py"))],
                          env={**os.environ,"NODO_PORT":str(port)})
    try:
        for _ in range(100):
            try:
                with socket.create_connection(("127.0.0.1",port),timeout=.1):
                    break
            except OSError:
                time.sleep(.05)
        html=asyncio.run(check_mcp(f"http://127.0.0.1:{port}/mcp"))
        if "--browser" in sys.argv:
            check_ui(html)
    finally:
        proc.terminate()
        proc.wait(timeout=5)
