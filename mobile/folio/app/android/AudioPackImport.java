package ch.robitzs.rats.reader;

import android.app.AlertDialog;
import android.content.ContentResolver;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import java.util.TreeMap;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;

/** Copies one selected voice directory. Rust validates the edition, text and hashes before publication. */
final class AudioPackImport {
    private static final long INDEX_LIMIT = 16L * 1024 * 1024;
    private static final long PART_LIMIT = 32L * 1024 * 1024;
    private static final long TOTAL_LIMIT = 1024L * 1024 * 1024;
    private static final AtomicBoolean COPYING = new AtomicBoolean();

    private AudioPackImport() {}

    static void start(Context context, Uri tree, String book) {
        start(context, tree, DocumentsContract.getTreeDocumentId(tree), book);
    }

    private static void start(Context context, Uri tree, String directory, String book) {
        Context app = context.getApplicationContext();
        if (!COPYING.compareAndSet(false, true)) {
            nativeImportFailed(book, "An audio pack is already being imported.");
            return;
        }
        new Thread(() -> {
            try {
                copy(app, tree, directory, book);
            } finally {
                COPYING.set(false);
            }
        }, "Folio audio import").start();
    }

    static void fromSyncFolder(MainActivity activity, Uri tree, String path, String book) {
        new Thread(() -> {
            try {
                FolderSync folder = new FolderSync(activity);
                String[] components = path.split("/", -1);
                if (components.length > 8) throw new IOException("Book path is too deep");
                for (String component : components) {
                    if (component.isEmpty() || component.equals(".") || component.equals("..")) {
                        throw new IOException("Invalid synced book path");
                    }
                }
                String parent = DocumentsContract.getTreeDocumentId(tree);
                for (int i = 0; i < components.length - 1; i++) {
                    parent = findDirectory(folder, tree, parent, components[i]);
                }
                String name = components[components.length - 1];
                int extension = name.length() - ".epub".length();
                String stem = extension > 0 && name.regionMatches(true, extension, ".epub", 0, 5)
                        ? name.substring(0, extension) : name;
                String sidecar = findDirectory(folder, tree, parent, stem + ".folio-audio");
                Map<String, String> voices = new TreeMap<>();
                boolean flat = false;
                try (Cursor cursor = folder.children(tree, sidecar)) {
                    if (cursor.getCount() > 4096) throw new IOException("Too many entries in the audio folder");
                    while (cursor.moveToNext()) {
                        String entry = cursor.getString(1);
                        String document = cursor.getString(0);
                        if (entry == null || document == null) continue;
                        if (Document.MIME_TYPE_DIR.equals(cursor.getString(2))) {
                            if (entry.matches("[a-zA-Z0-9][a-zA-Z0-9_-]{0,63}")) {
                                if (voices.put(entry, document) != null || voices.size() > 64) {
                                    throw new IOException("Too many or duplicate voices in the audio folder");
                                }
                            }
                        } else if (entry.equals("manifest.json")) {
                            flat = true;
                        }
                    }
                }
                if (flat) {
                    start(activity, tree, sidecar, book);
                } else if (voices.isEmpty()) {
                    throw new IOException("No voice directories in " + stem + ".folio-audio");
                } else {
                    String[] labels = voices.keySet().toArray(new String[0]);
                    String[] documents = voices.values().toArray(new String[0]);
                    activity.runOnUiThread(() -> {
                        if (!activity.isFinishing() && !activity.isDestroyed()) {
                            new AlertDialog.Builder(activity).setTitle("Import audio voice")
                                    .setItems(labels, (dialog, which) -> start(activity, tree, documents[which], book))
                                    .setNegativeButton("Cancel", null).show();
                        }
                    });
                }
            } catch (IOException | RuntimeException error) {
                nativeImportFailed(book, "Could not find folder audio: " + FolderSync.message(error));
            }
        }, "Folio audio folder").start();
    }

    private static String findDirectory(FolderSync folder, Uri tree, String parent, String name) throws IOException {
        String found = null;
        try (Cursor cursor = folder.children(tree, parent)) {
            if (cursor.getCount() > 20000) throw new IOException("The sync folder holds too many files");
            while (cursor.moveToNext()) {
                if (name.equals(cursor.getString(1)) && Document.MIME_TYPE_DIR.equals(cursor.getString(2))) {
                    if (found != null) throw new IOException("Duplicate directory: " + name);
                    found = cursor.getString(0);
                }
            }
        }
        if (found == null) throw new IOException("Directory not found: " + name);
        return found;
    }

    private static void copy(Context app, Uri tree, String directory, String book) {
        File root = app.getFilesDir();
        File stage = new File(root, ".audio-import-" + UUID.randomUUID());
        try {
            if (!stage.mkdir()) throw new IOException("Cannot create the import directory");
            ContentResolver resolver = app.getContentResolver();
            Map<String, Uri> entries = list(new FolderSync(app), tree, directory);
            File index = new File(stage, "manifest.json");
            copyBounded(resolver, entries.get("manifest.json"), index, INDEX_LIMIT);
            byte[] bytes = new byte[(int) index.length()];
            try (java.io.DataInputStream input = new java.io.DataInputStream(new FileInputStream(index))) {
                input.readFully(bytes);
            }
            JSONArray chapters = new JSONObject(new String(bytes, StandardCharsets.UTF_8)).getJSONArray("chapters");
            long budget = TOTAL_LIMIT;
            for (int i = 0; i < chapters.length(); i++) {
                JSONArray parts = chapters.getJSONObject(i).getJSONArray("parts");
                for (int j = 0; j < parts.length(); j++) {
                    JSONObject part = parts.getJSONObject(j);
                    String name = part.getString("audio");
                    long size = part.getLong("size");
                    if (!name.matches("[a-zA-Z0-9][a-zA-Z0-9_.-]{0,120}\\.opus") || size <= 0
                            || size > PART_LIMIT || size > budget) throw new IOException("Invalid audio part");
                    File target = new File(stage, name);
                    if (target.exists()) throw new IOException("Duplicate audio file: " + name);
                    if (copyBounded(resolver, entries.get(name), target, size) != size) {
                        throw new IOException("File size mismatch for " + name);
                    }
                    budget -= size;
                }
            }
            nativeImport(root.getAbsolutePath(), book, stage.getAbsolutePath());
        } catch (Exception error) {
            nativeImportFailed(book, "Could not import audio: " + FolderSync.message(error));
        } finally {
            File[] leftovers = stage.listFiles();
            if (leftovers != null) for (File file : leftovers) file.delete();
            stage.delete();
        }
    }

    private static Map<String, Uri> list(FolderSync folder, Uri tree, String directory) throws IOException {
        Map<String, Uri> result = new HashMap<>();
        try (Cursor cursor = folder.children(tree, directory)) {
            if (cursor.getCount() > 4096) throw new IOException("Choose the voice folder containing manifest.json");
            while (cursor.moveToNext()) {
                if (Document.MIME_TYPE_DIR.equals(cursor.getString(2))) continue;
                String name = cursor.getString(1);
                if (name != null && (name.equals("manifest.json") || name.endsWith(".opus"))) {
                    Uri doc = DocumentsContract.buildDocumentUriUsingTree(tree, cursor.getString(0));
                    if (result.put(name, doc) != null) throw new IOException("Duplicate file: " + name);
                }
            }
        }
        return result;
    }

    private static long copyBounded(ContentResolver resolver, Uri uri, File file, long limit) throws IOException {
        if (uri == null) throw new IOException("Missing " + file.getName());
        try (InputStream in = resolver.openInputStream(uri); FileOutputStream out = new FileOutputStream(file)) {
            if (in == null) throw new IOException("Cannot read " + file.getName());
            byte[] buffer = new byte[64 * 1024];
            long bytes = 0;
            for (int read; (read = in.read(buffer)) != -1;) {
                bytes += read;
                if (bytes > limit) throw new IOException("File too large: " + file.getName());
                out.write(buffer, 0, read);
            }
            return bytes;
        }
    }

    private static native void nativeImport(String root, String book, String stage);
    private static native void nativeImportFailed(String book, String reason);
}
