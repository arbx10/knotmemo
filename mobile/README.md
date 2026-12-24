# NODO · Flutter laboratory

> Made for India, the USA, the UK, the EU, Singapore and Canada only. We do not offer it for use in any other place. We do not offer it for use in Quebec. This notice does not change the MIT licence.

Fictional contacts only. No native binary is included. This source requires Flutter.

## Build locally

Use Flutter 3.47+, Dart 3.13+, Java 17 and Android Studio.
Install Xcode and CocoaPods on macOS for iOS. Run from this directory.

```sh
flutter doctor -v
sh tool/bootstrap.sh
flutter analyze
flutter test
flutter run
flutter build apk --release
# macOS only, simulator
flutter build ios --simulator
```

Bootstrap generates Android and iOS shells using the installed SDK.
It leaves existing native folders untouched. Run once per fresh checkout.
After dependency changes, run `flutter pub get`.
Use Android Gradle Plugin 8.12.1+, Gradle 8.13+, Kotlin 2.2.0+ and iOS 13+.
The generated package identifier is provisional. Replace it before distribution.
Review signing configurations and review the included lockfile before releasing.

## Try it

1. Start with three fictional cards. Add another or edit an example.
2. Enter multiple roles, phones, emails and profile URLs, one per line.
3. Use +1 202 555 0100 through 0199 and reserved example domains.
4. Record private notes and retired details. Save, search, then review.
5. Pick individual fields. The name always appears. Open the exchange preview.
6. Inspect the vCard text. Scan locally or share a fictional VCF.
7. Verify the receiving contact fields manually. Try reversing phone roles.

## Boundaries

- Session memory only. Restarting resets examples. No encrypted database yet.
- Free-text fields cannot reliably distinguish fictional and real details.
- No remote API, analytics, camera, address-book access, training or background sync.
- Two-step review controls QR and VCF. Name-only is the default.
- Notes and retired fields are excluded. Never paste private details into public fields.
- QR images are generated in memory. Nearby cameras can capture displayed content.
- Share sheets can create temporary files. Destinations can retain independent copies.
- Release manifest requests INTERNET removal and disables Android backups.
  Debug tooling can use networking. Inspect the final merged release manifest.
  Verify offline behaviour and platform backup rules on physical devices.
- Dart implements a small vCard 3.0 exporter. Rust integration remains open.
  Importers may discard repeated titles. Oversized exchanges default to file export.
- No OCR, permissions for real records, identity verification, CSV or cloud exchange here.
- Tests last ran on 24 Dec 2026, on Linux. They used Flutter 3.50.4 and Dart 3.14.4.
  All ten standalone contact and export checks passed, web links included.
  Reproduce with `dart tool/smoke.dart` and `dart analyze lib/contact.dart tool/smoke.dart`.
  Dependencies resolved exactly as the lockfile lists them.
  Android and iOS wrapper generation passed in an isolated copy.
  Flutter analysis found no issues. All eight tests passed, including four widget tests.
  Native builds, physical-device QR imports and system sharing remain unverified.

## References

[Flutter setup](https://docs.flutter.dev/install) ·
[Testing](https://docs.flutter.dev/testing/overview) ·
[QR rendering](https://pub.dev/packages/qr_flutter) ·
[Share sheets](https://pub.dev/packages/share_plus) ·
[vCard 3.0](https://www.rfc-editor.org/rfc/rfc2426)

## Interface and fonts

The interface uses Forever Design System colours and locally packaged type.
Ubuntu derivative NODO retains the original outlines and Latin coverage.
We converted both weights from our earlier web fonts to TrueType.
These files retain the [Ubuntu Font Licence](fonts/ubuntu-license.txt).
System fonts provide missing scripts and button labels.
