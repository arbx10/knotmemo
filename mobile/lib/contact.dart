import 'dart:convert';

/// No persistence. Only public, explicitly selected field values reach exports.
class Contact {
  const Contact({
    required this.name,
    this.phones = const [],
    this.emails = const [],
    this.sites = const [],
    this.roles = const [],
    this.retired = '',
    this.notes = '',
  });
  final String name, retired, notes;
  final List<String> phones, emails, sites, roles;

  List<({String label, String key, String value})> get options => [
    for (final x in phones) (label: 'Phone', key: 'TEL', value: x),
    for (final x in emails) (label: 'Email', key: 'EMAIL', value: x),
    for (final x in roles) (label: 'Role', key: 'TITLE', value: x),
    for (final x in sites) (label: 'Website', key: 'URL', value: x),
  ];
}

const examples = [
  Contact(
    name: 'Mira Shore',
    roles: ['Editor, Paper Moon', 'Host, Studio Noon'],
    phones: ['+1 202 555 0103', '+1 202 555 0113'],
    emails: ['mira@example.org'],
    sites: ['https://mira.example.org'],
    notes: 'Met during a printmaking workshop.',
    retired: 'old-mira@example.org',
  ),
  Contact(
    name: 'Ishan Vale',
    roles: ['Architect, Grid House'],
    phones: ['+1 202 555 0148'],
    emails: ['ishan@example.org'],
  ),
  Contact(
    name: 'Aoi Reed',
    roles: ['Curator, Field Archive'],
    emails: ['aoi@example.org'],
    sites: ['https://aoi.example.org'],
  ),
];

List<String> lines(String text) => const LineSplitter()
    .convert(text)
    .map((e) => e.trim())
    .where((e) => e.isNotEmpty)
    .toSet()
    .toList();

String _escape(String s) => s
    .replaceAll('\\', '\\\\')
    .replaceAll(RegExp(r'\r\n?|\n'), '\\n')
    .replaceAll(',', '\\,')
    .replaceAll(';', '\\;');

String _fold(String s) {
  final out = StringBuffer();
  int used = 0;
  for (final rune in s.runes) {
    final ch = String.fromCharCode(rune);
    final size = utf8.encode(ch).length;
    if (used + size > 75) {
      out.write('\r\n ');
      used = 1;
    }
    out.write(ch);
    used += size;
  }
  return out.toString();
}

String vCard(Contact contact, Set<int> selected) {
  final name = _escape(contact.name.trim());
  if (name.isEmpty) throw const FormatException('Name required');
  final available = contact.options;
  final data = [
    'BEGIN:VCARD',
    'VERSION:3.0',
    'FN:$name',
    'N:;$name;;;',
    for (final (i, field) in available.indexed)
      if (selected.contains(i)) '${field.key}:${_escape(field.value)}',
    'END:VCARD',
  ];
  return '${data.map(_fold).join('\r\n')}\r\n';
}
