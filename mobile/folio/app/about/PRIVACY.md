# Folio privacy policy

Effective 21 November 2026

Folio is an EPUB reader for Android, including foldable phones. This policy explains what Folio does with your information. In short: Folio has no accounts, advertising, analytics or crash reporting, and it does not send your information to its developer. Every network exchange described below is optional: Folio contacts a library source or audio server that you added, or an address that such a source's catalog provides.

## What Folio does not do

- It does not create an account or ask for a name, email address or phone number.
- It does not show advertising or use analytics or tracking.
- It does not send crash reports or usage statistics to its developer.
- It does not sell your information or share it with advertisers, analytics providers or data brokers.
- It does not run a developer server that receives your library or reading activity.

## What Folio stores on your device

Folio keeps its data in Android's private storage for the app:

- EPUB files that you import or sync, and cover images that Folio makes from them.
- A library index named library.json with book titles and authors, the sources you added, your reading positions, bookmarks, titles and authors you edit, and your reading, display and audio settings.
- Audio manifests and audio parts that you import, download for offline listening, or cache while listening.
- The addresses and folder grants for the library sources and audio servers you choose.

This information is used only to show your library, reopen books where you left off, and play the audio you selected. Android backup is disabled for Folio. Android's device-to-device transfer tooling may still copy app data in some cases; if it does, it copies the same on-device data described here.

## Files and folders you choose

For your content, Folio reads only the files you select in Android's system file picker, the folder you grant for syncing, and the audio folder you import. It does not scan outside those choices and does not request a broad storage permission.

When you import a book, Folio copies the EPUB into its private storage. The original file stays where it was.

## A sync folder you choose

In Settings you can choose a folder through Android's Storage Access Framework. Folio copies the EPUB files it finds there into its private storage and writes a file named folio-positions.json into that folder. That file records, for each synced book, its path in the folder, the reading position, reading progress and the time it was updated. Folio does not write EPUB text or your notes into that file.

The storage app that provides the folder may keep it on a server, under that provider's terms and privacy policy. Folio itself does not send the folder's contents to its developer. Stopping use of a folder gives up Folio's access to it; files already in the folder stay there until you or the provider deletes them.

## Bookshelf and calibre servers you connect to

You can add a Bookshelf server or a calibre content server by entering its address. When Folio syncs that source, it requests its catalog and downloads the EPUBs the catalog lists into private storage. The first sync asks for confirmation before downloading 20 or more books or 64 MB or more.

With a Bookshelf server, Folio also exchanges reading positions so that the server's browser reader and Folio can continue where you left off. Folio reads the server's saved position and sends the server the book identifier, a reference to the place in the book and its chapter, and the server records the time. This is how Bookshelf's own synchronization works.

A calibre content server is normally used only to download books. If a calibre source offers a positions companion at its /folio path, Folio also reads positions from that companion and sends it newer local positions. Without that companion, calibre keeps its own reading positions and Folio does not read or send positions to calibre.

These requests begin at the source addresses you added. A catalog can link to another feed, and Folio follows the address the catalog provides. Folio does not send them to its developer. Folio sends no account, device identifier, library list or reading history beyond those requests. The server receives your IP address and ordinary request information. When you enter an address, plain http is allowed only on your tailnet or local network; other addresses must use https. A catalog's next-page links are followed as the catalog provides them. What the server operator does with the requests and positions is governed by that operator's terms.

## Speech and audio

Folio can read a book aloud. It includes no speech model and no narrator recordings.

While listening, Folio gives Android the current book title, chapter and any locally stored cover for its media controls. Android can show them on the lock screen, depending on your settings.

For the Android voice, Folio asks Android's text-to-speech engine for an installed English voice that does not require a network connection. It passes the sentence text to that engine on your device. If no such voice is installed, Folio does not read aloud until you install one in Android's text-to-speech settings. The engine may be supplied by Android, your device maker or another installed app, and it processes text according to its own terms and privacy policy. Folio does not send the text to its developer.

You can import an audio pack from a folder you choose. Imported audio stays in private storage and is not uploaded.

You can also connect an audio server by entering its address. To find and prepare audio, Folio sends that server the edition hash of the book, the voice identifier and the chapter or spine it needs. It does not send the EPUB file or its text. The server prepares audio from its own copy of the book and returns a manifest and audio parts, which Folio caches in private storage. The server receives your IP address and ordinary request information. If an audio server is offered beside a Bookshelf or calibre catalog you connected, Folio can look for it at the catalog's /folio/audio path when you ask it to find voices.

Audio that you download for offline listening stays in private storage until you remove that download, remove the app's data or uninstall Folio. Cached audio may also be removed when you remove that download.

## External links

Some pages, including the About pages and a book's own links, can open a web page or an email app. Folio hands those links to Android and does not load them in its own reader. The browser, email app or website that opens is governed by its own terms and privacy policy.

## Children

Folio does not collect information from anyone, including children.

## Keeping and deleting information

This version has no per-book removal control. Clearing Folio's app data in Android settings or uninstalling Folio deletes its private storage: imported and synced EPUBs, cover images, library.json, imported, downloaded and cached audio, source addresses, bookmarks and reading positions on the device. The original EPUB you picked stays where it was. The audio controls can remove downloaded audio for a voice without clearing everything else.

Clearing app data or uninstalling Folio does not delete the EPUB copies or folio-positions.json in a sync folder, data on a Bookshelf server, data held by a calibre positions companion, or audio held by an audio server. Those stay until you or the server operator deletes them. Positions already sent to a Bookshelf server or calibre positions companion stay on that server until its operator deletes them. Position files in a sync folder stay in the folder until you or the storage provider deletes them.

## Changes to this policy

If this policy changes, Folio will include the new version with a new effective date. The policy included in the app is the current one for that version of Folio.

## Contact

Questions about this policy: use the developer contact shown on Folio's app-store listing.
