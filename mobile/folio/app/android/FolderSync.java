package ch.robitzs.rats.reader;

import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ProviderInfo;
import android.database.ContentObserver;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.os.SystemClock;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.Locale;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/**
 * Storage Access Framework I/O for the sync folder: lists the EPUB files and the
 * positions file in a folder tree the user picked, copies books into
 * files/books and writes the positions file. What to fetch and how positions
 * merge is decided in Rust (rust/src/sync.rs). Every method blocks: call them on
 * a background thread.
 */
final class FolderSync {
    static final String POSITIONS_FILE = "folio-positions.json";
    private static final int MAX_DEPTH = 8;
    private static final int MAX_ENTRIES = 20000;
    private static final int MAX_POSITIONS_BYTES = 4 << 20;
    /** How long a storage app may take to load a folder (it may fetch it from a server). */
    private static final long LOADING_TIMEOUT_MS = 15000;
    private static final long LOADING_POLL_MS = 2000;
    private static final String[] PROJECTION = {
        Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE,
        Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED,
    };

    private final Context context;

    FolderSync(Context context) {
        this.context = context.getApplicationContext();
    }

    private ContentResolver resolver() {
        return context.getContentResolver();
    }

    /**
     * Keeps access to the picked tree across restarts and returns a name for it:
     * the folder's, and the storage app's when known ("Books · Nextcloud").
     */
    String adopt(Uri tree, int grantFlags) {
        int modes = grantFlags & (Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
        resolver().takePersistableUriPermission(tree, modes == 0 ? Intent.FLAG_GRANT_READ_URI_PERMISSION : modes);
        String folder = null;
        Uri root = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree));
        try (Cursor cursor = resolver().query(root, new String[] {Document.COLUMN_DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst() && !cursor.isNull(0)) folder = cursor.getString(0);
        } catch (RuntimeException ignored) {
            // Named after the storage app alone.
        }
        String app = null;
        try {
            PackageManager packages = context.getPackageManager();
            ProviderInfo provider = packages.resolveContentProvider(tree.getAuthority(), 0);
            if (provider != null) app = packages.getApplicationLabel(provider.applicationInfo).toString();
        } catch (RuntimeException ignored) {
            // Named after the folder alone.
        }
        if (folder == null || folder.isEmpty()) return app != null ? app : "Sync folder";
        return app != null && !app.equals(folder) ? folder + " · " + app : folder;
    }

    /** Gives up access to the tree. */
    void forget(Uri tree) {
        try {
            resolver().releasePersistableUriPermission(tree,
                    Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
        } catch (SecurityException ignored) {
            // Already gone.
        }
    }

    /** Lists the tree, as JSON for Rust's {@code sync::Listing}. */
    String list(Uri tree) {
        try {
            JSONArray books = new JSONArray();
            JSONObject positions = null;
            ArrayDeque<String[]> folders = new ArrayDeque<>();
            // Document ID, path inside the tree ("" at the top), depth.
            folders.add(new String[] {DocumentsContract.getTreeDocumentId(tree), "", "0"});
            int seen = 0;
            while (!folders.isEmpty()) {
                String[] folder = folders.poll();
                int depth = Integer.parseInt(folder[2]);
                try (Cursor cursor = children(tree, folder[0])) {
                    while (cursor.moveToNext()) {
                        if (++seen > MAX_ENTRIES) throw new IOException("the folder holds too many files");
                        String id = cursor.getString(0);
                        String name = cursor.isNull(1) ? "" : cursor.getString(1);
                        String mime = cursor.isNull(2) ? "" : cursor.getString(2);
                        if (id == null || name.isEmpty() || name.contains("/")) continue;
                        String path = folder[1].isEmpty() ? name : folder[1] + "/" + name;
                        if (Document.MIME_TYPE_DIR.equals(mime)) {
                            if (!name.startsWith(".") && depth + 1 < MAX_DEPTH) {
                                folders.add(new String[] {id, path, Integer.toString(depth + 1)});
                            }
                        } else if (depth == 0 && name.equals(POSITIONS_FILE)) {
                            positions = new JSONObject().put("document", id).put("text", readText(tree, id));
                        } else if (isEpub(name, mime)) {
                            books.put(new JSONObject()
                                    .put("path", path)
                                    .put("document", id)
                                    .put("size", cursor.isNull(3) ? 0 : Math.max(0, cursor.getLong(3)))
                                    .put("modified", cursor.isNull(4) ? 0 : cursor.getLong(4)));
                        }
                    }
                }
            }
            JSONObject listing = new JSONObject().put("books", books);
            if (positions != null) listing.put("positions", positions);
            return listing.toString();
        } catch (IOException | JSONException | RuntimeException error) {
            android.util.Log.w("folio", "sync listing failed", error);
            return failure(error);
        }
    }

    private static boolean isEpub(String name, String mime) {
        return name.toLowerCase(Locale.ROOT).endsWith(".epub") || "application/epub+zip".equals(mime);
    }

    /**
     * A folder's children. Storage apps that fetch from a server first answer
     * "loading" and notify the cursor when the rest has arrived; ask again then.
     */
    private Cursor children(Uri tree, String folder) throws IOException {
        Uri uri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, folder);
        long deadline = SystemClock.uptimeMillis() + LOADING_TIMEOUT_MS;
        while (true) {
            Cursor cursor = resolver().query(uri, PROJECTION, null, null, null);
            // A storage app that cannot reach its server may answer nothing, or an
            // empty folder; only an answer counts, and nothing is ever deleted for it.
            if (cursor == null) throw new IOException("cannot read the folder; it may have moved, or its storage app is offline");
            Bundle extras = cursor.getExtras();
            String error = extras != null ? extras.getString(DocumentsContract.EXTRA_ERROR) : null;
            if (error != null) {
                cursor.close();
                throw new IOException(error);
            }
            if (extras == null || !extras.getBoolean(DocumentsContract.EXTRA_LOADING, false)) return cursor;
            long left = deadline - SystemClock.uptimeMillis();
            if (left <= 0) {
                cursor.close();
                throw new IOException("the storage app is still loading the folder");
            }
            CountDownLatch changed = new CountDownLatch(1);
            ContentObserver observer = new ContentObserver(null) {
                @Override public void onChange(boolean selfChange) {
                    changed.countDown();
                }
            };
            cursor.registerContentObserver(observer);
            try {
                changed.await(Math.min(left, LOADING_POLL_MS), TimeUnit.MILLISECONDS);
            } catch (InterruptedException interrupted) {
                Thread.currentThread().interrupt();
                throw new IOException("interrupted");
            } finally {
                cursor.unregisterContentObserver(observer);
                cursor.close();
            }
        }
    }

    private String readText(Uri tree, String document) throws IOException {
        Uri uri = DocumentsContract.buildDocumentUriUsingTree(tree, document);
        try (InputStream input = resolver().openInputStream(uri)) {
            if (input == null) throw new IOException("cannot open " + POSITIONS_FILE);
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buffer = new byte[16 * 1024];
            for (int read; (read = input.read(buffer)) != -1; ) {
                if (bytes.size() + read > MAX_POSITIONS_BYTES) throw new IOException(POSITIONS_FILE + " is too large");
                bytes.write(buffer, 0, read);
            }
            return new String(bytes.toByteArray(), StandardCharsets.UTF_8);
        }
    }

    /**
     * Carries out Rust's {@code sync::Plan}: copies books into {@code books} and
     * writes the positions file. Returns JSON for {@code sync::Applied}.
     */
    String apply(Uri tree, String planJson, File books, java.util.function.Consumer<String> progress) {
        JSONObject applied = new JSONObject();
        try {
            JSONObject plan = new JSONObject(planJson);
            JSONArray downloads = plan.optJSONArray("downloads");
            JSONArray fetched = new JSONArray();
            if (!books.isDirectory() && !books.mkdirs()) throw new IOException("cannot create the books folder");
            for (int index = 0; downloads != null && index < downloads.length(); index++) {
                JSONObject download = downloads.getJSONObject(index);
                String local = download.getString("local");
                JSONObject outcome = new JSONObject().put("local", local);
                try {
                    fetch(tree, download.getString("document"), books, local);
                    outcome.put("ok", true);
                } catch (IOException | RuntimeException error) {
                    android.util.Log.w("folio", "sync copy failed: " + local, error);
                    outcome.put("ok", false).put("error", message(error));
                }
                fetched.put(outcome);
                if (progress != null) {
                    progress.accept(new JSONObject().put("done", index + 1).put("total", downloads.length()).toString());
                }
            }
            applied.put("downloads", fetched);
            JSONObject positions = plan.optJSONObject("positions");
            if (positions != null) {
                try {
                    writePositions(tree, positions);
                    applied.put("positions_written", true);
                } catch (IOException | RuntimeException error) {
                    android.util.Log.w("folio", "sync positions failed", error);
                    applied.put("positions_written", false).put("positions_error", message(error));
                }
            }
            return applied.toString();
        } catch (IOException | JSONException error) {
            return failure(error);
        }
    }

    /** Copies a document to books/local through a partial file, so a failed copy leaves the old one. */
    private void fetch(Uri tree, String document, File books, String local) throws IOException {
        if (!isSafeName(local)) throw new IOException("unsafe file name");
        File target = new File(books, local);
        File partial = new File(books, local + ".partial");
        Uri uri = DocumentsContract.buildDocumentUriUsingTree(tree, document);
        try (InputStream input = resolver().openInputStream(uri);
             OutputStream output = new FileOutputStream(partial)) {
            if (input == null) throw new IOException("cannot open the book");
            byte[] buffer = new byte[64 * 1024];
            for (int read; (read = input.read(buffer)) != -1; ) output.write(buffer, 0, read);
        } catch (IOException | RuntimeException error) {
            partial.delete();
            throw error;
        }
        if (!partial.renameTo(target)) {
            partial.delete();
            throw new IOException("cannot store the book");
        }
    }

    /** Names Rust chose for books/: one plain file name ending in .epub. */
    static boolean isSafeName(String name) {
        return name.length() > ".epub".length() && !name.startsWith(".") && !name.contains("/")
                && !name.contains("\0") && name.toLowerCase(Locale.ROOT).endsWith(".epub");
    }

    private void writePositions(Uri tree, JSONObject positions) throws IOException, JSONException {
        String document = positions.optString("document", "");
        byte[] text = positions.getString("text").getBytes(StandardCharsets.UTF_8);
        int previous = positions.optInt("previous_length", 0);
        Uri uri;
        if (document.isEmpty()) {
            Uri root = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree));
            uri = DocumentsContract.createDocument(resolver(), root, "application/json", POSITIONS_FILE);
            if (uri == null) throw new IOException("cannot create " + POSITIONS_FILE);
        } else {
            uri = DocumentsContract.buildDocumentUriUsingTree(tree, document);
        }
        // Some storage apps do not truncate, even when asked to: a shorter text is
        // padded with spaces (valid trailing JSON whitespace) to the old length.
        byte[] bytes = text;
        if (text.length < previous) {
            bytes = Arrays.copyOf(text, previous);
            Arrays.fill(bytes, text.length, previous, (byte) ' ');
        }
        try (OutputStream output = openTruncating(uri)) {
            output.write(bytes);
        }
    }

    private OutputStream openTruncating(Uri uri) throws IOException {
        OutputStream output;
        try {
            output = resolver().openOutputStream(uri, "wt");
        } catch (IOException | IllegalArgumentException | UnsupportedOperationException unsupported) {
            output = resolver().openOutputStream(uri, "w");
        }
        if (output == null) throw new IOException("cannot write " + POSITIONS_FILE);
        return output;
    }

    static String message(Throwable error) {
        String message = error.getMessage();
        return message != null && !message.isEmpty() ? message : error.getClass().getSimpleName();
    }

    private static String failure(Throwable error) {
        try {
            return new JSONObject().put("error", message(error)).toString();
        } catch (JSONException impossible) {
            return "{\"error\":\"failed\"}";
        }
    }
}
