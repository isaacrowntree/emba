# Changelog

All notable changes to emba (library, CLI and app share one version: the root `Cargo.toml`'s
`[workspace.package]`). The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and emba
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html); before 1.0 any minor version may change
behaviour. Dates are when the version was cut; releases are tagged `v<version>`.

## [Unreleased]

### Added

- **Raw denoise**: `emba render --denoise rawnind` takes the noise out of a raw's sensor data before it's developed, with
  RawNIND's network (a 31 MB component), or `--denoise builtin` with LightCraft's block matching (no download).
  `--denoise-amount` leaves some of the grain in (brightness only), and `--detail` strengthens hair, lashes and cloth
  while leaving smooth skin alone.
- **Adobe Color**: `emba render --colour adobe-color` draws a Sony A7 V raw in Lightroom's default colour, from the
  Adobe profile files already on the computer.
- **Studio finish**: `emba render --glossy` (and `emba export --glossy`) gives a studio portrait a clean backdrop (creases, marks and cast shadows
  gone, the shade under the feet kept) and magazine light on the person, from the raw. Skin keeps the person's own
  depth and undertone; `--skin-from` takes them from well lit photos so a whole set matches. Every edge is measured
  against the photo, and the command says where to look when one isn't right. The skin is measured too: flat, matte, of
  one colour all over, or a face darker than the body is said.
- **Studio finish in Edit**: a choice beside the profiles (Looks). It's part of the photo's edit, so exports, Publish and
  Copy picture have it. The first look at a photo takes some seconds; after that its picture is kept.
- **Fingers, heels and laces cut out properly**: the studio finish looks at the outline a second time from close by, so
  gaps between fingers are open, and a clear heel or a loose lace stays. Skin a coloured floor lights is skin down to the
  fingertips, and an arm lying on white paper keeps its soft shade.
- **Even skin in the studio finish**: skin a coloured floor lights is lit as skin, without patches or bands; veins and marks
  are softened as a whole instead of left as shiny beads; and skin falls away into a dark floor without a pale line. Patches
  the photo doesn't have are now found by the edge check.
- **A hand that moved** before a coloured backdrop keeps the soft edge the photo has, with the backdrop seen between its
  fingers, instead of a hard, bumpy one with specks in it.
- **Shade under an arm or leg on a pale floor** is no longer taken for skin: where the edge check finds a scrap of it, the
  edge is held to the cut-out, and kept so only if it measures better.
- **A sash or ribbon** that one close look at the outline left out is whole, without a grey rim or a notch in it.
- The edge check also finds a broad piece lost since the first outline, and no longer takes a clean arm beside its own
  shade for a cut one.
- **Crop suggestions**: `emba suggest-studio` leaves the studio finish and a crop on each photo for you to look through: Y
  shows it (and stays on from photo to photo), Shift+Y applies it. It crops closer when the person is small in the frame,
  keeps the camera's shape and never cuts into them; a photo you've cropped keeps your crop.
- **Suggested edits** in a day's Show bar: only the photos with one waiting.
- **Exports of raws developed on the command line** work on up to three photos at once, as memory allows.
- **The studio finish works on the graphics card** for its longest steps, about twice as fast after the cut-outs; an export
  keeps its picture for the Edit view too, so it isn't made again there.

### Fixed

- **Sending to a main library with many photos** no longer gives up after two minutes while it looks through its drive;
  the Sync page says what it's waiting for.
- **Pairing with a Windows PC** no longer fails with "Socket is not connected": the PC's first answer can name only its
  IPv6 addresses, where Emba doesn't listen; it now waits for the IPv4 one.
- **The sun no longer burns to a hard white blot** in photos developed from their raw (exports, Publish, the Edit
  view): bright light rolls off as the camera drew it, and coloured club lights keep their colour.
- The full-screen view of an edited photo, and its zoom, show the picture that exports and Publish make, not the
  edit drawn over the camera's JPEG.

### Changed

- **Edit's sidebar**: Light and Colour come first, sliders take one line each, every section folds and remembers it, and
  Reset, Copy and Export stay in reach. Cropping shows only the crop's controls with Cancel and Done. Drag the edge to
  make it wider. In a small window the photo gets more of the room.
- **Suggested edits**: cropping or moving a slider while one is shown takes it with your change, as one step to undo; R
  starts from the suggested crop; and a crop of your own no longer makes a suggested finish out of date. A ring on the
  photo shows where to look.
- **Applying many suggestions** covers the selected photos, or the ones the filter shows, and never a reject.
- **Export and Publish** say when photos have a suggested edit not applied, and can apply them first.
- **The grid** is quieter: a suggested edit, edited and exported are small icons in the corner instead of words over faces.
- **A day's toolbar** keeps the filters and one main button; the rest is in View. The "day is done" card shows once, when
  the last photo is flagged.
- **Studio finish, truer skin**: the body keeps the texture and shape the camera drew (the airbrush is half what it was or less);
  eyes, brows and lips that came out a little soft are made crisper, as far as they are soft, with no skin sharpened.
- **Studio finish, nothing lost**: a sash or ribbon of a strong colour that the cut-out missed on a pale set is found and kept.
  The suggested crop of someone lying across an upright frame is the same shape on its side.
- **Quieter all round**: one line under the photo instead of three, nothing said twice; keys in tooltips instead of on every
  button; only the crop over the photo while cropping; menus highlight in grey, amber is kept for your picks and the main
  button; a culling suggestion is a ◆ everywhere; a day's cover keeps a portrait's head; the key hints stay at the foot of the grid.
- The shortcuts window starts with the keys of the screen you're on and no longer scrolls sideways; available updates are a
  dot beside Settings.
- The Publish sheet lists each of your watermarks with its own tick, as Export does, instead of one tick for all of
  them; Settings says a watermark is ticked to start with, not that it goes on everything.
<!-- names: history -->
- **The product is Emba** (it was called Shotseer until 2026-12-13; [ADR 0034](docs/adr/0034-renamed-emba.md)).
  Every name follows: the app, the `emba` CLI, `emba://` links, `EMBA_*` variables, the bundle id
  `com.isaacrowntree.emba`, the install id `EmbaApp`, Emba's XMP namespace (`https://isaacrowntree.com/emba/ns/1.0/`),
  the website (isaacrowntree.com/emba/) and the repository. Nothing is lost on the way, from either old name: the
  first start moves this computer's settings, catalogs, components, caches, logs, keychain sign-ins and phone
  pairing to the new name, and each library's `.shotseer` or `.siftshot` folder becomes `.emba` when it's first
  opened, its sidecars' Shotseer and Siftshot properties moved to the new namespace and every other byte left as it
  was (`emba migrate-name --dry-run` shows it). Phones pair again at the phone library's new address.
- The product was called Shotseer from 2026-12-05 (it was called Siftshot until 2026-12-05: an App Store app already
  had the name; [ADR 0031](docs/adr/0031-renamed-shotseer.md)).
<!-- /names -->
- **Emba's new look, "Coal"**: a lump of charcoal with its cracks glowing from within, what's still alight after
  the shoot. The app icon, menu bar and tray icons, installer art and website are new, the wordmark is set in
  Bricolage Grotesque, and the accent (your picks, focus and the one primary action) is the coal's amber instead of
  ultraviolet, meeting WCAG 2.2 AA in both themes. The "one copy only" orange moved a little redder to stay apart
  from it.
- Looks are a list, as Lightroom Classic's Presets: nothing shows a look until it's clicked.
- **Settings is a preferences window.** Categories in a sidebar with icons (General, Library & import, Lightroom
  Classic, Develop & export, Watermarks, Culling, People, Tethering, Phone, Sync, Map, Storage, Updates & components,
  Advanced; along the top in a small window or at large text sizes), one at a time in grouped rows with a short help
  line each; arrow keys move between them, a search box keeps the categories that have a word and marks it, and the
  last one shown opens again. The tether bar, the phone badge and People open Settings at their own category.
- Tethering's FTP server is now [libunftp](https://github.com/bolcom/libunftp) instead of emba's own: passive only,
  a lockout after repeated wrong passwords, and nothing can be downloaded back.
- **Generated plumbing.** The app's commands and events are typed end to end: tauri-specta writes them, with every
  type they carry, into the frontend (replacing ts-rs and the hand-written `invoke`/`listen` calls), so a renamed
  command, argument or event payload fails the build instead of the app. Segments carry their folder name from
  Rust. The CLI's man pages, shell completions (bash, zsh, fish, PowerShell) and a [command line
  reference](site/cli.html) for the website are generated from its clap definitions.
  ([ADR 0009](docs/adr/0009-tauri-specta-for-commands-and-events.md))

### Added

- **Sync brings everything.** Sending to the main library now also carries undo steps, waiting suggestions,
  collections, camera clocks, tool links, the import history (an old card doesn't bring back photos you deleted),
  watermarks, lens profiles, looks, preferences and which gallery photo each photo became. The main library keeps
  what it already chose for itself. Update both computers: an older main library can't take the new part.
- **`emba setup export` and `emba setup import`**: moving a library to another computer takes along what Emba keeps
  outside it: which gallery photo each photo became, watermarks with their pictures, lens profiles, looks and
  preferences. Never passwords, sign-ins, pairings or folders.
- **HDR and NR sets as one photo.** The Sony A7 V's Shooting for HDR and NR Shooting sets (4–16 raws at 30 fps) are
  found from the camera's maker note and shown as one tile ("HDR ×4", "NR ×4") that never opens into frames.
  Emba merges them itself on the sensor data, no Imaging Edge needed: frames lined up per tile to a fraction of a
  pixel; NR sets merged as Google's HDR+ does (per frequency, against a noise model fitted from the frames, so moving
  parts leave no ghost and keep the noise reduction elsewhere: about half the noise of one frame from four); HDR sets
  take what the normal exposure clipped from the darker frames and roll it into the picture. Edit's Merge section:
  Highlights, Shadows and Ghosting for HDR, Smoothness and Ghosting for NR; exports and Publish use the merge.
- **Vignette** (Edit › Effects): Lightroom's Post-Crop Vignetting in Highlight Priority (Amount, Midpoint, Roundness,
  Feather, Highlights) with Lightroom's shape at its defaults, read from and written to Lightroom's sidecars.
- Brackets that hold the exposure compensation and step shutter and ISO instead are brackets, not bursts.
- **Third-party notices.** `THIRD_PARTY_NOTICES.md` (shipped with the app) and the website's licences page list
  every crate, package and component emba is built from or downloads, with their licences; `cargo xtask check`
  and CI keep them current and enforce the licence policy with cargo-deny.
- **Lightroom Classic's keyboard shortcuts.** Star ratings (0–5), colour labels (6–9), Shift+P/X/U and Shift+number
  to flag or rate and move on (or Caps Lock, as in Lightroom), backtick, Ctrl/⌘+↑/↓, Z zoom, \ before, Ctrl/⌘+Shift+C/V
  copy and paste develop settings, Ctrl/⌘+Shift+E export, Ctrl/⌘+Z undo, Tab, F. Ctrl/⌘+/ lists them all; so does
  the website's shortcuts page. All from one table in the app.
- **Star ratings and colour labels**, stored with the library like flags, shown on tiles and in the loupe (a ★ filter
  in the day view), carried by sync and folder renames, and written to Lightroom's sidecars (`xmp:Rating`,
  `xmp:Label`) by the same never-clobber rules as flags.
- **Segments.** A day can hold numbered sub-folders (`01 Ceremony`, `02`, `03 Reception - Town Hall`). While tethered,
  Space (or Ctrl/⌘+Shift+T, as in Lightroom) starts the next one without a dialog; name it and add a place in the
  tether bar, or later from the day view. Renaming keeps flags, edits, the AI index and Lightroom in step.
  `emba segment list|rename`. Suggested by Federico.
- **Tethered shooting.** Receive shots from the camera's own FTP transfer (Wi-Fi, LAN or USB) and file them like a
  card import as you shoot; the open day refreshes live. `emba tether`, or Settings → "Receive shots from the
  camera". No camera control: the camera stays in charge.
- **Tethered shooting over USB** (Windows, macOS): any camera plugged in is watched through the system's own
  camera stack (Windows Portable Devices, ImageCaptureCore; no driver swaps) and each new file it reports is filed
  through the same importer as FTP, segments included. On by default alongside FTP (Settings → "Also receive from
  a camera plugged in over USB", `emba tether --no-usb`). Nikon Z bodies in MTP/PTP mode are the likely
  first fit; Sony, Canon and Fujifilm may report shots only to their own software (docs/research/tethering.md).
- **Lightroom Classic interop.** Flags and basic edits are written into the XMP sidecars Lightroom reads
  (`xmpDM:pick`, `crs:`), merged byte-for-byte with anything Lightroom wrote. `emba xmp <dir> --dry-run`.
  ([ADR 0005](docs/adr/0005-lightroom-via-xmp-sidecars.md))
- **Closed eyes and soft faces** in culling (Windows/Linux): YuNet + MediaPipe Face Mesh on ONNX Runtime, as a
  6 MB "Face models" component. Burst picks favour sharp faces with open eyes.
  ([ADR 0006](docs/adr/0006-face-checks-in-culling.md))
- **Sensor dust detection.** `emba dust` stacks a camera body's photos over smooth areas, in sensor
  coordinates, and lists the specks it finds. ([ADR 0007](docs/adr/0007-sensor-dust-from-the-stack.md))

## [0.1.5] - 2026-11-21

### Added

- Sync between a main library and travel computers: SPAKE2 pairing over a 6-digit code, every request and answer
  signed, staged and verified receiving; free the travel copies, keep the last 30 days, or keep everything.
- Video player: native playback with range requests, or a live preview stream (Quick Sync / VideoToolbox) for
  clips the webview can't play (Sony 10-bit 4:2:2 HEVC).

### Changed

- macOS: signed builds keep their privacy permissions across updates; the bundled CLI and the AI work on any Mac.
- Ten review rounds of hardening across import, decoders, components, sync and the app.

## [0.1.4] - 2026-11-21

The first builds, 0.1.0 (2026-11-20) to 0.1.4, together.

### Added

- Idempotent card import into shot-date folders: content dedupe, verify, resume, RAW+JPEG rules, backup mirror,
  multi-card, video event folders, eject.
- Desktop app (Tauri 2 + Svelte 5): import view, library, loupe and filmstrip, GPU develop (crop, straighten,
  light, colour) with JPEG export, culling (bursts, blur, misfires, suggested picks), local AI search, tags and a
  taste model (SigLIP 2: ONNX Runtime on Windows/Linux, MLX on Apple Silicon).
- "Old imports": merge old camera dumps into the library while keeping a Lightroom Classic catalog pointing at
  every file that moves; exports re-organised by shoot.
- Velopack installer and self-update; heavy dependencies (ffmpeg, AI runtime, model) downloaded at their latest
  versions and checked against published SHA-256.

[Unreleased]: https://github.com/isaacrowntree/emba/compare/v0.1.5...HEAD
[0.1.5]: https://github.com/isaacrowntree/emba/releases/tag/v0.1.5
[0.1.4]: https://github.com/isaacrowntree/emba/releases/tag/v0.1.4
