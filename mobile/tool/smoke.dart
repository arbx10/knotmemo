// Pure Dart checks. Run using "dart tool/smoke.dart" without Flutter.
import 'dart:convert';

import '../lib/contact.dart';

void check(bool ok, String message) {
  if (!ok) throw StateError(message);
}

void main() {
  final c = examples.first;
  check(
    vCard(c, {}) == 'BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Mira Shore\r\nN:;Mira Shore;;;\r\nEND:VCARD\r\n',
    'default selection',
  );
  final selected = vCard(c, {1, 2});
  check(
    selected.contains(c.phones.last) &&
        selected.contains(c.emails.first) &&
        !selected.contains(c.phones.first),
    'field selection',
  );
  final full = vCard(c, {for (int i = 0; i < c.options.length; i++) i});
  check(!full.contains(c.retired) && !full.contains(c.notes), 'private data');
  check(full.contains(r'TITLE:Editor\, Paper Moon'), 'escaping');
  final name = List.filled(60, '東').join();
  final data = vCard(Contact(name: name, roles: ['Desk\r\nNOTE:secret']), {0});
  check(
    data.split('\r\n').every((row) => utf8.encode(row).length <= 75),
    'UTF-8 length',
  );
  check(data.replaceAll('\r\n ', '').contains('FN:$name'), 'UTF-8 round trip');
  check(!data.contains('\r\nNOTE:'), 'newline injection');
  check(lines(' a\r\nb\n a \n').join(',') == 'a,b', 'line splitting');
  const link = 'https://mira.example.org/a,b;c';
  check(
    vCard(const Contact(name: 'Mira', sites: [link]), {0}).contains('URL:$link\r\n') &&
        !webLink('javascript:alert(1)') &&
        !webLink('https://user:pass@example.org'),
    'web links',
  );
  try {
    vCard(const Contact(name: ' '), {});
    throw StateError('empty name accepted');
  } on FormatException {
    print('PASS: 10 standalone Dart contact and export checks');
  }
}
