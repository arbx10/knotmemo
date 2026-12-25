"""Fictional, dependency-free round-trip tests."""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name('contacts.py')


class ContactTest(unittest.TestCase):
    def convert(self, src, dst, ok=True):
        r = subprocess.run([sys.executable, str(SCRIPT), '--fictional-only', str(src), str(dst)],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode == 0, ok, r.stderr)
        return r.stderr

    def test_roundtrip(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            records = [
                {'name':'মীরা','org':'Example, Studio; '+ '東京'*50,
                 'phones': ['+1 202 555 0101', {'value':'0102','status':'old'},
                            {'value':'0103','share':False}, {'label':'Work','value':'0104'}],
                 'emails':['mira@example.org','other@example.org'], 'notes':'PRIVATE',
                 'urls':['https://example.org/1','https://example.org/2']},
                {'first':'Example','last':'Person','title':'Designer'}]
            (p/'in.json').write_text(json.dumps(records))
            self.convert(p/'in.json',p/'one.vcf')
            vcf = (p/'one.vcf').read_bytes()
            self.assertIn(b'\r\n ',vcf)
            self.assertLessEqual(max(map(len,vcf.split(b'\r\n'))),75)
            for forbidden in (b'PRIVATE',b'0102',b'0103'):
                self.assertNotIn(forbidden,vcf)
            self.convert(p/'one.vcf',p/'two.csv')
            self.convert(p/'two.csv',p/'three.json')
            out = json.loads((p/'three.json').read_text())
            self.assertEqual(len(out),2)
            self.assertEqual(out[0]['org'],records[0]['org'])
            for k in ['phones','emails','urls']:
                self.assertEqual(len(out[0][k]),2)
            self.assertEqual(out[0]['phones'][0]['value'],'+1 202 555 0101')
            self.assertEqual(out[1]['title'],'Designer')
            self.convert(p/'three.json',p/'one.vcf',False)

    def test_apple_group_and_notes(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            (p/'in.vcf').write_text('BEGIN:VCARD\nVERSION:4.0\nFN:Alice\nitem1.TEL;TYPE=cell:tel:+12025550101\nNOTE:PRIVATE\nEND:VCARD\n')
            self.convert(p/'in.vcf',p/'out.csv')
            result = (p/'out.csv').read_text()
            self.assertIn('+12025550101',result)
            self.assertNotIn('PRIVATE',result)
            (p/'in.csv').write_text('First Name,Notes\nAlice,PRIVATE\n')
            self.convert(p/'in.csv',p/'out.vcf')
            self.assertNotIn('PRIVATE',(p/'out.vcf').read_text())

    def test_preview_guard(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            (p/'in.json').write_text('{"name":"Fictional Example"}')
            r = subprocess.run([sys.executable, str(SCRIPT), str(p/'in.json'),
                                str(p/'out.vcf')], capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn('--fictional-only', r.stderr)
            self.assertFalse((p/'out.vcf').exists())

    def test_formula_guard_and_phones(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for name in ['=1', '+1', '-1', '@x', '\ufeff=1', '\u200b=1', '\uff1d1', '\uff0b1', '\uff20x',
                         'A;=1+2;B', 'A; "=1+2&"', 'A;\uff1d1']:
                (p/'in.json').write_text(json.dumps({'name': name}))
                self.convert(p/'in.json', p/'out.csv', False)
            (p/'in.json').write_text(json.dumps({'name':'A','phones':['+1 202 555 0101','+(1) 202-555-0102']}))
            self.convert(p/'in.json', p/'out.csv')
            self.assertIn('+1 202 555 0101', (p/'out.csv').read_text())
            (p/'in.json').write_text(json.dumps({'name':'A','phones':['+1 cmd']}))
            self.convert(p/'in.json', p/'bad.csv', False)

    def test_separators_cannot_forge_properties(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for i, sep in enumerate(['\x0b', '\x0c', '\x1c', '\x85', '\u2028', '\u2029']):
                (p/'in.vcf').write_text(f'BEGIN:VCARD\nVERSION:3.0\nFN:A{sep}TEL:+12025550101\nEND:VCARD\n',
                                        encoding='utf-8')
                self.convert(p/'in.vcf', p/f'{i}.json', False)
                (p/'in.json').write_text(json.dumps({'name': f'A{sep}TEL:0101'}))
                self.convert(p/'in.json', p/f'{i}.vcf', False)

    def test_encoded_vcard_fields_are_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for i, param in enumerate(['ENCODING=QUOTED-PRINTABLE', 'QUOTED-PRINTABLE', 'quoted-printable', 'BASE64',
                                       'CHARSET=ISO-8859-1', 'X="a:b";BASE64']):
                (p/'in.vcf').write_text(f'BEGIN:VCARD\nVERSION:3.0\nFN;{param}:=41=42\nEND:VCARD\n')
                self.convert(p/'in.vcf', p/f'{i}.json', False)

    def test_escaped_components_and_hostile_input(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            (p/'in.vcf').write_text('BEGIN:VCARD\nVERSION:3.0\nFN:A\nORG:x\\\\\\;y\\\\;Dept\nEND:VCARD\n')
            self.convert(p/'in.vcf', p/'out.json')
            self.assertEqual(json.loads((p/'out.json').read_text())[0]['org'], 'x\\;y\\')
            for name, data in [('slow.vcf', b'BEGIN:VCARD\nVERSION:3.0\nN:\\\\;' + b'a'*200000 + b'\\\nEND:VCARD\n'),
                               ('deep.json', b'['*200000), ('nul.csv', b'First Name\na\0b\n'),
                               ('bad.csv', b'First Name\n\xff\n'), ('quote.csv', b'First Name\n"a'),
                               ('big.csv', b'First Name\n' + b'a,'*2200000)]:
                (p/name).write_bytes(data)
                r = subprocess.run([sys.executable, str(SCRIPT), '--fictional-only', str(p/name),
                                    str(p/'x.vcf')], capture_output=True, text=True, timeout=30)
                self.assertNotEqual(r.returncode, 0)
                self.assertNotIn('Traceback', r.stderr)

    def test_csv_email_header_spellings(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for i, word in enumerate(['Email', 'E-mail']):
                (p/'in.csv').write_text(f'First Name,{word} 1 - Label,{word} 1 - Value\nA,Work,a@example.org\n')
                self.convert(p/'in.csv', p/f'{i}.csv')
                self.convert(p/f'{i}.csv', p/f'{i}.json')
                self.assertEqual(json.loads((p/f'{i}.json').read_text())[0]['emails'],
                                 [{'value':'a@example.org','label':'Work'}])

    def test_private_json_is_left_out(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            marks = [{'share':False}, {'share':None}, {'share':'true'}, {'status':'previous'}, {'status':None},
                     {'Share':False}, {'private':True}, {' STATUS ':'old'}]
            records = [{'name':'Hidden', **m} for m in marks]
            records.append({'name':'Shown', 'phones': [{'value':'0102', **m} for m in marks] + ['0101'],
                            'share':True, 'status':'current'})
            (p/'in.json').write_text(json.dumps(records))
            err = self.convert(p/'in.json', p/'out.json')
            self.assertIn('private contacts', err)
            self.assertIn('private contact methods', err)
            out = json.loads((p/'out.json').read_text())
            self.assertEqual([c['name'] for c in out], ['Shown'])
            self.assertEqual(out[0]['phones'], [{'value':'0101','label':''}])
            for data in ['{"name":"Hidden","share":false}', '{"name":"Hidden","share":false,"share":true}']:
                (p/'in.json').write_text(data)
                self.convert(p/'in.json', p/'none.vcf', False)
                self.assertFalse((p/'none.vcf').exists())

    def test_private_vcard_and_csv_are_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for line in ['CLASS:PRIVATE', 'item1.class:confidential', 'X-SHARE:false', 'X-PRIVATE:true', 'X-STATUS:old',
                         'CLASS:publ\u0131c', 'CLASS:Default']:
                (p/'in.vcf').write_text(f'BEGIN:VCARD\nVERSION:3.0\nFN:Hidden\n{line}\nEND:VCARD\n',
                                        encoding='utf-8')
                self.assertIn('non-public', self.convert(p/'in.vcf', p/'out.json', False))
            for head in ['Share', ' STATUS ', 'Private', 'Privacy', 'Phone 1 - Share']:
                (p/'in.csv').write_text(f'Name,{head}\nHidden,false\n')
                self.assertIn('sharing controls', self.convert(p/'in.csv', p/'out.json', False))
            for head in ['Name, "Share"', 'Name,Share"', 'Name,"""Share"""']:
                (p/'in.csv').write_text(f'{head}\nHidden,false\n')
                self.assertIn('CSV quote', self.convert(p/'in.csv', p/'out.json', False))
            for boms in (1, 2, 3):
                (p/'in.csv').write_text('\ufeff' * boms + 'Share,Name\nfalse,Hidden\n', encoding='utf-8')
                self.assertIn('sharing controls', self.convert(p/'in.csv', p/'out.json', False))
            self.assertFalse((p/'out.json').exists())
            (p/'in.vcf').write_text('BEGIN:VCARD\nVERSION:3.0\nFN:A\nCLASS:Public\nEND:VCARD\n')
            self.convert(p/'in.vcf', p/'out.json')

    def test_only_fictional_methods_pass(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            good = {'phones': ['0101', '555-0101', '(202) 555.0101', '+1 202 555 0199'], 'emails': ['a@EXAMPLE.net'],
                    'urls': ['HTTPS://example.com/a?b', 'http://example.org']}
            (p/'in.json').write_text(json.dumps({'name':'A', **good}))
            self.convert(p/'in.json', p/'out.json')
            bad = {'phones': ['+91 90000 00000', '0201', '+1 202 555 0201', '\u0660\u0661\u0660\u0661', '0101x'],
                   'emails': ['a@invalid.test', 'a@example.org.invalid.test', '@example.org', 'a b@example.org'],
                   'urls': ['https://invalid.test/', 'https://example.org.invalid.test/', 'https://example.org@invalid.test/',
                            'https://a@example.org/', 'https://example.org/\\x', 'javascript:void(0)']}
            for i, (field, value) in enumerate((k, v) for k in bad for v in bad[k]):
                (p/'in.json').write_text(json.dumps({'name':'A', field: [value]}))
                self.assertIn('Use only example.org', self.convert(p/'in.json', p/f'{i}.vcf', False), value)

    def test_size_limits(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            card = 'BEGIN:VCARD\nVERSION:3.0\nFN:A\nEND:VCARD\n'
            columns = lambda n: 'Name' + ''.join(f',x{i}' for i in range(n - 1)) + '\nA' + ',' * (n - 1) + '\n'
            for name, make, cap in [('a.json', lambda n: json.dumps([{'name':'A'}] * n), 10000),
                                    ('a.vcf', lambda n: card * n, 10000), ('a.csv', lambda n: 'Name\n' + 'A\n' * n, 10000),
                                    ('b.json', lambda n: json.dumps({'name':'A','phones':['0101'] * n}), 64),
                                    ('b.csv', columns, 512)]:
                (p/name).write_text(make(cap))
                self.convert(p/name, p/(name + '.vcf'))
                (p/name).write_text(make(cap + 1))
                self.convert(p/name, p/'over.vcf', False)

    def test_invalid(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)
            for data in ['{"name":"=1+2"}','{"name":"Example\\nN:other"}','[]']:
                (p/'in.json').write_text(data)
                self.convert(p/'in.json',p/'out.csv',False)
                self.assertFalse((p/'out.csv').exists())


if __name__ == '__main__':
    unittest.main()
