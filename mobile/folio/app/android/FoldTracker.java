package ch.robitzs.rats.reader;

import android.app.Activity;
import android.content.Context;
import android.graphics.Rect;
import android.os.Build;
import android.util.Log;

import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.List;
import java.util.function.Consumer;

/** Optional OEM Window Extensions, without a bundled AndroidX dependency. */
final class FoldTracker {
    interface Listener {
        void onFold(int width, int height, boolean vertical, int start, int end);
    }

    private static final String EXT = "androidx.window.extensions.";
    private static final int FLAT = 1;
    private static final int HALF_OPENED = 2;
    private final Activity activity;
    private final Listener listener;
    private Object component;
    private Object consumer;
    private Method remove;

    FoldTracker(Activity activity, Listener listener) {
        this.activity = activity;
        this.listener = listener;
    }

    void start() {
        if (Build.VERSION.SDK_INT < 30 || consumer != null) return;
        ClassLoader loader = activity.getClassLoader();
        try {
            Class<?> provider = loader.loadClass(EXT + "WindowExtensionsProvider");
            Class<?> extensions = loader.loadClass(EXT + "WindowExtensions");
            Object instance = provider.getMethod("getWindowExtensions").invoke(null);
            int level = (Integer) extensions.getMethod("getVendorApiLevel").invoke(instance);
            if (level < 1) return;
            Object layout = extensions.getMethod("getWindowLayoutComponent").invoke(instance);
            if (layout == null) return;
            Class<?> layoutType = loader.loadClass(EXT + "layout.WindowLayoutComponent");
            Class<?> info = loader.loadClass(EXT + "layout.WindowLayoutInfo");
            Class<?> fold = loader.loadClass(EXT + "layout.FoldingFeature");
            Method features = info.getMethod("getDisplayFeatures");
            Method bounds = fold.getMethod("getBounds");
            Method state = fold.getMethod("getState");
            Class<?> callback = level >= 2 ? loader.loadClass(EXT + "core.util.function.Consumer") : Consumer.class;
            Method add = layoutType.getMethod("addWindowLayoutInfoListener",
                    level >= 2 ? Context.class : Activity.class, callback);
            remove = layoutType.getMethod("removeWindowLayoutInfoListener", callback);
            component = layout;
            consumer = Proxy.newProxyInstance(loader, new Class<?>[] {callback}, (proxy, method, arguments) -> {
                switch (method.getName()) {
                    case "accept":
                        Object update = arguments[0];
                        activity.runOnUiThread(() -> {
                            if (proxy == consumer) report(update, fold, features, bounds, state);
                        });
                        return null;
                    case "hashCode": return System.identityHashCode(proxy);
                    case "equals": return proxy == arguments[0];
                    default: return "Folio FoldTracker";
                }
            });
            add.invoke(component, activity, consumer);
        } catch (ClassNotFoundException absent) {
            // Non-foldables need not ship the library.
        } catch (ReflectiveOperationException | LinkageError | RuntimeException error) {
            Log.w("folio-reader", "Cannot observe window folds", error);
            stop();
        }
    }

    void stop() {
        Object previous = consumer;
        consumer = null;
        if (previous != null) {
            try {
                remove.invoke(component, previous);
            } catch (ReflectiveOperationException | LinkageError | RuntimeException error) {
                Log.w("folio-reader", "Cannot remove window fold listener", error);
            }
        }
        component = null;
        remove = null;
        listener.onFold(0, 0, false, 0, 0);
    }

    private void report(Object info, Class<?> fold, Method features, Method bounds, Method state) {
        try {
            Rect window = activity.getWindowManager().getCurrentWindowMetrics().getBounds();
            for (Object feature : (List<?>) features.invoke(info)) {
                if (!fold.isInstance(feature)) continue;
                int posture = (Integer) state.invoke(feature);
                Rect band = (Rect) bounds.invoke(feature);
                if ((posture == FLAT || posture == HALF_OPENED) && band.height() > band.width()
                        && band.top <= 0 && band.bottom >= window.height()
                        && band.left > 0 && band.right < window.width()) {
                    listener.onFold(window.width(), window.height(), true, band.left, band.right);
                    return;
                }
                if (posture == HALF_OPENED && band.width() > band.height()
                        && band.left <= 0 && band.right >= window.width()
                        && band.top > 0 && band.bottom < window.height()) {
                    listener.onFold(window.width(), window.height(), false, band.top, band.bottom);
                    return;
                }
            }
        } catch (ReflectiveOperationException | LinkageError | RuntimeException error) {
            Log.w("folio-reader", "Cannot read window fold", error);
        }
        listener.onFold(0, 0, false, 0, 0);
    }
}
