# Rollcase

Browse 35mm scans one roll at a time. Rollcase is a standalone Mac app built with Rust, Metal and AppKit. Your photos stay on your Mac.

**[Download the latest release for Mac](https://github.com/richardxrs/Rollcase/releases/latest)** · Apple silicon · macOS 13 or later

Unzip the download and open **Rollcase Metal Preview.app**. The app is locally signed and has no Apple notarization, so macOS may block it on first launch.

**Getting started** — A fresh install of 2.0.1 opens on an empty shelf. Choose **Import your first roll** to add scans. If you used 2.0.0, your imported rolls and favorites stay in place. The example rolls disappear automatically.

**Upgrading from 1.0** — Keep your original app to browse your existing rolls. Version 2 uses a separate local library. It never searches for, migrates or syncs with your 1.0 library.

![The carousel centered on Kodak Gold 200 with a film leader extending to the right](docs/shelf.png)

## From roll to frame

Scroll or drag through the canisters. When you stop, the nearest roll settles into place. Press **Return** to pull out the film. Move along the strip with the arrow keys, click a frame to enlarge it, then click the photo to zoom and drag to pan. **Escape** backs out of the viewer and rewinds the strip.

![Kodak Ektar 100 filmstrip with numbered night scenes](docs/filmstrip.png)

| Shortcut | Action |
| --- | --- |
| ← / → | Step one roll or frame at a time |
| Return / Space | Open the selected roll, open a frame or toggle zoom |
| Esc | Close a panel, exit the viewer or rewind the roll |
| F | Toggle a favorite on the current frame |
| ⌘K | Compare the roll on a contact sheet and save a numbered JPEG |
| ⌘L | Show favorite frames from the visible rolls |
| ⌘F | Search names and notes or filter by stock, camera and location |
| ⌘I | Import a roll from the shelf |
| ⌘ Delete | Review deletion of the centered roll or open filmstrip |
| ⌘D | Toggle darkroom mode |
| ⌘, | Adjust mechanical sounds and darkroom mode |

![The canister carousel under the darkroom safelight](docs/darkroom.png)

The reference renders above and the [example contact sheet](docs/contact-sheet.jpg) use [credited Unsplash photos](Resources/samples.tsv) with fictional roll details. These pictures are only used for tests and screenshots. The Mac app ships without them. The mechanical effects use macOS sounds and can vary between OS versions.

## Delete a roll

Click the trash icon at the bottom right of the carousel, on a grid card, or in the filmstrip toolbar. You can also use **File → Delete Roll…** for the centered roll or the open filmstrip. Check the name and frame count, then choose **Delete roll** to confirm. **Cancel** or **Esc** returns to the same view.

Rollcase moves its copy of the roll into **Recently Removed** and clears its favorites. Your source files stay in place. Use **File → Show Recently Removed in Finder** to find the saved scans and roll metadata. To recover scans, import the numbered originals, skipping the preview and display JPEGs.

## Import and storage

Choose **Import roll**, pick one of 31 illustrated stocks or type a custom name. Select or drop JPEG, PNG, WebP, TIFF or HEIC/HEIF scans in the import window. Natural filename order puts frame 2 before frame 10. The **…** button on an imported strip opens its name, stock, camera, lens, location, date, development and notes.

Rollcase 2.0 uses `studio.rollcase.metalpreview` and stores its data in `~/Library/Application Support/Rollcase Metal Preview/`. Choose **Rollcase Metal Preview → Show Preview Library in Finder** to locate it.

- Imports copy original bytes and record the original filenames in each roll’s `Roll.json`. A roll appears on the shelf after all its scans have been prepared.
- Browsing uses previews up to 1,024 pixels. TIFF and HEIC/HEIF also get oriented display copies up to 5,200 pixels. The viewer requests up to 2,560 pixels normally and up to 5,200 when zoomed or in a large window.
- A local SQLite catalogue holds metadata, favorites and preferences.
- Quit the preview before backing up the entire folder. Keep independent backups of your originals. There is no cloud upload or automatic backup.

## Build and test

Use an Apple silicon Mac with Xcode Command Line Tools and a current stable Rust toolchain. The project uses the Rust standard library and macOS frameworks with no third-party crates. The Metal shaders are embedded and compile on the device.

~~~sh
bash test.sh
bash build.sh
~~~

The build creates `dist/Rollcase-2.0.1.zip`, verifies the signature after extraction and removes temporary app bundles. Nothing installs automatically.

For development, run `cargo run --locked --offline --release` from the repository root. The development executable shares the preview catalogue. Run one copy at a time.

The tests use temporary catalogues and reference scans in the source tree. The test script enables the `qa` feature for snapshot commands only. They cover navigation, timing, archive isolation, imports and removal, favorites, responsive layouts, texture loading and a synthetic 10,000-roll shelf. The snapshot check renders the same scene offscreen with Core Graphics and writes reference images and a JPEG export under `.build/reference/`. To exercise the Metal pipeline offscreen too, use a graphical session with access to a Metal device.

~~~sh
bash test.sh --gpu
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
~~~

## Implementation

- [AppKit integration](src/app.rs) owns the window, menus, native fields and input routing. The drawing loop pauses when the scene is idle.
- [Motion](src/motion.rs) separates continuous scrolling from arrow steps. The wheel settles after 125 ms of quiet and snaps over 185 ms. The leader opens over 990 ms. Rewind travel depends on the current frame and ends with a 690 ms retraction.
- [Rendering](src/render.rs) prepares nearby textures in the background and batches draws through [Metal](src/metal.rs) and [the shaders](src/quad.metal). The texture cache targets 56 MiB, with visible textures retained. Only one large scan decodes at a time.
- [Canister artwork](src/art.rs) projects the [stock labels](Resources/labels.txt) onto cylinders. [Audio](src/audio.rs) schedules the winding, rewind and step sounds.
- [Storage](src/archive.rs) stages imports and manages the preview catalogue. [Image I/O](src/bitmap.rs) handles orientation, decoding and export.

Frame rate and total memory use have yet to be benchmarked against 1.0.
