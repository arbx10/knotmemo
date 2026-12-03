#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
command -v flutter >/dev/null || { echo 'Flutter SDK required.' >&2; exit 1; }
if [ -e android ] || [ -e ios ]; then
  echo 'Native folders already exist. Refusing to overwrite them.' >&2
  exit 1
fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
flutter create --no-pub --platforms=android,ios --org org.example --project-name knotmemo "$tmp/knotmemo"
cp -R "$tmp/knotmemo/android" "$tmp/knotmemo/ios" .
# A dedicated release manifest strips network permissions added by dependencies.
mkdir -p android/app/src/release
cat > android/app/src/release/AndroidManifest.xml <<'XML'
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
          xmlns:tools="http://schemas.android.com/tools">
    <uses-permission android:name="android.permission.INTERNET" tools:node="remove"/>
    <application android:allowBackup="false" tools:replace="android:allowBackup"/>
</manifest>
XML
flutter pub get
