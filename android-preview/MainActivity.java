package org.knotmemo.preview;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.view.WindowManager;
import android.webkit.*;
import android.widget.Toast;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.Collections;

/** Standalone fictional-data demo. All app routes resolve to packaged assets. */
@SuppressWarnings("deprecation")
public final class MainActivity extends Activity {
    private static final String HOST = "appassets.androidplatform.net";
    private static final String HOME = "https://" + HOST + "/index.html";
    private static final int SAVE = 1, OPEN = 2;
    private WebView web;
    private ValueCallback<Uri[]> chooser;
    private byte[] output;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setFlags(WindowManager.LayoutParams.FLAG_SECURE,
                WindowManager.LayoutParams.FLAG_SECURE);
        web = new WebView(this);
        web.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        web.setBackgroundColor(0xffdce2e6);
        if (android.os.Build.VERSION.SDK_INT >= 35) {
            web.setOnApplyWindowInsetsListener((view, insets) -> {
                android.graphics.Insets bars = insets.getInsets(
                    android.view.WindowInsets.Type.systemBars() |
                    android.view.WindowInsets.Type.displayCutout() |
                    android.view.WindowInsets.Type.ime());
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
                return insets;
            });
        }
        setContentView(web);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true);
        settings.setCacheMode(WebSettings.LOAD_NO_CACHE);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        CookieManager.getInstance().setAcceptCookie(false);
        web.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest req) {
                return !HOME.equals(req.getUrl().toString());
            }
            @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest req) {
                Uri uri = req.getUrl();
                String path = uri.getPath();
                if ("GET".equals(req.getMethod()) && "https".equals(uri.getScheme())
                        && HOST.equals(uri.getAuthority()) && path != null
                        && path.matches("/((?:ocr|fonts)/)?[a-zA-Z0-9_.-]+") && !path.contains("..")) {
                    try {
                        String type = mime(path);
                        return new WebResourceResponse(type, type.startsWith("text/") ? "UTF-8" : null,
                            200, "OK", Collections.singletonMap("Cache-Control", "no-store"),
                            getAssets().open(path.substring(1)));
                    } catch (IOException ignored) { }
                }
                return new WebResourceResponse("text/plain", "UTF-8", 404, "Not Found",
                        Collections.emptyMap(), new ByteArrayInputStream(new byte[0]));
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onShowFileChooser(WebView w, ValueCallback<Uri[]> reply,
                                                        FileChooserParams params) {
                if (chooser != null || !HOME.equals(w.getUrl())) return false;
                boolean image = false;
                for (String type : params.getAcceptTypes()) {
                    if (type.startsWith("image/")) image = true;
                }
                chooser = reply;
                Intent request = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                    .setType(image ? "image/*" : "*/*");
                try { startActivityForResult(request, OPEN); }
                catch (RuntimeException e) {
                    chooser = null;
                    reply.onReceiveValue(null);
                    notice("No file picker available.");
                }
                return true;
            }
        });
        web.addJavascriptInterface(new LocalExport(), "KnotMemoExport");
        web.loadUrl(HOME);
    }

    private static String mime(String path) {
        if (path.endsWith(".html")) return "text/html";
        if (path.endsWith(".css")) return "text/css";
        if (path.endsWith(".js")) return "text/javascript";
        if (path.endsWith(".webmanifest")) return "application/manifest+json";
        if (path.endsWith(".woff2")) return "font/woff2";
        if (path.endsWith(".ttf")) return "font/ttf";
        if (path.endsWith(".svg")) return "image/svg+xml";
        if (path.endsWith(".wasm")) return "application/wasm";
        if (path.endsWith(".txt")) return "text/plain";
        return "application/octet-stream";
    }

    public final class LocalExport {
        @JavascriptInterface public void save(String data, String name) {
            if (data == null || name == null || !name.matches("contacts?\\.vcf|contacts\\.csv")) return;
            runOnUiThread(() -> {
                if (isFinishing() || isDestroyed() || output != null || !HOME.equals(web.getUrl())) return;
                if (data.length() > 8000000) { notice("Export smaller groups of contacts."); return; }
                output = data.getBytes(StandardCharsets.UTF_8);
                Intent request = new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY, true)
                    .setType(name.endsWith(".csv") ? "text/csv" : "text/vcard")
                    .putExtra(Intent.EXTRA_TITLE, name);
                try { startActivityForResult(request, SAVE); }
                catch (RuntimeException e) { output = null; notice("No document picker available."); }
            });
        }
    }

    @Override protected void onActivityResult(int code, int result, Intent data) {
        super.onActivityResult(code, result, data);
        Uri uri = (result == RESULT_OK && data != null) ? data.getData() : null;
        if (uri != null && !"content".equals(uri.getScheme())) uri = null;
        if (code == OPEN && chooser != null) {
            chooser.onReceiveValue(uri == null ? null : new Uri[]{uri});
            chooser = null;
        }
        if (code == SAVE) {
            final byte[] bytes = output;
            output = null;
            if (uri == null) return;
            if (bytes == null) { notice("Session expired. Export again."); return; }
            final Uri destination = uri;
            new Thread(() -> {
                try (OutputStream stream = getContentResolver().openOutputStream(destination, "wt")) {
                    if (stream == null) throw new IOException();
                    stream.write(bytes);
                } catch (Exception e) {
                    runOnUiThread(() -> notice("Could not write the file."));
                    return;
                }
                runOnUiThread(() -> notice("File saved."));
            }).start();
        }
    }

    private void notice(String text) { Toast.makeText(this, text, Toast.LENGTH_SHORT).show(); }
    @Override public void onBackPressed() {
        web.evaluateJavascript("(function(){const m=document.querySelector('dialog[open]');"
            + "if(m){m.close();return true;}if(document.body.classList.contains('detail')){"
            + "document.body.classList.remove('detail');return true;}return false;})()",
            result -> { if (!"true".equals(result)) finish(); });
    }
    @Override protected void onDestroy() {
        if (chooser != null) chooser.onReceiveValue(null);
        chooser = null;
        output = null;
        web.removeJavascriptInterface("KnotMemoExport");
        web.destroy();
        super.onDestroy();
    }
}
