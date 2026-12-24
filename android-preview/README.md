# NODO Test for Android

> Made for India, the USA, the UK, the EU, Singapore and Canada only. We do not offer it for use in any other place. We do not offer it for use in Quebec. This notice does not change the MIT licence.

Private fictional-data preview. Android 8 or later with an updated Android System WebView.
This small Java wrapper uses the bundled web client, separate from the Flutter prototype.

- Sample contacts, search, edit, field selection and vCard QR work within one session.
- Scan uses the bundled English OCR worker. Pick a fictional image or try the sample.
- Android's document picker opens VCF, CSV and images. No direct camera access.
- Exports use the system document creator. Choose a local folder on your device.
- The share preview includes selected fields. Bulk exports include all public fields.
- Private notes remain outside generated files. Unsaved changes reset after process termination.
- No requested permissions. No INTERNET permission, remote pages, analytics or automatic backup.
- Local documents and clipboard contents can outlive the app. Other apps have separate policies.
- Physical-device behavior remains unverified. Handwriting and crossed-out details require manual review.

## Rebuild

Use a Linux environment with a JDK, Python 3 and Android SDK platform 35.
Install Android build tools 35.0.0. Export ANDROID_SDK_ROOT and run:

```sh
sh android-preview/build.sh /path/outside/repository/NODO-test.apk
```

Optional ECJ_JAR points to Eclipse compiler 3.40.0 instead of javac.
The script generates a temporary local test key and removes it afterwards.
Different signing keys require uninstalling previous builds before installing another.
No production signing key, store distribution or update mechanism is provided.

## Verify on device

Enable airplane mode. Open a sample profile and select just one phone.
Export through Share card, then inspect the saved VCF for excluded fields.
Reimport the file. Try the sample card scan and manual text entry.
Check back navigation, cancellation, rotation, keyboard insets and app restart.
