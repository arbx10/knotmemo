// Public fields only. Never spread an input object into an exchange format.
// https://www.rfc-editor.org/rfc/rfc2426
// https://support.google.com/contacts/answer/15147365?hl=en
const encoder = new TextEncoder()
const groups = { phones: 'Phone', emails: 'Email', urls: 'Website' }
const fail = message => { throw new Error(message) }
function checked(text) {
  if (typeof text !== 'string' || text.length > 5000000 || encoder.encode(text).length > 5000000)
    fail('Choose a UTF-8 contact file under 5 MB.')
  if (/[\0\uFFFD]/.test(text)) fail('Invalid text. Save as UTF-8 and retry.')
  return text.replace(/^\uFEFF/, '').replace(/\r\n?/g, '\n')
}
function clean(value) {
  if (value == null) return ''
  if (typeof value !== 'string' || value.length > 4096) fail('Invalid or oversized contact field.')
  return value.replace(/[\x00-\x1f\x7f-\x9f\u2028\u2029]+/g, ' ').trim()
}
function publicCard(input) {
  const card = {name: clean(input.name), company: clean(input.company), title: clean(input.title)}
  for (const group of Object.keys(groups)) {
    const values = input[group] ?? []
    if (!Array.isArray(values) || values.length > 32) fail('Expected up to 32 entries per contact field.')
    card[group] = values.map(clean).filter(Boolean)
  }
  for (const url of card.urls) {
    if (!/^https?:\/\//i.test(url) || /\s/.test(url)) fail('Websites must use http:// or https://.')
    const parsed = new URL(url)
    if (parsed.username || parsed.password) fail('Remove website credentials before sharing.')
  }
  card.name ||= card.company || card.emails[0] || card.phones[0] || card.urls[0]
  if (!card.name) fail('Missing contact name or contact details.')
  return card
}
function fold(line) {
  let out = '', width = 0
  for (const ch of line) {
    const size = encoder.encode(ch).length
    if (width + size > 75) { out += '\r\n '; width = 1 }
    out += ch
    width += size
  }
  return out
}
const escapeText = value => value.replace(/[\\;,]/g, ch => '\\' + ch)
const unescapeText = value => value.replace(/\\([nN\\;,])/g, (_, ch) => /[nN]/.test(ch) ? ' ' : ch)
export function makeVCard(input) {
  const c = publicCard(input)
  const name = escapeText(c.name)
  const lines = ['BEGIN:VCARD', 'VERSION:3.0', 'FN:' + name, 'N:;' + name + ';;;']
  if (c.company) lines.push('ORG:' + escapeText(c.company))
  if (c.title) lines.push('TITLE:' + escapeText(c.title))
  for (const phone of c.phones) lines.push('TEL:' + escapeText(phone))
  for (const email of c.emails) lines.push('EMAIL;TYPE=INTERNET:' + escapeText(email))
  for (const url of c.urls) lines.push('URL:' + url)
  return [...lines, 'END:VCARD'].map(fold).join('\r\n') + '\r\n'
}
function components(value) {
  const parts = ['']
  for (let i = 0; i < value.length; i++) {
    if (value[i] === ';') parts.push('')
    else {
      parts[parts.length - 1] += value[i]
      if (value[i] === '\\' && i + 1 < value.length) parts[parts.length - 1] += value[++i]
    }
  }
  return parts.map(unescapeText)
}
function append(cards, card) {
  if (cards.length >= 3000) fail('Split files into batches of 3,000 contacts or fewer.')
  cards.push(publicCard(card))
}
export function readVCards(text) {
  const cards = []
  let card, fallback
  const lines = checked(text).replace(/\n[ \t]/g, '')
  if (lines.split('\n', 150001).length > 150000) fail('Too many lines in this file.')
  for (const line of lines.split('\n')) {
    if (!line.trim()) continue
    if (/^BEGIN:VCARD\s*$/i.test(line)) {
      if (card) fail('Nested vCard detected.')
      card = {phones: [], emails: [], urls: []}
      fallback = ''
      continue
    }
    if (!card) fail('Expected BEGIN:VCARD.')
    if (/^END:VCARD\s*$/i.test(line)) {
      card.name ||= fallback
      append(cards, card)
      card = null
      continue
    }
    let quoted = false, colon = 0
    for (; colon < line.length; colon++) {
      if (line[colon] === '"') quoted = !quoted
      if (!quoted && line[colon] === ':') break
    }
    if (!colon || colon === line.length) fail('Malformed vCard field.')
    const head = line.slice(0, colon)
    const key = head.split(';', 1)[0].split('.').pop().toUpperCase()
    if (!['N', 'FN', 'ORG', 'TITLE', 'TEL', 'EMAIL', 'URL'].includes(key)) continue
    if (/;(?:QUOTED-PRINTABLE|BASE64)(?:;|$)|;ENCODING=(?!"?[78]BIT"?(?:;|$))|;CHARSET=(?!"?(?:UTF-8|US-ASCII)"?(?:;|$))/i.test(head))
      fail('Re-export encoded contacts as UTF-8 vCard or Google CSV.')
    const raw = line.slice(colon + 1)
    if (raw.length > 8192) fail('Oversized vCard field.')
    const value = unescapeText(raw)
    switch (key) {
      case 'N': {
        const [last, first, middle, prefix, suffix] = components(raw)
        fallback = [prefix, first, middle, last, suffix].filter(Boolean).join(' ')
        break
      }
      case 'FN': card.name = value; break
      case 'ORG': card.company = components(raw)[0]; break
      case 'TITLE': card.title = value; break
      case 'TEL': card.phones.push(value.replace(/^tel:/i, '')); break
      case 'EMAIL': card.emails.push(value.replace(/^mailto:/i, '')); break
      case 'URL': card.urls.push(value); break
    }
  }
  if (card || !cards.length) fail('No complete vCard found.')
  return cards
}

// Preserve international dial strings, with an optional extension, so Contacts can import them.
// Prefix every other potentially active spreadsheet cell. core/src/csv.rs uses the same rules.
// "+1-x5" would subtract cell X5. No sign or open bracket may touch the extension mark.
const risky = /^[\s\u200b\ufeff]*[=+@\-＝＋＠－]/u
const dialString = /^\+[ ().-]*\d(?:[\d ().-]*|(?:[\d ().-]*[\d).])? *(?:;ext=|ext\.?|x|#)\s*\d{1,11})$/i
function csvCell(value, phone) {
  // Some regions split CSV on semicolons, even inside quotes. An apostrophe cannot guard such a part.
  if (value.split(';').slice(1).some(part => risky.test(part.replace(/^[\s"\u200b\ufeff]+/u, ''))))
    fail('A field could act as a spreadsheet formula after a semicolon. Edit it, or export VCF.')
  if (!(phone && dialString.test(value)) && risky.test(value)) value = "'" + value
  return '"' + value.replace(/"/g, '""') + '"'
}
export function makeCSV(inputs) {
  if (!Array.isArray(inputs) || inputs.length > 3000) fail('Export up to 3,000 contacts per file.')
  const cards = inputs.map(publicCard)
  const columns = [['First Name', 'name'], ['Organization Name', 'company'], ['Organization Title', 'title']]
  for (const [key, label] of Object.entries(groups)) {
    const count = Math.max(1, ...cards.map(c => c[key].length))
    for (let i = 0; i < count; i++) columns.push([label + ' ' + (i + 1) + ' - Value', key, i])
  }
  const rows = [columns.map(([header]) => header).join(',')]
  for (const card of cards) rows.push(columns.map(([, key, i]) =>
    csvCell(i === undefined ? card[key] : card[key][i] ?? '', key === 'phones')).join(','))
  return rows.join('\r\n') + '\r\n'
}
function* csvRows(text) {
  let row = [], value = '', quoted = false, closed = false
  for (let i = 0; i <= text.length; i++) {
    const ch = text[i] ?? '\n'
    if (quoted) {
      if (ch !== '"') value += ch
      else if (text[i + 1] === '"') { value += '"'; i++ }
      else { quoted = false; closed = true }
    } else if (ch === ',' || ch === '\n') {
      if (row.length >= 512) fail('Too many CSV columns.')
      row.push(value)
      value = ''
      closed = false
      if (ch === '\n') {
        if (row.some(cell => cell.trim())) yield row
        row = []
      }
    } else if (closed || (ch === '"' && value)) fail('Malformed CSV quoting.')
    else if (ch === '"') quoted = true
    else value += ch
    if (value.length > 65536) fail('Oversized CSV field.')
  }
  if (quoted) fail('Unclosed CSV quote.')
}
export function readCSV(text) {
  const rows = csvRows(checked(text))
  const headers = rows.next().value?.map(h => h.trim().toLowerCase()) ?? []
  const cards = []
  for (const row of rows) {
    if (row.length > headers.length) fail('CSV row exceeds header width.')
    const single = new Map()
    const c = {phones: [], emails: [], urls: []}
    for (let i = 0; i < row.length; i++) {
      const key = headers[i]
      const match = /^(phone|e-?mail|website) \d+ - value$/.exec(key)
      if (!match && !['name', 'first name', 'given name', 'middle name', 'additional name',
        'last name', 'family name', 'name prefix', 'name suffix', 'organization name',
        'organization 1 - name', 'organization title', 'organization 1 - title'].includes(key)) continue
      let value = clean(row[i])
      if (!value) continue
      if (value.startsWith("'") && risky.test(value.slice(1))) value = value.slice(1)
      if (match) {
        const group = match[1] === 'phone' ? 'phones' : match[1] === 'website' ? 'urls' : 'emails'
        c[group].push(...value.split(' ::: '))
      } else single.set(key, value)
    }
    const get = key => single.get(key)
    c.name = get('name') || [get('name prefix'), get('first name') || get('given name'),
      get('middle name') || get('additional name'), get('last name') || get('family name'),
      get('name suffix')].filter(Boolean).join(' ')
    c.company = get('organization name') || get('organization 1 - name')
    c.title = get('organization title') || get('organization 1 - title')
    if (c.name || c.company || c.phones.length || c.emails.length || c.urls.length) append(cards, c)
  }
  if (!cards.length) fail('No contacts found. Choose a Google Contacts CSV with headers.')
  return cards
}
