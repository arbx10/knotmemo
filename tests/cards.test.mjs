import test from 'node:test'
import assert from 'node:assert/strict'
import {makeVCard, readVCards, makeCSV, readCSV} from '../web/cards.js'
const card = {
  name: 'অপরাজিত বসু, 李𠮷 '.repeat(9).trim(), title: 'Head, "Product"', company: 'ACME; West\\East',
  phones: ['+91 98765 43210', '02212345678'], emails: ['a@example.org', 'b@example.org'],
  urls: ['https://example.org/a;b?x=1,2', 'https://example.org/']
}
const input = {...card, notes: 'private memo', metadata: 'secret'}
test('UTF-8 vCard preserves public fields and folds by octets', () => {
  const vcf = makeVCard(input)
  assert.match(vcf, /^BEGIN:VCARD\r\nVERSION:3\.0\r\n/)
  assert.doesNotMatch(vcf, /private memo|secret|NOTE:/)
  assert.ok(vcf.split('\r\n').every(line => Buffer.byteLength(line) <= 75))
  assert.deepEqual(readVCards(vcf + vcf), [card, card])
})
test('Accept grouped fields, quoted parameters, structured names and tel URIs', () => {
  const [c] = readVCards('\uFEFFBEGIN:VCARD\nVERSION:4.0\nN:Basu;Raj;;;\nitem1.TEL;TYPE="work:mobile":tel:+91999\nNOTE:private\nEND:VCARD')
  assert.equal(c.name, 'Raj Basu')
  assert.deepEqual(c.phones, ['+91999'])
  assert.ok(!('notes' in c))
})
test('CSV supports repeatable current Google fields', () => {
  const csv = makeCSV([input, input])
  assert.match(csv, /Email 2 - Value/)
  assert.doesNotMatch(csv, /private memo|Notes|secret/)
  assert.deepEqual(readCSV(csv), [card, card])
})
test('Legacy headers, quoted multiline notes and grouped phone values', () => {
  const [c] = readCSV('\uFEFFGiven Name,Family Name,Notes,E-mail 1 - Value,Phone 1 - Value\r\nRaj,Basu,"secret\r\nnote",raj@example.org,123 ::: 456')
  assert.equal(c.name, 'Raj Basu')
  assert.deepEqual(c.phones, ['123','456'])
  assert.deepEqual(c.emails, ['raj@example.org'])
  assert.ok(!('notes' in c))
})
test('Reject unsafe URLs, oversized and malformed inputs', () => {
  assert.throws(() => makeVCard({name:'Raj', urls:['javascript:alert(0)']}))
  assert.throws(() => readCSV('First Name\n"unclosed'))
  assert.throws(() => readCSV('Notes\nsecret'))
  assert.throws(() => readVCards('BEGIN:VCARD\nFN:Raj'))
  assert.throws(() => readVCards('BEGIN:VCARD\nFN;ENCODING=QUOTED-PRINTABLE:abc\nEND:VCARD'))
  assert.throws(() => readVCards('x'.repeat(5000001)))
})
test('Neutralize formula prefixes and prevent injected vCard lines', () => {
  const c = {name:' =1+1', company:'@foo', title:'-foo', phones:['+91 999', '+SUM(1)']}
  const csv = makeCSV([c])
  for (const value of ['=1+1', '@foo', '-foo', '+SUM(1)']) assert.ok(csv.includes("'" + value))
  assert.match(csv, /"\+91 999"/)
  assert.equal(readCSV(csv)[0].name, '=1+1')
  assert.doesNotMatch(makeVCard({name:'Raj\nNOTE:Injected'}), /\nNOTE:/)
})
