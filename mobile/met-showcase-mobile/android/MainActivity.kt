package dev.dioxus.main

import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.KeyEvent
import android.view.View
import android.view.WindowInsetsController
import android.view.inputmethod.InputMethodManager
import android.webkit.WebView
import android.window.OnBackInvokedDispatcher

typealias BuildConfig = ch.robitzs.rats.metshowcase.BuildConfig

/**
 * Android shell additions for the Meteorite showcase.
 *
 * The WebView owns the in-page overlays. Back first asks the page to close an
 * open shortcut overlay or dialog; only when neither exists does it finish the
 * activity. A lightweight poll mirrors `data-met-showcase-theme` to the
 * status/navigation bar icon appearance, which the system cannot observe from
 * the web content itself.
 */
class MainActivity : WryActivity() {
    private var webView: WebView? = null
    private var backPending = false
    private var barSyncRunning = false
    private val barHandler = Handler(Looper.getMainLooper())

    private val barSync = object : Runnable {
        override fun run() {
            val view = webView
            if (view == null) {
                barSyncRunning = false
                return
            }
            view.evaluateJavascript(THEME_SCRIPT) { value ->
                applyBars(value?.contains("light") == true)
                if (barSyncRunning) {
                    barHandler.postDelayed(this, BAR_POLL_MS)
                }
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT
            ) {
                handleBack()
            }
        }
    }

    override fun onWebViewCreate(webView: WebView) {
        this.webView = webView
        startBarSync()
    }

    override fun onResume() {
        super.onResume()
        startBarSync()
    }

    override fun onPause() {
        stopBarSync()
        super.onPause()
    }

    override fun onDestroy() {
        stopBarSync()
        super.onDestroy()
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            handleBack()
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    override fun onBackPressed() {
        handleBack()
    }

    private fun handleBack() {
        if (backPending) {
            return
        }
        val view = webView
        if (view == null) {
            finish()
            return
        }
        val keyboard = getSystemService(INPUT_METHOD_SERVICE) as? InputMethodManager
        if (keyboard?.isAcceptingText == true) {
            keyboard.hideSoftInputFromWindow(view.windowToken, 0)
            return
        }
        backPending = true
        view.evaluateJavascript(ESCAPE_SCRIPT) { result ->
            backPending = false
            if (result?.trim() != "true") {
                finish()
            }
        }
    }

    private fun startBarSync() {
        if (barSyncRunning || webView == null) {
            return
        }
        barSyncRunning = true
        barHandler.post(barSync)
    }

    private fun stopBarSync() {
        barSyncRunning = false
        barHandler.removeCallbacks(barSync)
    }

    private fun applyBars(light: Boolean) {
        if (Build.VERSION.SDK_INT >= 30) {
            val mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            window.insetsController?.setSystemBarsAppearance(
                if (light) mask else 0,
                mask
            )
            return
        }
        @Suppress("DEPRECATION")
        var flags = window.decorView.systemUiVisibility
        if (Build.VERSION.SDK_INT >= 23) {
            flags = if (light) {
                flags or View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
            } else {
                flags and View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR.inv()
            }
        }
        if (Build.VERSION.SDK_INT >= 26) {
            flags = if (light) {
                flags or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
            } else {
                flags and View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR.inv()
            }
        }
        @Suppress("DEPRECATION")
        window.decorView.systemUiVisibility = flags
    }

    companion object {
        private const val BAR_POLL_MS = 500L
        private const val THEME_SCRIPT = """
            (function() {
                var root = document.querySelector('.met-showcase-root');
                return root ? root.getAttribute('data-met-showcase-theme') : '';
            })()
        """
        private const val ESCAPE_SCRIPT = """
            (function() {
                var shortcuts = document.querySelector('.met-shortcuts-backdrop');
                if (shortcuts) {
                    shortcuts.focus();
                    shortcuts.dispatchEvent(new KeyboardEvent('keydown', {
                        key: 'Escape', code: 'Escape', bubbles: true, cancelable: true
                    }));
                    return true;
                }
                var dialog = document.querySelector('[role="dialog"]');
                if (dialog) {
                    document.dispatchEvent(new KeyboardEvent('keydown', {
                        key: 'Escape', code: 'Escape', bubbles: true, cancelable: true
                    }));
                    return true;
                }
                return false;
            })()
        """
    }
}
