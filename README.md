# Rollcase for Mac

Rollcase is an offline 35mm film library for Apple silicon. It uses AppKit and an embedded WebKit view, with a Swift and SQLite archive.

## Get started

Download the Apple silicon build from [Releases](https://github.com/richardxrs/Rollcase/releases/latest), or build from source below. Unzip `Rollcase.zip` and drag `Rollcase.app` to Applications. This is an ad hoc signed local build without Apple notarization. Rollcase works offline. Optional sample credits open Unsplash in your browser.

Choose Import roll or press ⌘I. Click Browse stocks to see 31 canister illustrations or enter a custom film stock. Add the details you want and select scans. JPEG, PNG, WebP, TIFF and HEIC are supported. Natural filename order places frame 2 before frame 10. Complete imports appear on the shelf.

Scroll smoothly, or press the arrow keys for individual steps. Press Enter to open a roll or frame. Click an enlarged image to zoom and drag to pan. Press Escape to go back or rewind. Use the … control on an imported roll to edit its name, film stock, camera, lens, location, date, development and notes.

- Press F to mark the current frame as a favorite. The library heart or ⌘L opens favorite frames within the visible rolls.
- Press ⌘F on the shelf to search and filter. Combine film stock, location and camera or search names and notes.
- Press ⌘K inside a roll for the contact sheet. Click a frame to enlarge it. Save JPEG exports the numbered sheet.
- Press ⌘D for the darkroom theme. The question mark or ⌘, opens settings, including sound and sample visibility. Close a sample roll before hiding the samples.

The sample roll details are fictional. Their photographs are credited in the viewer and in Resources/gallery.js. Mechanical sounds use short macOS effects available on the host, so they may vary by operating system version.

## Your archive

Rollcase stores its database, original scans and previews in ~/Library/Application Support/Rollcase. Use Rollcase → Show Library in Finder to locate it. Keep the contents together. Quit the app before backing up or restoring that folder. Keep independent backups of your scans. There is no automatic cloud upload or backup.

While browsing, Rollcase uses local previews. The viewer opens originals for JPEG, PNG and WebP, and an orientation-corrected JPEG display copy of up to 5200 pixels for TIFF and HEIC. All imported originals are retained without re-encoding. Each roll folder contains Roll.json with original filenames. Removing a roll moves its files to Recently Removed. To bring scans back, import the numbered originals in that folder, omitting preview and display JPEGs.

The prototype in Firefox has its own database. Reimport the original scans into the Mac app if needed. The two versions do not sync.

## Building from source

Build on an Apple silicon Mac with the Xcode Command Line Tools. The deployment target is macOS 13. The build uses Swift, AppKit, WebKit, AVFoundation, Image I/O and SQLite from macOS. No package manager or web server is needed.

~~~sh
bash build.sh
~~~

The build creates a signed archive in dist/Rollcase.zip, checks the signature of a freshly extracted copy and cleans up the temporary app bundles. To install an update, quit the running app and replace the copy in Applications. The library lives outside the app bundle.

### Tests

Run the archive and scrolling tests with Node.js and the Xcode Command Line Tools installed.

~~~sh
bash test.sh
~~~

The optional WebKit smoke test needs a graphical session with access to macOS WebKit services.

~~~sh
bash test-web.sh
~~~

### Project layout

- main.swift creates the app window and menus.
- Archive.swift manages SQLite, original scans, previews and safe removal.
- Host.swift connects the WebKit interface to the archive, file dialogs and audio.
- Resources contains the interface and bundled demonstration photographs.
- Tests covers storage, carousel navigation, the filmstrip and the embedded web view.
