package ch.robitzs.rats.reader;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.res.Configuration;
import android.graphics.drawable.ColorDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowInsetsController;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

import java.io.ByteArrayInputStream;
import java.util.Collections;

/**
 * The offline About screen: version, privacy policy and open-source licences.
 *
 * The activity loads only the three generated pages and their stylesheet from
 * file:///android_asset/about/. JavaScript, file access, content access and
 * network loads are disabled, and every other request is refused in the
 * client. Host it in a private :about process so the WebView never shares the
 * reader process; the manifest entry belongs to the app shell.
 */
public final class AboutActivity extends Activity {
    private static final String START = "file:///android_asset/about/index.html";
    private static final String ASSET_ROOT = "/android_asset";
    private static final String INDEX = ASSET_ROOT + "/about/index.html";
    private static final String PRIVACY = ASSET_ROOT + "/about/privacy.html";
    private static final String LICENCES = ASSET_ROOT + "/about/licenses.html";
    private static final String STYLE = ASSET_ROOT + "/about/style.css";
    private static final byte[] EMPTY = new byte[0];
    private static boolean dataDirectorySet;

    private static final String ERROR_PAGE = "<!doctype html><html lang=\"en\"><head>"
        + "<meta charset=\"utf-8\">"
        + "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\">"
        + "<meta name=\"color-scheme\" content=\"light dark\">"
        + "<title>About Folio</title><style>html{color-scheme:light dark}"
        + "body{margin:0;padding:24px;background:#fbfaf7;color:#1f1d1a;"
        + "font:17px/1.55 system-ui,sans-serif}"
        + "@media (prefers-color-scheme:dark){body{background:#121212;color:#e6e1d8}}"
        + "</style></head><body>"
        + "<h1>About Folio</h1><p>The bundled About pages could not be opened.</p></body></html>";

    private WebView web;
    private Object backCallback;

    @Override
    @SuppressWarnings("deprecation")
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        int night = getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK;
        int background = night == Configuration.UI_MODE_NIGHT_YES ? 0xff121212 : 0xfffbfaf7;
        getWindow().setBackgroundDrawable(new ColorDrawable(background));

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P && !dataDirectorySet) {
            WebView.setDataDirectorySuffix("about");
            dataDirectorySet = true;
        }
        web = new WebView(this);
        web.setBackgroundColor(background);
        web.setOverScrollMode(View.OVER_SCROLL_IF_CONTENT_SCROLLS);

        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(false);
        settings.setJavaScriptCanOpenWindowsAutomatically(false);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setAllowFileAccessFromFileURLs(false);
        settings.setAllowUniversalAccessFromFileURLs(false);
        settings.setBlockNetworkLoads(true);
        settings.setDomStorageEnabled(false);
        settings.setDatabaseEnabled(false);
        settings.setGeolocationEnabled(false);
        settings.setSupportMultipleWindows(false);
        settings.setMediaPlaybackRequiresUserGesture(true);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setLoadsImagesAutomatically(false);
        settings.setDefaultTextEncodingName("utf-8");
        settings.setUseWideViewPort(false);
        settings.setLoadWithOverviewMode(false);
        settings.setSupportZoom(true);
        settings.setBuiltInZoomControls(false);
        settings.setDisplayZoomControls(false);

        web.setWebViewClient(new LocalPages());
        fitInsets(web);
        setContentView(web);
        styleSystemBars(background, night == Configuration.UI_MODE_NIGHT_YES);
        if (state == null || web.restoreState(state) == null) {
            web.loadUrl(START);
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            OnBackInvokedCallback callback = this::navigateBack;
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT, callback);
            backCallback = callback;
        }
    }

    /**
     * Keeps the page out of the status and navigation bars on target-36
     * edge-to-edge windows, where the decor no longer insets the content.
     */
    @SuppressWarnings("deprecation")
    private static void fitInsets(WebView view) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Api30.fit(view);
            return;
        }
        view.setOnApplyWindowInsetsListener((target, insets) -> {
            target.setPadding(
                insets.getSystemWindowInsetLeft(),
                insets.getSystemWindowInsetTop(),
                insets.getSystemWindowInsetRight(),
                insets.getSystemWindowInsetBottom());
            return insets;
        });
    }

    /** API 30 insets also cover display cutouts and gesture navigation. */
    @android.annotation.TargetApi(Build.VERSION_CODES.R)
    private static final class Api30 {
        static void fit(WebView view) {
            view.setOnApplyWindowInsetsListener((target, insets) -> {
                android.graphics.Insets bars = insets.getInsets(
                    android.view.WindowInsets.Type.systemBars()
                        | android.view.WindowInsets.Type.displayCutout());
                target.setPadding(bars.left, bars.top, bars.right, bars.bottom);
                return insets;
            });
        }

        static void styleSystemBars(Window window, boolean dark) {
            WindowInsetsController controller = window.getInsetsController();
            if (controller != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                controller.setSystemBarsAppearance(dark ? 0 : mask, mask);
            }
        }
    }

    /** Matches the status and navigation bar icons to the page background. */
    @SuppressWarnings("deprecation")
    private void styleSystemBars(int background, boolean dark) {
        Window window = getWindow();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Api30.styleSystemBars(window, dark);
        } else {
            int flags = window.getDecorView().getSystemUiVisibility();
            if (dark) {
                flags &= ~View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            } else {
                flags |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                if (dark) {
                    flags &= ~View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                } else {
                    flags |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                }
            }
            window.getDecorView().setSystemUiVisibility(flags);
        }
        window.setStatusBarColor(background);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            window.setNavigationBarColor(background);
        }
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        if (web != null) {
            web.saveState(state);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        navigateBack();
    }

    private void navigateBack() {
        if (web != null && web.canGoBack()) {
            web.goBack();
        } else {
            finish();
        }
    }

    @Override
    protected void onDestroy() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
                && backCallback instanceof OnBackInvokedCallback) {
            getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(
                (OnBackInvokedCallback) backCallback);
            backCallback = null;
        }
        if (web != null) {
            web.stopLoading();
            web.destroy();
            web = null;
        }
        super.onDestroy();
    }

    private static boolean isPage(Uri url) {
        if (url == null || !"file".equalsIgnoreCase(url.getScheme())) {
            return false;
        }
        String authority = url.getAuthority();
        if (authority != null && !authority.isEmpty()) {
            return false;
        }
        String path = url.getPath();
        return INDEX.equals(path) || PRIVACY.equals(path) || LICENCES.equals(path);
    }

    private static boolean isAllowedAsset(Uri url) {
        if (isPage(url)) {
            return true;
        }
        if (url == null || !"file".equalsIgnoreCase(url.getScheme())) {
            return false;
        }
        String authority = url.getAuthority();
        return (authority == null || authority.isEmpty()) && STYLE.equals(url.getPath());
    }

    /** Opens a user-chosen web or mail link outside the WebView. */
    private void openOutside(Uri url) {
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, url));
        } catch (ActivityNotFoundException | SecurityException ignored) {
            // No browser or mail app is installed; the WebView still loads nothing.
        }
    }

    private boolean handle(Uri url) {
        String scheme = url == null ? null : url.getScheme();
        if (scheme == null) {
            return true;
        }
        if ("file".equalsIgnoreCase(scheme)) {
            return !isPage(url);
        }
        if ("http".equalsIgnoreCase(scheme)
                || "https".equalsIgnoreCase(scheme)
                || "mailto".equalsIgnoreCase(scheme)) {
            openOutside(url);
            return true;
        }
        return true;
    }

    private static WebResourceResponse blocked() {
        return new WebResourceResponse(
            "text/plain", "utf-8", 403, "Blocked", Collections.emptyMap(),
            new ByteArrayInputStream(EMPTY));
    }

    private final class LocalPages extends WebViewClient {
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            return request == null || handle(request.getUrl());
        }

        @Override
        @SuppressWarnings("deprecation")
        public boolean shouldOverrideUrlLoading(WebView view, String url) {
            return url == null || handle(Uri.parse(url));
        }

        @Override
        public WebResourceResponse shouldInterceptRequest(
                WebView view, WebResourceRequest request) {
            if (request != null && isAllowedAsset(request.getUrl())) {
                return null;
            }
            return blocked();
        }

        @Override
        public void onReceivedError(
                WebView view, WebResourceRequest request, WebResourceError error) {
            if (request != null && request.isForMainFrame()) {
                showError(view);
            }
        }

        @Override
        @SuppressWarnings("deprecation")
        public void onReceivedError(
                WebView view, int code, String description, String failingUrl) {
            if (failingUrl != null && failingUrl.equals(view.getUrl())) {
                showError(view);
            }
        }

        private void showError(WebView view) {
            view.loadDataWithBaseURL(null, ERROR_PAGE, "text/html", "utf-8", null);
        }
    }
}
