# NODO | ChatGPT widget alpha

> Made for India, the USA, the UK, the EU and Singapore only. We do not offer it for use in any other place. This notice does not change the MIT licence.

Review one fictional visiting card and export selected fields as vCard 3.0.
The example simulates a handwritten replacement. It performs no actual OCR.
No personal input, uploads, network lookups, model calls or database.
The widget generates a download only when requested.
Private notes stay outside the tool schema and vCard.
The development server listens on loopback. A separate private adapter is deployed.

## Run locally

Use Python 3.12 and Node.js 22 or newer. From this directory:

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r requirements.txt
python3 -B server.py
```

Connect a local Streamable HTTP MCP client to `http://127.0.0.1:8787/mcp`.
Set `NODO_PORT` to change the port.
Call `review_sample` with `{"preset":"work"}` or `{"preset":"minimal"}`.
Both presets require explicit confirmation before sharing the replacement number.
The bundled HTML is a template. Read it through the MCP resource.
For a standalone preview, write the rendered template locally:

```sh
python3 -B -c 'import server; print(server.widget())' > /tmp/nodo-preview.html
```

Open that file locally. The standalone preset defaults to work.
Embedded hosts may restrict downloads. The expanded text remains selectable.
This generator handles only the bundled fixture. Never substitute untrusted strings.

## Verification

```sh
python3 -B test_demo.py
node test_widget.mjs
```

Both passed locally using Python 3.12.16, MCP 1.29.0 and Node 24.22.3.
MCP tests cover real local HTTP discovery, resource retrieval and preset validation.
The Node test runs the actual script against simulated DOM and host objects.
It checks opt-in, exact CRLF bytes, exclusions and reset.
The installed Pydantic settings package emitted a nonfatal lifespan annotation warning.

Optional browser test:

```sh
python3 -m pip install playwright
python3 -m playwright install chromium
python3 -B test_demo.py --browser
```

Set `CHROMIUM_PATH` for an existing Chromium binary.
Browser validation remains pending because this environment lacked the Chromium executable.
Live ChatGPT rendering, mobile downloads and native Contacts imports remain unverified.

## Integration notes

The resource uses `text/html;profile=mcp-app` with empty external origin lists.
The tool advertises `_meta.ui.resourceUri` plus the legacy output template.
The widget accepts preset notifications exclusively from its immediate parent.
It sends initialization and size notifications only.
The private connector is installed. No public listing was submitted.
Live chat rendering still needs verification inside ChatGPT.
Review transport host settings, widget origin and privacy disclosures before deployment.

- [OpenAI app quickstart](https://developers.openai.com/plugins/build/app-quickstart)
- [OpenAI MCP server guide](https://developers.openai.com/plugins/build/mcp-server)
- [OpenAI ChatGPT component guide](https://developers.openai.com/plugins/build/chatgpt-ui)

## Private hosted adapter

Run `node test_worker.mjs` after installing the Python dependencies.
Generate the standalone Worker using `python3 -B build_worker.py > index.js`.
The adapter only accepts a fixed sample preset through MCP. No contact ingestion.
The local Python host and hosted adapter reuse the same sample and HTML.
Platform support determines whether the inline widget or text response appears.
