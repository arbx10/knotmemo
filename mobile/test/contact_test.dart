import 'dart:convert';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:nodo/contact.dart';
import 'package:nodo/main.dart';

void main() {
  test('name only by default and private fields never leave the card', () {
    final c = examples.first;
    final minimal = vCard(c, {});
    expect(
      minimal,
      'BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Mira Shore\r\nN:;Mira Shore;;;\r\nEND:VCARD\r\n',
    );
    final selected = vCard(c, {1, 2});
    expect(selected, contains('TEL:${c.phones.last}\r\n'));
    expect(selected, contains('EMAIL:${c.emails.first}\r\n'));
    expect(selected, isNot(contains(c.phones.first)));
    final full = vCard(c, {for (int i = 0; i < c.options.length; i++) i});
    expect(full, isNot(contains(c.retired)));
    expect(full, isNot(contains(c.notes)));
    expect(full, contains(r'TITLE:Editor\, Paper Moon'));
  });

  test('UTF-8 folds never split codepoints or insert fake fields', () {
    final name = List.filled(60, '東').join();
    final data = vCard(Contact(name: name, roles: ['Desk\r\nNOTE:secret']), {
      0,
    });
    for (final row in data.split('\r\n')) {
      expect(utf8.encode(row).length, lessThanOrEqualTo(75));
    }
    expect(data.replaceAll('\r\n ', ''), contains('FN:$name'));
    expect(data, isNot(contains('\r\nNOTE:')));
    expect(() => vCard(const Contact(name: '  '), {}), throwsFormatException);
  });

  test('web links stay exact and unsafe links never export', () {
    const good = 'https://mira.example.org/a,b;c?x=1';
    expect(
      vCard(const Contact(name: 'Mira', sites: [good]), {0}),
      contains('URL:$good\r\n'),
    );
    for (final bad in [
      'javascript:alert(1)',
      'data:text/html,x',
      'https://user:pass@example.org',
      'https://example.org/a b',
      'https://example.org/\r\nNOTE:x',
      'example.org',
    ]) {
      expect(webLink(bad), isFalse, reason: bad);
      expect(
        () => vCard(Contact(name: 'Mira', sites: [bad]), {0}),
        throwsFormatException,
      );
    }
  });

  test('separate lines preserve order and remove duplicates', () {
    expect(lines(' a\r\nb\n a \n'), ['a', 'b']);
  });

  testWidgets('create and find a session card', (tester) async {
    await tester.pumpWidget(const Nodo());
    await tester.tap(find.text('New card'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextFormField).first, 'Fictional Finch');
    await tester.tap(find.text('Save'));
    await tester.pumpAndSettle();
    expect(find.text('Fictional Finch'), findsOneWidget);
    await tester.enterText(find.byType(TextField), 'not here');
    await tester.pumpAndSettle();
    expect(find.text('No matches. Try a shorter search.'), findsOneWidget);
  });

  testWidgets('home ends with the places notice and the maker', (tester) async {
    await tester.pumpWidget(const Nodo());
    await tester.scrollUntilVisible(
      find.text(makerLine),
      300,
      scrollable: find.byType(Scrollable).first,
    );
    expect(find.text(placesNotice), findsOneWidget);
    expect(find.text(makerLine), findsOneWidget);
    expect(
      tester.getTopLeft(find.text(placesNotice)).dy,
      greaterThan(tester.getBottomLeft(find.text('Aoi Reed')).dy),
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets('the places notice wraps in full on a narrow phone', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(320, 640);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(const Nodo());
    final notice = find.text(placesNotice);
    await tester.scrollUntilVisible(
      find.text(makerLine),
      300,
      scrollable: find.byType(Scrollable).first,
    );
    final box = tester.getRect(notice);
    expect(box.left, greaterThanOrEqualTo(0));
    expect(box.right, lessThanOrEqualTo(320));
    expect(box.height, greaterThan(14 * 5));
    expect(tester.widget<Text>(notice).maxLines, isNull);
    expect(
      tester.getTopLeft(find.text(makerLine)).dy,
      greaterThanOrEqualTo(box.bottom),
    );
    expect(tester.takeException(), isNull);
  });

  testWidgets('share review begins with no optional fields selected', (
    tester,
  ) async {
    await tester.pumpWidget(const MaterialApp(home: Review(examplesForReview)));
    final fields = tester.widgetList<CheckboxListTile>(
      find.byType(CheckboxListTile),
    );
    expect(fields.single.value, isFalse);
    await tester.tap(find.text('test@example.org'));
    await tester.pumpAndSettle();
    expect(
      tester.widget<CheckboxListTile>(find.byType(CheckboxListTile)).value,
      isTrue,
    );
    expect(find.text('private memo'), findsNothing);
    await tester.tap(find.text('Preview exchange'));
    await tester.pumpAndSettle();
    expect(find.byType(QrImageView), findsOneWidget);
    final qr = tester.widget<Exchange>(find.byType(Exchange));
    expect(qr.data, vCard(examplesForReview, {0}));
    expect(qr.data, isNot(contains('private memo')));
    expect(find.text('Share VCF file'), findsOneWidget);
  });
}

const examplesForReview = Contact(
  name: 'Test',
  emails: ['test@example.org'],
  notes: 'private memo',
);
