package ch.robitzs.rats.reader;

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
import java.util.UUID;

/** Copies one selected voice directory. Rust validates the edition, text and hashes before publication. */
final class AudioPackImport {
    private static final long INDEX_LIMIT = 16L * 1024 * 1024;
    private static final long PART_LIMIT = 32L * 1024 * 1024;
    private static final long TOTAL_LIMIT = 1024L * 1024 * 1024;

    private AudioPackImport() {}

    static void start(Context context, Uri tree, String book) {
        Context app = context.getApplicationContext();
        new Thread(() -> copy(app, tree, book), "Folio audio import").start();
    }

    private static void copy(Context app, Uri tree, String book) {
        File root = app.getFilesDir();
        File stage = new File(root, ".audio-import-" + UUID.randomUUID());
        try {
            if (!stage.mkdir()) throw new IOException("Cannot create the import directory");
            ContentResolver resolver = app.getContentResolver();
            Map<String, Uri> entries = list(resolver, tree);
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
            nativeImportFailed("Could not import audio: " + error.getMessage());
        } finally {
            File[] leftovers = stage.listFiles();
            if (leftovers != null) for (File file : leftovers) file.delete();
            stage.delete();
        }
    }

    private static Map<String, Uri> list(ContentResolver resolver, Uri tree) throws IOException {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree));
        String[] columns = { Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE };
        Map<String, Uri> result = new HashMap<>();
        try (Cursor cursor = resolver.query(children, columns, null, null, null)) {
            if (cursor == null) throw new IOException("Cannot read the selected directory");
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
    private static native void nativeImportFailed(String reason);
}
