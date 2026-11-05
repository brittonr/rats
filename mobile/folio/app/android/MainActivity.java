package ch.robitzs.rats.reader;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.Intent;
import android.content.res.Configuration;
import android.os.Build;
import android.database.Cursor;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.net.Uri;
import android.os.BatteryManager;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.view.KeyEvent;
import android.view.WindowManager;
import android.widget.EditText;
import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;
import android.window.OnBackInvokedDispatcher;
import android.util.Log;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * NativeActivity shell for the Rust reader, with a document picker.
 *
 * The Rust side owns the book once the file is copied; this class only obtains
 * a readable URI through Storage Access Framework and calls back with the
 * private path. No content URI or permission outlives the import.
 */
public final class MainActivity extends NativeActivity {
    static {
        // NativeActivity loads the library for android_main; loading it again
        // in the app class loader makes this class's JNI callback resolvable.
        System.loadLibrary("folio_reader");
    }

    private static final String TAG = "folio-reader";
    private static final int PICK_EPUB = 41;
    private static final int PICK_FOLDER = 42;

    private SensorManager hingeManager;
    private SensorEventListener hingeListener;

    /** Opens Android's tree picker for a sync folder. */
    public void pickFolder() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
        intent.addFlags(Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
        startActivityForResult(intent, PICK_FOLDER);
    }

    /** Lists a persisted tree as the engine's sync::Listing JSON. */
    public String listFolder(String tree) {
        return new FolderSync(this).list(Uri.parse(tree));
    }

    /** Applies the engine's sync::Plan JSON inside a persisted tree. */
    public String applyFolder(String tree, String plan) {
        return new FolderSync(this).apply(
            Uri.parse(tree), plan, new java.io.File(getFilesDir(), "books"), null);
    }

    public void forgetFolder(String tree) {
        new FolderSync(this).forget(Uri.parse(tree));
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        nativeNightMode(isNightMode());
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                () -> {
                    if (!nativeBack()) {
                        finish();
                    }
                }
            );
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        startHingeSensor();
    }

    @Override
    protected void onPause() {
        stopHingeSensor();
        super.onPause();
    }

    @Override
    public void onConfigurationChanged(Configuration configuration) {
        super.onConfigurationChanged(configuration);
        nativeNightMode(isNightMode());
    }

    private void startHingeSensor() {
        if (Build.VERSION.SDK_INT < 30) {
            nativeFoldAngle(-1.0f);
            return;
        }
        hingeManager = (SensorManager) getSystemService(SENSOR_SERVICE);
        Sensor hinge = hingeManager == null
            ? null
            : hingeManager.getDefaultSensor(Sensor.TYPE_HINGE_ANGLE);
        if (hinge == null) {
            nativeFoldAngle(-1.0f);
            return;
        }
        if (hingeListener == null) {
            hingeListener = new SensorEventListener() {
                @Override
                public void onSensorChanged(SensorEvent event) {
                    if (event.values.length > 0) {
                        nativeFoldAngle(event.values[0]);
                    }
                }

                @Override
                public void onAccuracyChanged(Sensor sensor, int accuracy) {
                }
            };
        }
        if (!hingeManager.registerListener(
                hingeListener, hinge, SensorManager.SENSOR_DELAY_NORMAL)) {
            nativeFoldAngle(-1.0f);
        }
    }

    private void stopHingeSensor() {
        if (hingeManager != null && hingeListener != null) {
            hingeManager.unregisterListener(hingeListener);
        }
        nativeFoldAngle(-1.0f);
    }

    private boolean isNightMode() {
        int mode = getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK;
        return mode == Configuration.UI_MODE_NIGHT_YES;
    }

    @Override
    public void onBackPressed() {
        if (!nativeBack()) {
            super.onBackPressed();
        }
    }

    /** Opens an external http(s)/mailto link in the user's browser or mail app. */
    public void openUrl(String url) {
        Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
        startActivity(intent);
    }

    /** Running-head time and battery level. */
    public String statusLine() {
        BatteryManager battery = (BatteryManager) getSystemService(BATTERY_SERVICE);
        int percent = battery == null
            ? -1
            : battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY);
        String clock = new SimpleDateFormat("HH:mm", Locale.getDefault()).format(new Date());
        return percent >= 0 ? clock + " · " + percent + "%" : clock;
    }

    /** Keeps the screen awake while a book is open, when the reader asks. */
    public void setKeepAwake(boolean on) {
        runOnUiThread(() -> {
            if (on) {
                getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            } else {
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            }
        });
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        int key = event.getKeyCode();
        if (event.getAction() == KeyEvent.ACTION_DOWN
                && (key == KeyEvent.KEYCODE_VOLUME_DOWN || key == KeyEvent.KEYCODE_VOLUME_UP)) {
            if (nativeVolume(key == KeyEvent.KEYCODE_VOLUME_UP)) {
                return true;
            }
        }
        return super.dispatchKeyEvent(event);
    }

    /** Called from Rust for the Android search and source-address dialogs. */
    public void promptText(String id, String title, String initial) {
        runOnUiThread(() -> {
            EditText input = new EditText(this);
            input.setText(initial == null ? "" : initial);
            input.setSelection(input.getText().length());
            new AlertDialog.Builder(this)
                .setTitle(title)
                .setView(input)
                .setPositiveButton("OK", (dialog, which) ->
                    nativeTextResult(id, input.getText().toString()))
                .setNegativeButton("Cancel", null)
                .show();
            input.requestFocus();
        });
    }

    /** Called from Rust through JNI when the shelf's Import button is pressed. */
    public void pickBook() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("*/*");
        intent.putExtra(Intent.EXTRA_MIME_TYPES, new String[] {
            "application/epub+zip",
            "application/zip",
            "application/octet-stream",
        });
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        startActivityForResult(intent, PICK_EPUB);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == PICK_FOLDER && resultCode == RESULT_OK && data != null) {
            Uri tree = data.getData();
            if (tree == null) {
                return;
            }
            try {
                String name = new FolderSync(this).adopt(tree, data.getFlags());
                nativeFolderChosen(tree.toString(), name);
            } catch (RuntimeException error) {
                android.util.Log.e(TAG, "cannot adopt sync folder", error);
            }
            return;
        }
        if (requestCode != PICK_EPUB || resultCode != RESULT_OK || data == null) {
            return;
        }
        Uri uri = data.getData();
        if (uri == null) {
            return;
        }
        String name = displayName(uri);
        if (name == null || name.isEmpty()) {
            name = "imported.epub";
        }
        name = name.replaceAll("[^A-Za-z0-9._ -]", "_");
        if (!name.toLowerCase().endsWith(".epub")) {
            name = name + ".epub";
        }
        File books = new File(getFilesDir(), "books");
        if (!books.exists() && !books.mkdirs()) {
            Log.e(TAG, "cannot create " + books);
            return;
        }
        File target = new File(books, name);
        try (InputStream input = getContentResolver().openInputStream(uri);
             OutputStream output = new FileOutputStream(target)) {
            if (input == null) {
                return;
            }
            byte[] buffer = new byte[64 * 1024];
            int read;
            while ((read = input.read(buffer)) > 0) {
                output.write(buffer, 0, read);
            }
            nativeImported(target.getAbsolutePath());
        } catch (Exception error) {
            Log.e(TAG, "import failed", error);
            target.delete();
        }
    }

    private String displayName(Uri uri) {
        try (Cursor cursor = getContentResolver().query(uri, null, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                int column = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (column >= 0) {
                    return cursor.getString(column);
                }
            }
        } catch (Exception ignored) {
            // Fall back to the URI's last path segment.
        }
        return uri.getLastPathSegment();
    }

    private static native void nativeImported(String path);

    private static native boolean nativeBack();

    private static native boolean nativeVolume(boolean up);

    private static native void nativeNightMode(boolean dark);

    private static native void nativeFoldAngle(float degrees);

    private static native void nativeTextResult(String id, String text);

    private static native void nativeFolderChosen(String tree, String name);
}
