"""KnotMemo offline fixture demonstrator, exposed through Streamable HTTP."""
import json
import os
from pathlib import Path
from typing import Literal

from mcp.server.fastmcp import FastMCP
from mcp.types import ToolAnnotations

URI = "ui://knotmemo/review-v1.html"
MIME = "text/html;profile=mcp-app"
HERE = Path(__file__).resolve().parent
CARD = {
    "name": "Mira Sample", "family": "Sample", "given": "Mira",
    "company": "Example Studio", "title": "Design lead",
    "email": "mira@example.com", "phone": "+12025550142",
    "previous": "+12025550111", "site": "https://example.com/mira",
}
SERVER = FastMCP(
    "KnotMemo", host="127.0.0.1", port=int(os.getenv("KNOTMEMO_PORT", "8787")),
    stateless_http=True, json_response=True, log_level="WARNING",
)

@SERVER.resource(URI, name="KnotMemo fictional contact", mime_type=MIME,
                 meta={"ui": {"prefersBorder": True, "csp": {
                     "connectDomains": [], "resourceDomains": []}}})
def widget() -> str:
    """Render the bundled example. No user-supplied strings enter HTML."""
    return (HERE / "widget.html").read_text(encoding="utf-8").replace(
        "__KM_EXAMPLE__", json.dumps(CARD).replace("<", r"\u003c")
    )

@SERVER.tool(
    title="Review a fictional KnotMemo card",
    description=("Open the KnotMemo sample contact for review and local vCard export. "
                 "Use only for this fictional demo. Never request personal details or uploads."),
    annotations=ToolAnnotations(readOnlyHint=True, destructiveHint=False,
                                openWorldHint=False, idempotentHint=True),
    meta={"ui": {"resourceUri": URI}, "openai/outputTemplate": URI},
)
def review_sample(preset: Literal["work", "minimal"] = "work") -> dict[str, object]:
    """Choose a field preset for the fixed demonstration card."""
    return {"demo": "knotmemo-v1", "preset": preset, "contact": CARD,
            "notice": "Fictional sample. Confirm the replacement number before including it."}

if __name__ == "__main__":
    SERVER.run(transport="streamable-http")
