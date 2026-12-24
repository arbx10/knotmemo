"""Write the private demonstration worker to stdout."""
import json
from server import HERE, CARD, policy, widget
source = (HERE / 'worker.mjs').read_text()
html = widget()
for mark, value in {'__CSP__': policy(html), '__CARD__': CARD, '__WIDGET__': html}.items():
    source = source.replace(mark, json.dumps(value))
print(source)
