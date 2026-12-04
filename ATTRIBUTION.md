# Attribution

Every asset bundled with or committed to ADD Audio is listed here with its author, source and
license. `cargo xtask assets` fails CI when a tracked asset file has no row.

**Rule:** no Avid, Pro Tools, Adobe or other proprietary icons, images, sounds or presets — ever.
Assets must be original, public domain (CC0) or permissively licensed. See `AGENTS.md`.

## Icons

All UI icons (tools, transport, track buttons) are drawn procedurally in
`crates/ui-egui/src/icons.rs` by the SoundCraft contributors (MIT OR Apache-2.0). No UI icon image
files are used. The app icon (`assets/app-icon/`, the ADD brand mark with the AUDIO label, by
ADD Individual Solutions Ltd; see `assets/app-icon/README.md`) is listed under Files below. It
replaces SoundCraft's nightingale icon, which is not part of this fork.

## Audio

The demo session's audio (drums, bass, pad) and its MIDI parts are synthesised in code in
`crates/engine/src/demo.rs` by the SoundCraft contributors (MIT OR Apache-2.0). No sample files
are bundled.

## Fonts

ADD Audio bundles no font files. It uses the default fonts shipped inside the `egui` crate
(Ubuntu-Light: Ubuntu Font Licence 1.0; Hack: MIT; Noto Emoji: OFL-1.1; emoji-icon-font: MIT)
and, at runtime, the operating system's own UI fonts when available (never redistributed).
The app icon's letters are outlines of glyphs from Fraunces ExtraBold (Copyright 2020 The
Fraunces Project Authors, github.com/undercasetype/Fraunces, SIL OFL 1.1, which allows glyphs in
logos and icons); no font file is embedded.

## Bundled egui font icons

These dependency fonts are embedded by the pinned egui font definitions; no font file is added
here. The subset uses default_fonts; the parent face uses monochrome_emoji_fonts.

| Asset | Author | Source | Licence |
|---|---|---|---|
| `epaint_default_fonts/fonts/egui-icons.ttf` | John Slegers (emoji-icon-font) | https://github.com/storytold/egui/blob/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts/egui-icons.txt; original https://github.com/jslegers/emoji-icon-font | MIT (complete copyright and permission text in NOTICE) |
| `epaint_default_fonts/fonts/emoji-icon-font.ttf` | John Slegers | https://github.com/storytold/egui/blob/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts/emoji-icon-font-mit-license.txt; original https://github.com/jslegers/emoji-icon-font | MIT (complete copyright and permission text in NOTICE) |

## Files

| Path | Author | Source | License |
|---|---|---|---|
| `assets/app-icon/add-audio.svg` | ADD Individual Solutions Ltd | original work: the ADD brand mark (navy tile, white "ADD", gold bar) with the AUDIO label, letters drawn from Fraunces ExtraBold outlines (SIL OFL 1.1, allows glyphs in logos and icons; no font bundled). The ADD name and mark are ADD Individual Solutions Ltd's | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-small.svg` | ADD Individual Solutions Ltd | original work: the same ADD brand mark without a label, for 16–24 px | MIT OR Apache-2.0 |
| `packaging/macos/dmg/` (all files) | @XusBadia, ADD Individual Solutions Ltd | original (macOS DMG window background and layout; the background shows the app icon `add-audio.svg`, linked, not copied; see `packaging/macos/dmg/README.md`) | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-1024.png` | ADD Individual Solutions Ltd | rendered from `add-audio.svg` by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-macos-512.png` | ADD Individual Solutions Ltd | rendered from `add-audio.svg` by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio.icns` | ADD Individual Solutions Ltd | rendered from `add-audio.svg` and `add-audio-small.svg` by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio.ico` | ADD Individual Solutions Ltd | rendered from `add-audio.svg` and `add-audio-small.svg` by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/` | ADD Individual Solutions Ltd | rendered from `add-audio.svg` and `add-audio-small.svg` by `packaging/icons.sh` (16–512 px PNGs, the scalable SVG, and the Nightly 256 px PNG) | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-nightly.png` | ADD Individual Solutions Ltd | the same artwork with the tile fill `#0504AA` changed to `#02015C`, rendered by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-nightly-macos-512.png` | ADD Individual Solutions Ltd | the same artwork with the tile fill `#0504AA` changed to `#02015C`, rendered by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-nightly.icns` | ADD Individual Solutions Ltd | the same artwork with the tile fill `#0504AA` changed to `#02015C`, rendered by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `assets/app-icon/add-audio-nightly.ico` | ADD Individual Solutions Ltd | the same artwork with the tile fill `#0504AA` changed to `#02015C`, rendered by `packaging/icons.sh` | MIT OR Apache-2.0 |
| `docs/images/` | SoundCraft contributors | screenshots of the upstream app rendered from the synthesised demo session | MIT OR Apache-2.0 |
