#!/bin/sh
# Standalone private preview. Keep all signing material outside the source tree.
set -eu
umask 077
here=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
out="${1:-$PWD/KnotMemo-test.apk}"
case "$out" in /*) ;; *) out="$PWD/$out";; esac
if [ -e "$out" ]; then echo 'Choose a new output filename.' >&2; exit 1; fi
: "${ANDROID_SDK_ROOT:?Set ANDROID_SDK_ROOT to an Android SDK with platform 35 and build tools 35.0.0}"
tools="${BUILD_TOOLS:-$ANDROID_SDK_ROOT/build-tools/35.0.0}"
platform="$ANDROID_SDK_ROOT/platforms/android-35/android.jar"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/classes" "$tmp/dex" "$tmp/assets"
cp -R "$here/../web/." "$tmp/assets/"
python3 - "$tmp/assets/app.js" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1])
s=p.read_text()
marker='function save(data,name){'
if s.count(marker)!=1:
    raise SystemExit('Review Android export integration after web changes.')
p.write_text(s.replace(marker,marker+'\n if (window.KnotMemoExport) {window.KnotMemoExport.save(data,name);return}'))
PY
if [ -n "${ECJ_JAR:-}" ]; then
  java -jar "$ECJ_JAR" -proc:none -1.8 -encoding UTF-8 -bootclasspath "$platform:$tools/core-lambda-stubs.jar" -d "$tmp/classes" "$here/MainActivity.java"
else
  javac --release 8 -encoding UTF-8 -classpath "$platform" -d "$tmp/classes" "$here/MainActivity.java"
fi
"$tools/d8" --min-api 26 --lib "$platform" --output "$tmp/dex" "$tmp/classes/org/knotmemo/preview/"*.class
"$tools/aapt2" compile --dir "$here/res" -o "$tmp/res.zip"
"$tools/aapt2" link -I "$platform" --manifest "$here/AndroidManifest.xml" -A "$tmp/assets" -o "$tmp/package.apk" "$tmp/res.zip"
python3 - "$tmp" <<'PY'
from pathlib import Path
from zipfile import ZipFile
import sys
base=Path(sys.argv[1])
with ZipFile(base/'package.apk','a') as z: z.write(base/'dex/classes.dex','classes.dex')
PY
"$tools/zipalign" -f 4 "$tmp/package.apk" "$tmp/aligned.apk"
head -c 30 /dev/urandom | base64 > "$tmp/password"
keytool -genkeypair -alias test -keyalg RSA -keysize 3072 -keystore "$tmp/test.p12" -storepass:file "$tmp/password" -validity 3650 -dname 'CN=KnotMemo Local Test, OU=Fictional Demo'
"$tools/apksigner" sign --v4-signing-enabled false --ks "$tmp/test.p12" --ks-key-alias test --ks-pass "file:$tmp/password" --out "$out" "$tmp/aligned.apk"
"$tools/apksigner" verify --verbose --print-certs "$out"
"$tools/zipalign" -c 4 "$out"
"$tools/aapt" dump permissions "$out"
