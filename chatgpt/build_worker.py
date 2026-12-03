"""Write the private demonstration worker to stdout."""
import json
from server import HERE, CARD, widget
source = (HERE / 'worker.mjs').read_text()
print(source.replace('__WIDGET__',json.dumps(widget())).replace('__CARD__',json.dumps(CARD)))
