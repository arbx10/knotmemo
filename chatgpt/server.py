"""NODO offline fixture demonstrator, exposed through Streamable HTTP."""
import base64
import hashlib
import json
import os
import re
from pathlib import Path
from typing import Literal

from mcp.server.fastmcp import FastMCP
from mcp.server.fastmcp.exceptions import ToolError
from mcp.server.fastmcp.utilities.func_metadata import ArgModelBase
from mcp.types import CallToolResult, TextContent, ToolAnnotations

URI = "ui://nodo/review-v1.html"
MIME = "text/html;profile=mcp-app"
HERE = Path(__file__).resolve().parent
CARD = {
    "name": "Mira Sample", "family": "Sample", "given": "Mira",
    "company": "Example Studio", "title": "Design lead",
    "email": "mira@example.com", "phone": "+12025550142",
    "previous": "+12025550111", "site": "https://example.com/mira",
}
REFUSAL = "Choose work or minimal. Use fictional samples only."

class Server(FastMCP):
    async def call_tool(self, name, arguments):
        """Answer every refused call with one fixed sentence, as worker.mjs does. Never repeat what was sent."""
        try:
            return await super().call_tool(name, arguments)
        except ToolError:
            return CallToolResult(isError=True, content=[TextContent(type="text", text=REFUSAL)])

SERVER = Server(
    "NODO", host="127.0.0.1", port=int(os.getenv("NODO_PORT", "8787")),
    stateless_http=True, json_response=True, log_level="WARNING",
)
# FastMCP drops unknown arguments silently. Refuse them, as worker.mjs does.
ArgModelBase.model_config["extra"] = "forbid"

def policy(html: str) -> str:
    """Allow only this page's own script and style, by hash. No network at all."""
    def digest(tag: str) -> str:
        body, = re.findall(rf"<{tag}>([\s\S]+?)</{tag}>", html)
        return "'sha256-" + base64.b64encode(hashlib.sha256(body.encode()).digest()).decode() + "'"
    return (f"default-src 'none'; script-src {digest('script')}; style-src {digest('style')}; "
            "font-src data:; base-uri 'none'; form-action 'none'")

@SERVER.resource(URI, name="NODO fictional contact", mime_type=MIME,
                 meta={"ui": {"prefersBorder": True, "csp": {
                     "connectDomains": [], "resourceDomains": []}}})
def widget() -> str:
    """Render the bundled example. No user-supplied strings enter HTML."""
    html = (HERE / "widget.html").read_text(encoding="utf-8").replace(
        "__NODO_EXAMPLE__", json.dumps(CARD).replace("<", r"\u003c")
    )
    return html.replace("__NODO_CSP__", policy(html))

@SERVER.tool(
    title="Review a fictional NODO card",
    description=("Open the NODO sample contact for review and local vCard export. "
                 "Use only for this fictional demo. Never request personal details or uploads."),
    annotations=ToolAnnotations(readOnlyHint=True, destructiveHint=False,
                                openWorldHint=False, idempotentHint=True),
    meta={"ui": {"resourceUri": URI}, "openai/outputTemplate": URI},
)
def review_sample(preset: Literal["work", "minimal"] = "work") -> CallToolResult:
    """Choose a field preset for the fixed demonstration card. Return the same as worker.mjs, so no phone."""
    shown = ["name"] if preset == "minimal" else ["name", "title", "company", "email", "site"]
    summary = " · ".join(CARD[k] for k in shown)
    return CallToolResult(
        content=[TextContent(type="text", text=f"Fictional card: {summary}. Review the replacement number "
                             "before sharing. No phone included by default.")],
        structuredContent={"demo": "nodo-v1", "preset": preset}, _meta={"openai/outputTemplate": URI})

if __name__ == "__main__":
    SERVER.run(transport="streamable-http")
