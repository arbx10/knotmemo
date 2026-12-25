// Run from core/ after cargo build --release --locked --offline.
import { makeCSV, makeVCard, readVCards } from '../../web/cards.js'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import assert from 'node:assert/strict'

const contact = {
  name: 'বাংলা さくら தமிழ் हिन्दी',
  company: 'X, Y',
  title: 'Founder',
  phones: ['+91 00000 00000', '0123456'],
  emails: ['a@example.org'],
  urls: ['https://example.org/']
}
for (const [from, to, input, expected] of [
  ['csv', 'vcf3', makeCSV([contact]), makeVCard(contact)],
  ['vcf', 'csv', makeVCard(contact), makeCSV([contact])],
  // Line breaks and tabs become one space. The web vCard writer drops them, so add them by hand.
  ['vcf', 'csv', makeVCard(contact).replace('TITLE:Founder', 'TITLE:CEO\\n\t- Founder'),
    makeCSV([{ ...contact, title: 'CEO\n\t- Founder' }])]
]) {
  const actual = execFileSync('target/release/nodo-core', [from, to], { input, encoding: 'utf8' })
  assert.equal(actual, expected)
}
// Phones, extensions and guard marks must survive a trip through both clients.
const phones = ['+1 202 555 0100 ext. 5', '+(1) 202-555-0101']
const input = makeCSV([{ ...contact, name: '=1+1', phones }])
const run = (from, to) => execFileSync('target/release/nodo-core', [from, to], { input, encoding: 'utf8' })
assert.equal(run('csv', 'vcf3'), makeVCard({ ...contact, name: '=1+1', phones }))
// Web client, core and both skill converters must refuse the same encoded fields.
const dir = mkdtempSync(join(tmpdir(), 'nodo-parity-'))
try {
  const skill = join(dir, 'nodo')
  execFileSync('rustc', ['--edition=2021', '../skill/scripts/contacts.rs', '-o', skill], { stdio: 'pipe' })
  const convert = (command, args) => text => {
    const source = join(dir, 'in.vcf'), target = join(dir, 'out.json')
    writeFileSync(source, text)
    rmSync(target, { force: true })
    execFileSync(command, [...args, '--fictional-only', source, target], { stdio: 'pipe' })
  }
  const readers = {
    web: text => readVCards(text),
    core: text => execFileSync('target/release/nodo-core', ['vcf', 'vcf3'], { input: text, stdio: 'pipe' }),
    python: convert('python3', ['-B', '../skill/scripts/contacts.py']),
    rust: convert(skill, [])
  }
  for (const [name, read] of Object.entries(readers)) {
    const card = param => `BEGIN:VCARD\nVERSION:3.0\nFN${param}:=41=42\nEND:VCARD\n`
    read(card(''))
    for (const param of [';X-NOTE=quoted-printable', ';X="a:b"', ';CHARSET=UTF-8', ';CHARSET="UTF-8"', ';CHARSET=US-ASCII'])
      read(card(param))
    for (const param of [';QUOTED-PRINTABLE', ';quoted-printable', ';X=1;QUOTED-PRINTABLE', ';BASE64', ';ENCODING=QUOTED-PRINTABLE', ';ENCODING=b',
      ';ENCODING="b"', ';X="a:b";QUOTED-PRINTABLE', ';X="a', ';QUOTED-\n PRINTABLE', ';QUOTED-\r PRINTABLE',
      ';CHARSET=ISO-8859-1', ';CHARSET=UTF-7', ';CHARSET=UTF-8X'])
      assert.throws(() => read(card(param)), undefined, name + param)
  }
} finally {
  rmSync(dir, { recursive: true })
}
console.log('Web/Rust parity passed for sample CSV and VCF 3')
