#!/usr/bin/env python3
"""Convert fictional test contacts only. Never supply real contact information."""
import argparse
import csv
import io
import json
import re
import sys
from pathlib import Path
from urllib.parse import urlsplit

FIELDS = {'phones': ('TEL', 'Phone'), 'emails': ('EMAIL', 'Email'), 'urls': ('URL', 'Website')}
NAMES = ['last', 'first', 'middle', 'prefix', 'suffix']
COLUMNS = {'prefix': 'Name Prefix', 'first': 'First Name', 'middle': 'Middle Name',
           'last': 'Last Name', 'suffix': 'Name Suffix', 'org': 'Organization Name',
           'title': 'Organization Title'}
WARN = set()


def text(s):
    if s is None:
        return ''
    if not isinstance(s, str) or any(ord(c) < 32 for c in s):
        raise ValueError('Expected a single line of text per field')
    return s.strip()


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
            if item.get('status', 'current') != 'current' or item.get('share', True) is not True:
                WARN.add('Excluded historical, uncertain or private contact methods')
                continue
            value, label = text(item.get('value')), text(item.get('label'))
            if not value:
                continue
            if field == 'urls':
                u = urlsplit(value)
                if u.scheme not in ('http','https') or not u.hostname or u.username is not None:
                    WARN.add('Omitted unsupported URL')
                    continue
            c[field].append({'value': value, 'label': label})
    return c


def unescape(s):
    return re.sub(r'\\([nN,;\\])', lambda m: '\n' if m[1] in 'nN' else m[1], s)


def split_parts(s):
    return [unescape(x) for x in re.split(r'(?<!\\);', s)] if '\\\\;' not in s else [
        unescape(x) for x in re.findall(r'((?:\\.|[^;\\])*)(?:;|$)', s)]


def parse_vcf(s):
    card = None
    for line in re.sub(r'\r?\n[ \t]', '', s).splitlines():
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
        head, sep, val = line.partition(':')
        if not sep:
            raise ValueError('Invalid vCard line')
        key, *params = head.split(';')
        key = key.rsplit('.', 1)[-1].upper()
        if key not in ('N','FN','TITLE','ORG','TEL','EMAIL','URL','VERSION'):
            WARN.add('Omitted notes, media or unsupported vCard properties')
            continue
        if any(p.upper().startswith('ENCODING=') for p in params):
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
    if len(set(reader.fieldnames or [])) != len(reader.fieldnames or []):
        raise ValueError('Duplicate CSV headers')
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
            if value.startswith(('=', '+', '-', '@')) and not (key.startswith('Phone ') and
                    key.endswith(' - Value') and re.fullmatch(r'\+[\d ().-]+', value)):
                raise ValueError('Potential spreadsheet formula. Review input or export VCF instead')
        writer.writerow(row)
    return out.getvalue()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--fictional-only', action='store_true', required=True,
                   help='Confirm that every supplied record is synthetic test data')
    p.add_argument('source', type=Path)
    p.add_argument('destination', type=Path)
    args = p.parse_args()
    s = args.source.read_text(encoding='utf-8-sig')
    kind = args.source.suffix.lower()
    if kind == '.json':
        obj = json.loads(s)
        cards = [clean(x) for x in (obj if isinstance(obj,list) else [obj])]
    elif kind in ('.vcf','.csv'):
        cards = list((parse_vcf if kind=='.vcf' else parse_csv)(s))
    else:
        p.error('Input must be .json, .csv or .vcf')
    if not cards:
        p.error('No contacts found')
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
    except (ValueError, OSError, csv.Error) as exc:
        sys.exit(str(exc))
