// Run from core/ after cargo build --release --locked --offline.
import { makeCSV, makeVCard } from '../../web/cards.js'
import { execFileSync } from 'node:child_process'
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
  ['vcf', 'csv', makeVCard(contact), makeCSV([contact])]
]) {
  const actual = execFileSync('target/release/knotmemo-core', [from, to], { input, encoding: 'utf8' })
  assert.equal(actual, expected)
}
console.log('Web/Rust parity passed for sample CSV and VCF 3')
