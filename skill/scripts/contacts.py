#!/usr/bin/env python3
"""Convert fictional test contacts only. Never supply real contact information."""
import argparse
import csv
import io
import json
import re
import sys
from itertools import islice
from pathlib import Path

FIELDS = {'phones': ('TEL', 'Phone'), 'emails': ('EMAIL', 'Email'), 'urls': ('URL', 'Website')}
NAMES = ['last', 'first', 'middle', 'prefix', 'suffix']
COLUMNS = {'prefix': 'Name Prefix', 'first': 'First Name', 'middle': 'Middle Name',
           'last': 'Last Name', 'suffix': 'Name Suffix', 'org': 'Organization Name',
           'title': 'Organization Title'}
WARN = set()
INPUT_LIMIT = 4 * 1024 * 1024
FIELD_LIMIT = 16384
MAX_CONTACTS = 10000
MAX_METHODS = 64
MAX_COLUMNS = 512
# Refuse DEL and the Unicode line breaks. A field holding one could forge a property.
BREAKS = '\x7f\x85\u2028\u2029'
# Characters a spreadsheet reads as the start of a formula, narrow and full width.
FORMULA = re.compile(r'[\s\ufeff\u200b]*[=+\-@\uff1d\uff0b\uff0d\uff20]')
DIAL = re.compile(r'\+[ ().-]*[0-9][0-9 ().-]*')


def text(s):
    if s is None:
        return ''
    if not isinstance(s, str) or any(ord(c) < 32 or c in BREAKS for c in s):
        raise ValueError('Expected a single line of text per field')
    if len(s) > FIELD_LIMIT:
        raise ValueError('Oversized contact field')
    return s.strip()


def allowed(fields):
    """Match allowed() in contact_json.rs. Null, mistyped and mis-cased flags deny export."""
    if any(k.strip().lower() in ('share', 'status', 'private') for k in set(fields) - {'share', 'status'}):
        return False
    return fields.get('share', True) is True and fields.get('status', 'current') == 'current'


def fictional(field, value):
    """Match valid_method() in contacts.rs. These narrow rules cannot prove synthetic origin."""
    if field == 'phones':
        digits = re.sub(r'[ ().-]', '', value.removeprefix('+'))
        return bool(re.fullmatch(r'01[0-9]{2}|(?:1?[0-9]{3})?55501[0-9]{2}', digits))
    if field == 'emails':
        local, _, domain = value.partition('@')
    else:
        local, _, rest = value.partition('://')
        domain = re.split('[/?#]', rest)[0]
        if local.lower() not in ('http', 'https') or '\\' in rest:
            return False
    return bool(local) and domain.lower() in ('example.org', 'example.net', 'example.com') and not re.search(r'\s', value)


def clean(raw):
    if not isinstance(raw, dict):
        raise ValueError('Each contact must be an object')
    extra = set(raw) - set(COLUMNS) - set(FIELDS) - {'name'}
    if extra:
        WARN.add('Omitted private or unsupported JSON fields')
    c = {k: text(raw.get(k)) for k in COLUMNS}
    parts = ' '.join(c[k] for k in ('prefix','first','middle','last','suffix') if c[k])
    c['name'] = text(raw.get('name')) or parts or c['org']
    if not c['name']:
        raise ValueError('Provide a name or organisation for every record')
    for field in FIELDS:
        c[field] = []
        if not isinstance(raw.get(field, []), list):
            raise ValueError('Use arrays for phones, emails and urls')
        for item in raw.get(field, []):
            if isinstance(item, str):
                item = {'value': item}
            if not isinstance(item, dict):
                raise ValueError('Expected a string or labelled contact method')
            if not allowed(item):
                WARN.add('Excluded historical, uncertain or private contact methods')
                continue
            value, label = text(item.get('value')), text(item.get('label'))
            if not value:
                continue
            if not fictional(field, value):
                raise ValueError('Use only example.org, example.net, example.com and fictional 555-01xx numbers')
            if len(c[field]) >= MAX_METHODS:
                raise ValueError(f'Maximum {MAX_METHODS} entries per method type')
            c[field].append({'value': value, 'label': label})
    return c


def unique(pairs):
    fields = dict(pairs)
    if len(fields) != len(pairs):
        raise ValueError('Duplicate JSON key')
    return fields


def parse_json(s):
    obj = json.loads(s, object_pairs_hook=unique)
    for raw in obj if isinstance(obj, list) else [obj]:
        if isinstance(raw, dict) and not allowed(raw):
            WARN.add('Excluded historical, uncertain or private contacts')
            continue
        yield clean(raw)


def unescape(s):
    return re.sub(r'\\([nN,;\\])', lambda m: '\n' if m[1] in 'nN' else m[1], s)


def split_parts(s):
    parts, start, i = [], 0, 0
    while i < len(s):
        if s[i] == '\\':
            i += 1
        elif s[i] == ';':
            parts.append(unescape(s[start:i]))
            start = i + 1
        i += 1
    return parts + [unescape(s[start:])]


def parse_vcf(s):
    card = None
    # Split on real line ends only. splitlines() would also split inside a value.
    for line in re.sub(r'\n[ \t]', '', re.sub(r'\r\n?', '\n', s)).split('\n'):
        if not line:
            continue
        if line.upper() == 'BEGIN:VCARD':
            if card is not None:
                raise ValueError('Nested vCards')
            card = {k: [] for k in FIELDS}
            continue
        if card is None:
            raise ValueError('Missing BEGIN:VCARD')
        if line.upper() == 'END:VCARD':
            if card.pop('_version', '') not in ('3.0', '4.0'):
                raise ValueError('Only vCard 3.0/4.0 supported')
            yield clean(card)
            card = None
            continue
        # A quoted parameter may hold a colon. The property ends at the first one outside quotes.
        head = re.match(r'(?:[^":]|"[^"]*")*(?=:)', line)
        if not head:
            raise ValueError('Invalid vCard line')
        head, val = head[0], line[head.end() + 1:]
        key, *params = head.split(';')
        key = key.rsplit('.', 1)[-1].upper()
        if (key == 'CLASS' and val.lower() != 'public') or key in ('X-PRIVATE', 'X-SHARE', 'X-STATUS'):
            raise ValueError('Excluded non-public vCard. Review fixture before conversion')
        if key not in ('N','FN','TITLE','ORG','TEL','EMAIL','URL','VERSION'):
            WARN.add('Omitted notes, media or unsupported vCard properties')
            continue
        # vCard 2.1 allows the encoding's bare name, with no ENCODING= before it.
        if any(p.upper().startswith('ENCODING=') or p.upper() in ('QUOTED-PRINTABLE', 'BASE64') for p in params):
            raise ValueError('Encoded contact properties require a UTF-8 export')
        if any(p.upper().startswith('CHARSET=') and p[8:].strip('"').upper() not in ('UTF-8', 'US-ASCII')
               for p in params):
            raise ValueError('Encoded contact properties require a UTF-8 export')
        if key == 'N':
            card.update(zip(NAMES, split_parts(val)))
        elif key in ('FN','ORG','TITLE','VERSION'):
            field = {'FN':'name','ORG':'org','TITLE':'title','VERSION':'_version'}[key]
            if field in card:
                WARN.add('Only first display name, company and title exported')
                continue
            if key == 'ORG' and len(split_parts(val)) > 1:
                WARN.add('Omitted organisation hierarchy')
            card[field] = split_parts(val)[0] if key == 'ORG' else unescape(val)
        else:
            field = next(k for k,v in FIELDS.items() if v[0] == key)
            labels = [x.strip('"') for p in params if p.upper().startswith('TYPE=')
                      for x in p[5:].strip('"').split(',') if x.upper() not in ('VOICE','INTERNET','PREF')]
            if len(labels) > 1:
                WARN.add('Kept first contact label per method')
            value = unescape(val)
            if key == 'TEL':
                value = re.sub('^tel:', '', value, flags=re.I)
            card[field].append({'value': value, 'label': next(iter(labels), '')})
    if card is not None:
        raise ValueError('Missing END:VCARD')


def parse_csv(s):
    reader = csv.DictReader(io.StringIO(s, newline=''), strict=True)
    headers = reader.fieldnames or []
    if len(headers) > MAX_COLUMNS:
        raise ValueError('Too many CSV columns')
    # A stray quote stays in the name, so the name would match no rule below.
    if any('"' in h for h in headers):
        raise ValueError('Unexpected CSV quote')
    if len(set(headers)) != len(headers):
        raise ValueError('Duplicate CSV headers')
    if any(h.rsplit(' - ', 1)[-1].strip().lower() in ('share', 'status', 'private', 'privacy') for h in headers):
        raise ValueError('Use reviewed JSON for records with sharing controls')
    for row in reader:
        if None in row:
            raise ValueError('Unexpected extra CSV columns')
        c = {k: row.pop(v, '') for k,v in COLUMNS.items()}
        for k,alias in [('first','Given Name'),('last','Family Name'),('org','Organization 1 - Name'),
                        ('title','Organization 1 - Title'),('name','Name')]:
            if not c.get(k):
                c[k] = row.pop(alias, '')
        for field, (_, col) in FIELDS.items():
            c[field] = []
            pattern = r'(?:' + ('E-mail|Email' if col=='Email' else col) + r') \d+ - Value'
            for h in list(row):
                if re.fullmatch(pattern, h):
                    label = row.pop(h[:-5]+'Label', '') or row.pop(h[:-5]+'Type', '')
                    c[field].append({'value': row.pop(h), 'label': label})
        if any(row.values()):
            WARN.add('Omitted notes or unsupported CSV columns')
        yield clean(c)


def escape(s):
    return s.replace('\\','\\\\').replace(';',r'\;').replace(',',r'\,')


def fold(s):
    line = bytearray()
    for char in s:
        ch = char.encode('utf-8')
        if len(line) + len(ch) > 75:
            yield line.decode()
            line = bytearray(b' ')
        line.extend(ch)
    yield line.decode()


def vcf(cards):
    lines = []
    for c in cards:
        names = [c[k] for k in NAMES]
        if not any(names):
            names[1] = c['name']
        lines.extend(['BEGIN:VCARD','VERSION:3.0','FN:'+escape(c['name']),
                      'N:'+';'.join(map(escape,names))])
        for k in ('org','title'):
            if c[k]:
                lines.append(k.upper()+':'+escape(c[k]))
        for field,(tag,_) in FIELDS.items():
            for item in c[field]:
                label = item['label'].upper()
                if label == 'MOBILE':
                    label = 'CELL'
                prop = tag
                if label and tag != 'URL' and re.fullmatch('[A-Z0-9-]+', label):
                    prop += ';TYPE='+label
                elif label:
                    WARN.add('Some labels omitted in vCard 3.0')
                lines.append(prop+':'+(item['value'] if tag=='URL' else escape(item['value'])))
        lines.append('END:VCARD')
    return ''.join(seg+'\r\n' for line in lines for seg in fold(line))


def google_csv(cards):
    headers = list(COLUMNS.values())
    for k, (_, col) in FIELDS.items():
        for i in range(max(len(c[k]) for c in cards)):
            headers.extend([f'{col} {i+1} - Label', f'{col} {i+1} - Value'])
    out = io.StringIO(newline='')
    writer = csv.DictWriter(out, fieldnames=headers)
    writer.writeheader()
    for c in cards:
        row = {v:c[k] for k,v in COLUMNS.items()}
        if not any(c[k] for k in NAMES):
            row['First Name'] = c['name']
        elif c['name'] != ' '.join(c[k] for k in ('prefix','first','middle','last','suffix') if c[k]):
            WARN.add('Google CSV uses structured name instead of custom display name')
        for k, (_,col) in FIELDS.items():
            for i,item in enumerate(c[k],1):
                row[f'{col} {i} - Label'] = item['label']
                row[f'{col} {i} - Value'] = item['value']
        for key, value in row.items():
            if FORMULA.match(value) and not (key.startswith('Phone ') and
                    key.endswith(' - Value') and DIAL.fullmatch(value)):
                raise ValueError('Potential spreadsheet formula. Review input or export VCF instead')
            # Some regions split CSV on semicolons, even inside quotes. Check each later part as a cell.
            if any(FORMULA.match(part.lstrip(' \t"\ufeff\u200b')) for part in value.split(';')[1:]):
                raise ValueError('Potential spreadsheet formula after a semicolon. Review input or export VCF instead')
        writer.writerow(row)
    return out.getvalue()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--fictional-only', action='store_true', required=True,
                   help='Confirm synthetic test data. Only example.org, example.net, example.com '
                        'and fictional 555-01xx numbers pass')
    p.add_argument('source', type=Path)
    p.add_argument('destination', type=Path)
    args = p.parse_args()
    if args.source.stat().st_size > INPUT_LIMIT:
        p.error('Input exceeds 4 MiB')
    with args.source.open(encoding='utf-8-sig', newline='') as f:
        s = f.read(INPUT_LIMIT + 1).lstrip('\ufeff')
    if '\0' in s:
        p.error('Unexpected NUL')
    kind = args.source.suffix.lower()
    parse = {'.json': parse_json, '.vcf': parse_vcf, '.csv': parse_csv}.get(kind)
    if not parse:
        p.error('Input must be .json, .csv or .vcf')
    cards = list(islice(parse(s), MAX_CONTACTS + 1))
    if not cards:
        p.error('No contacts found')
    if len(cards) > MAX_CONTACTS:
        p.error(f'Maximum {MAX_CONTACTS} contacts')
    fmt = args.destination.suffix.lower()
    if fmt not in ('.vcf','.csv','.json'):
        p.error('Output must be .vcf, .csv or .json')
    data = {'.vcf':vcf,'.csv':google_csv,'.json':lambda xs:json.dumps(xs,ensure_ascii=False,indent=2)}[fmt](cards)
    with args.destination.open('x', encoding='utf-8', newline='') as f:
        f.write(data)
    print(f'{len(cards)} contact(s) written')
    for w in sorted(WARN):
        print(w, file=sys.stderr)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, RecursionError, csv.Error) as exc:
        sys.exit(str(exc))
