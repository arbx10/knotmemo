"""NODO offline fixture demonstrator, exposed through Streamable HTTP."""
import base64
import hashlib
import json
import os
import re
from pathlib import Path
from typing import Literal

from mcp.server.fastmcp import FastMCP
from mcp.types import ToolAnnotations

URI = "ui://nodo/review-v1.html"
MIME = "text/html;profile=mcp-app"
HERE = Path(__file__).resolve().parent
CARD = {
    "name": "Mira Sample", "family": "Sample", "given": "Mira",
    "company": "Example Studio", "title": "Design lead",
    "email": "mira@example.com", "phone": "+12025550142",
    "previous": "+12025550111", "site": "https://example.com/mira",
}
SERVER = FastMCP(
    "NODO", host="127.0.0.1", port=int(os.getenv("NODO_PORT", "8787")),
    stateless_http=True, json_response=True, log_level="WARNING",
)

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
def review_sample(preset: Literal["work", "minimal"] = "work") -> dict[str, object]:
    """Choose a field preset for the fixed demonstration card."""
    return {"demo": "nodo-v1", "preset": preset, "contact": CARD,
            "notice": "Fictional sample. Confirm the replacement number before including it."}

if __name__ == "__main__":
    SERVER.run(transport="streamable-http")
