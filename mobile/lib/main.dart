import 'dart:convert';
import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';
import 'package:qr_flutter/qr_flutter.dart';
import 'package:share_plus/share_plus.dart';

import 'contact.dart';

const ink = Color(0xff333333);
const caption = Color(0xff666666);
const primary = Color(0xff1a70ca);
const accent = Color(0xff0097df);
const paper = Colors.white;
const canvas = Color(0xffdce2e6);
const rule = Color(0x26000000);
const fallbackFonts = ['Ubuntu', 'Helvetica Neue', 'Roboto', 'Arial', 'sans-serif'];
const buttonShape = RoundedRectangleBorder(
  borderRadius: BorderRadius.all(Radius.circular(4)),
);
const title = TextStyle(
  fontFamily: 'Ubuntu derivative NODO',
  fontFamilyFallback: fallbackFonts,
  fontSize: 28,
  color: ink,
  fontWeight: FontWeight.bold,
  letterSpacing: 0,
);

const placesNotice =
    'Made for India, the USA, the UK, the EU and Singapore only. We do not offer it for use in any other place. This notice does not change the MIT licence.';
const makerLine = 'Made by Raj Basu. Free and open source, MIT licence.';

void main() => runApp(const Nodo());

class Nodo extends StatelessWidget {
  const Nodo({super.key});
  @override
  Widget build(BuildContext context) => MaterialApp(
    title: 'NODO',
    debugShowCheckedModeBanner: false,
    theme: ThemeData(
      fontFamily: 'Ubuntu derivative NODO',
      fontFamilyFallback: fallbackFonts,
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          shape: buttonShape,
          minimumSize: const Size(44, 44),
          textStyle: const TextStyle(
            fontFamily: 'Helvetica Neue',
            fontFamilyFallback: ['Helvetica', 'Arial', 'Roboto', 'sans-serif'],
            fontSize: 16,
          ),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          shape: buttonShape,
          minimumSize: const Size(44, 44),
          textStyle: const TextStyle(
            fontFamily: 'Helvetica Neue',
            fontFamilyFallback: ['Helvetica', 'Arial', 'Roboto', 'sans-serif'],
            fontSize: 16,
          ),
        ),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
          shape: buttonShape,
          minimumSize: const Size(44, 44),
          textStyle: const TextStyle(
            fontFamily: 'Helvetica Neue',
            fontFamilyFallback: ['Helvetica', 'Arial', 'Roboto', 'sans-serif'],
            fontSize: 16,
          ),
        ),
      ),
      colorScheme: ColorScheme.fromSeed(seedColor: primary).copyWith(
        primary: primary,
        onPrimary: Colors.white,
        surface: paper,
        onSurface: ink,
      ),
      scaffoldBackgroundColor: canvas,
      appBarTheme: const AppBarTheme(
        backgroundColor: paper,
        foregroundColor: ink,
      ),
      inputDecorationTheme: const InputDecorationTheme(
        filled: true,
        fillColor: paper,
        hintStyle: TextStyle(color: caption),
        border: OutlineInputBorder(),
      ),
    ),
    home: const Book(),
  );
}

Widget sheet({required Widget child, Color color = paper}) => DecoratedBox(
  decoration: BoxDecoration(
    color: color,
    borderRadius: BorderRadius.circular(6),
    border: Border.all(color: color == paper ? rule : color),
  ),
  child: child,
);

class Book extends StatefulWidget {
  const Book({super.key});
  @override
  State<Book> createState() => _BookState();
}

class _BookState extends State<Book> {
  final cards = [...examples];
  String query = '';
  final search = TextEditingController();

  @override
  void dispose() {
    search.dispose();
    super.dispose();
  }

  Future<void> edit([Contact? before]) async {
    final after = await Navigator.push<Contact>(
      context,
      MaterialPageRoute(builder: (_) => Editor(before)),
    );
    if (!mounted || after == null) return;
    setState(() {
      if (before == null) {
        cards.insert(0, after);
      } else {
        cards[cards.indexOf(before)] = after;
      }
      search.clear();
      query = '';
    });
  }

  @override
  Widget build(BuildContext context) {
    final found = cards
        .where(
          (card) => [
            card.name,
            ...card.options.map((e) => e.value),
          ].join(' ').toLowerCase().contains(query.trim().toLowerCase()),
        )
        .toList();
    return Scaffold(
      appBar: AppBar(
        title: const Text('NODO', style: title),
        actions: [
          IconButton(
            tooltip: 'Add card',
            icon: const Icon(Icons.add_box_outlined),
            onPressed: () => edit(),
          ),
        ],
      ),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 80),
          children: [
            const Text(
              'FICTIONAL CARDS ONLY',
              style: TextStyle(
                color: primary,
                fontWeight: FontWeight.w800,
                letterSpacing: 1.96,
                fontSize: 14,
              ),
            ),
            const SizedBox(height: 8),
            const Text('Changes disappear when this session ends.'),
            const SizedBox(height: 22),
            TextField(
              controller: search,
              onChanged: (s) => setState(() => query = s),
              decoration: const InputDecoration(
                prefixIcon: Icon(Icons.search),
                hintText: 'Find a name, role or number',
              ),
            ),
            const SizedBox(height: 18),
            Row(
              children: [
                Expanded(
                  child: Text(
                    'Cards  /  ${found.length}',
                    style: const TextStyle(
                      fontWeight: FontWeight.w700,
                      fontSize: 18,
                    ),
                  ),
                ),
                FilledButton.icon(
                  onPressed: () => edit(),
                  icon: const Icon(Icons.add),
                  label: const Text('New card'),
                ),
              ],
            ),
            const SizedBox(height: 18),
            if (found.isEmpty)
              const Padding(
                padding: EdgeInsets.only(bottom: 24),
                child: Text('No matches. Try a shorter search.'),
              ),
            for (final (i, card) in found.indexed)
              Padding(
                padding: const EdgeInsets.only(bottom: 24),
                child: Stack(
                  children: [
                    Positioned.fill(
                      left: 12,
                      right: 12,
                      top: 0,
                      bottom: 10,
                      child: sheet(
                        color: i.isEven ? accent : primary,
                        child: const SizedBox(),
                      ),
                    ),
                    Padding(
                      padding: const EdgeInsets.only(top: 8),
                      child: sheet(
                        child: Padding(
                          padding: const EdgeInsets.all(18),
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: [
                              Text(
                                card.name,
                                style: title.copyWith(fontSize: 24),
                              ),
                              if (card.roles.isNotEmpty)
                                Text(
                                  card.roles.first,
                                  style: const TextStyle(color: caption),
                                ),
                              const SizedBox(height: 14),
                              const Divider(height: 1),
                              const SizedBox(height: 8),
                              Wrap(
                                alignment: WrapAlignment.spaceBetween,
                                crossAxisAlignment: WrapCrossAlignment.center,
                                children: [
                                  TextButton.icon(
                                    onPressed: () => edit(card),
                                    icon: const Icon(Icons.edit_outlined),
                                    label: const Text('Edit'),
                                  ),
                                  OutlinedButton.icon(
                                    onPressed: () => Navigator.push(
                                      context,
                                      MaterialPageRoute<void>(
                                        builder: (_) => Review(card),
                                      ),
                                    ),
                                    icon: const Icon(Icons.qr_code_2),
                                    label: const Text('Review & share'),
                                  ),
                                ],
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            const Divider(height: 1),
            const SizedBox(height: 14),
            const Text(placesNotice, style: TextStyle(fontSize: 14)),
            const SizedBox(height: 6),
            const Text(makerLine, style: TextStyle(fontSize: 14)),
          ],
        ),
      ),
    );
  }
}

class Editor extends StatefulWidget {
  const Editor(this.card, {super.key});
  final Contact? card;
  @override
  State<Editor> createState() => _EditorState();
}

class _EditorState extends State<Editor> {
  final form = GlobalKey<FormState>();
  late final List<TextEditingController> fields;
  static const labels = [
    'Display name',
    'Roles and organisations',
    'Current phones',
    'Current emails',
    'Profiles and portfolios',
    'Retired details • private',
    'Notes • private',
  ];

  @override
  void initState() {
    super.initState();
    final c = widget.card ?? const Contact(name: '');
    fields = [
      c.name,
      c.roles.join('\n'),
      c.phones.join('\n'),
      c.emails.join('\n'),
      c.sites.join('\n'),
      c.retired,
      c.notes,
    ].map((s) => TextEditingController(text: s)).toList();
  }

  @override
  void dispose() {
    for (final f in fields) {
      f.dispose();
    }
    super.dispose();
  }

  void save() {
    if (!form.currentState!.validate()) return;
    final x = fields.map((f) => f.text.trim()).toList();
    Navigator.pop(
      context,
      Contact(
        name: x[0],
        roles: lines(x[1]),
        phones: lines(x[2]),
        emails: lines(x[3]),
        sites: lines(x[4]),
        retired: x[5],
        notes: x[6],
      ),
    );
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: Text(widget.card == null ? 'New card' : 'Edit card'),
      actions: [TextButton(onPressed: save, child: const Text('Save'))],
    ),
    body: SafeArea(
      child: Form(
        key: form,
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(20),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const Text(
                'Use fictional details only. Enter one item per line.',
              ),
              for (final (i, label) in labels.indexed)
                Padding(
                  padding: const EdgeInsets.only(top: 20),
                  child: TextFormField(
                    controller: fields[i],
                    minLines: i == 0 ? 1 : 2,
                    maxLines: i == 0 ? 1 : 6,
                    autocorrect: false,
                    enableSuggestions: false,
                    decoration: InputDecoration(
                      labelText: label,
                      alignLabelWithHint: true,
                    ),
                    validator: (s) {
                      if (i == 0 && (s ?? '').trim().isEmpty)
                        return 'Enter a fictional name.';
                      if (i == 3 &&
                          lines(s ?? '').any(
                            (e) => !RegExp(
                              r'^[^@\s]+@example\.(com|org|net)$',
                              caseSensitive: false,
                            ).hasMatch(e),
                          )) {
                        return 'Use fictional email, e.g. sam@example.org';
                      }
                      if (i == 2 &&
                          lines(s ?? '').any(
                            (p) => !RegExp(r'^\+?1?20255501\d\d$')
                                .hasMatch(p.replaceAll(RegExp(r'[ ()-]'), '')),
                          )) {
                        return 'Use +1 202 555 0100 through 0199.';
                      }
                      if (i == 4 &&
                          lines(s ?? '').any((v) {
                            final uri = Uri.tryParse(v);
                            return uri == null ||
                                uri.scheme != 'https' ||
                                uri.userInfo.isNotEmpty ||
                                !RegExp(r'(^|\.)example\.(org|com|net)$')
                                    .hasMatch(uri.host);
                          }))
                        return 'Use https://name.example.org';
                      return null;
                    },
                  ),
                ),
              const SizedBox(height: 24),
              FilledButton(
                onPressed: save,
                child: const Text('Save in session'),
              ),
            ],
          ),
        ),
      ),
    ),
  );
}

class Review extends StatefulWidget {
  const Review(this.card, {super.key});
  final Contact card;
  @override
  State<Review> createState() => _ReviewState();
}

class _ReviewState extends State<Review> {
  final chosen = <int>{};
  @override
  Widget build(BuildContext context) {
    final c = widget.card;
    final data = vCard(c, chosen);
    return Scaffold(
      appBar: AppBar(title: const Text('Review card')),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.all(20),
          children: [
            Text(c.name, style: title),
            const SizedBox(height: 8),
            const Text(
              'Name always included. Pick additional fields below. Notes and retired details stay private.',
            ),
            const SizedBox(height: 15),
            for (final (i, item) in c.options.indexed)
              CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(item.value),
                subtitle: Text(item.label),
                value: chosen.contains(i),
                onChanged: (on) => setState(() {
                  if (on == true) {
                    chosen.add(i);
                  } else {
                    chosen.remove(i);
                  }
                }),
              ),
            const Divider(),
            const Text(
              'Anyone nearby can scan the QR. Exported copies may sync elsewhere.',
            ),
            const SizedBox(height: 16),
            FilledButton.icon(
              icon: const Icon(Icons.qr_code),
              label: const Text('Preview exchange'),
              onPressed: () => Navigator.push(
                context,
                MaterialPageRoute<void>(builder: (_) => Exchange(data)),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class Exchange extends StatelessWidget {
  const Exchange(this.data, {super.key});
  final String data;
  Future<void> share(BuildContext context) async {
    final box = context.findRenderObject() as RenderBox;
    try {
      await SharePlus.instance.share(
        ShareParams(
          files: [
            XFile.fromData(
              Uint8List.fromList(utf8.encode(data)),
              mimeType: 'text/vcard',
            ),
          ],
          fileNameOverrides: ['nodo.vcf'],
          sharePositionOrigin: box.localToGlobal(Offset.zero) & box.size,
        ),
      );
    } catch (_) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(
            content: Text(
              'Sharing unavailable. Use the QR or select the text.',
            ),
          ),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('Exchange')),
    body: SafeArea(
      child: ListView(
        padding: const EdgeInsets.all(20),
        children: [
          if (utf8.encode(data).length <= 900)
            Center(
              child: QrImageView(
                data: data,
                size: 280,
                padding: const EdgeInsets.all(18),
                backgroundColor: Colors.white,
                semanticsLabel: 'QR for selected card fields',
              ),
            )
          else
            const Text(
              'Too much text for an easy scan. Select fewer fields or share VCF.',
            ),
          const SizedBox(height: 16),
          Builder(
            builder: (button) => FilledButton.icon(
              onPressed: () => share(button),
              icon: const Icon(Icons.ios_share),
              label: const Text('Share VCF file'),
            ),
          ),
          const SizedBox(height: 22),
          const Text(
            'Exact file contents',
            style: TextStyle(fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 12),
          sheet(
            child: Padding(
              padding: const EdgeInsets.all(14),
              child: SelectableText(
                data,
                style: const TextStyle(fontFamily: 'monospace', fontSize: 13),
              ),
            ),
          ),
        ],
      ),
    ),
  );
}
