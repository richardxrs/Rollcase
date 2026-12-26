# Rollcase for Mac

Browse your 35mm scans one roll at a time. Rollcase keeps your originals, notes and favorites on your Mac and works offline.

**[Download Rollcase for Apple silicon](https://github.com/richardxrs/Rollcase/releases/latest/download/Rollcase.zip)** · macOS 13 or later · [Build from source](#building-from-source)

![The canister carousel centered on Kodak Gold 200, with a film leader peeking out](docs/shelf.jpg)

## From roll to frame

Scroll through the canisters and the nearest roll snaps into place when you stop. Press **Enter** to pull out the film. The arrow keys advance one frame at a time, and **Escape** winds the film back in.

![Three numbered frames of neon signs and taxis at night on the Kodak Ektar 100 demo strip](docs/filmstrip.jpg)

Press **F** to favorite a shot. Open the contact sheet with **⌘K** to compare frames and export a numbered JPEG like this one.

![A contact sheet of 12 street and landscape photographs with frame 4 marked as a favorite](docs/contact-sheet.jpg)

*The previews use [Unsplash demo photographs](Resources/gallery.js) with fictional roll details. Select a photo credit in the viewer to visit the original on Unsplash.*

## Get started

Unzip `Rollcase.zip` and drag `Rollcase.app` to Applications. The [release build](https://github.com/richardxrs/Rollcase/releases/latest) is signed locally and has no Apple notarization.

Choose Import roll or press ⌘I. Click Browse stocks to see 31 canister illustrations or enter a custom film stock. Add the details you want and select scans. JPEG, PNG, WebP, TIFF and HEIC are supported. Natural filename order places frame 2 before frame 10. Complete imports appear on the shelf.

Press Enter to open a frame. Click an enlarged image to zoom and drag to pan. Use the … control on an imported roll to edit its name, film stock, camera, lens, location, date, development and notes.

- The library heart or ⌘L opens favorite frames within the visible rolls.
- Press ⌘F on the shelf to search and filter. Combine film stock, location and camera or search names and notes.
- Press ⌘D for the darkroom theme. The question mark or ⌘, opens settings, including sound and sample visibility. Close a sample roll before hiding the samples.

Mechanical sounds use short macOS effects, so they may vary by operating system version.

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
