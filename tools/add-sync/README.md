# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/soundcraft that ADD Audio was last taken from
(SoundCraft 0.20.1). The weekly sync reads it, renames the newer upstream changes the same way
and merges them, then moves it forward.

## Renames

| Upstream | ADD Audio |
|---|---|
| SoundCraft (display name) | ADD Audio |
| `soundcraft` (binaries, packages, folders, kebab ids, MCP server name) | `add-audio` |
| `soundcraft_` / `_soundcraft` (Rust crate names, snake ids, log targets — log-filter directives use `add_audio*`) | `add_audio_` / `_add_audio` (but the zsh completion file, named after the binary, is `_add-audio-cli`) |
| `SoundCraft<Name>`, `Soundcraft<Name>`, `…::SoundCraft` (identifiers, WiX ids such as `SoundcraftExe`) | `AddAudio<Name>`, `…::AddAudio` |
| `soundcraft<Name>` (camelCase) | `addAudio<Name>` |
| `SOUNDCRAFT_` (environment variables) | `ADD_AUDIO_` |
| Windows ProgIDs `SoundCraft.Session`, `SoundCraft.Audio`, `SoundCraft.Midi` | `AddAudio.Session`, `AddAudio.Audio`, `AddAudio.Midi` (a ProgID takes no space) |
| `ai.storyteller.soundcraft` (bundle, app and desktop id) | `com.addindividualsolutions.add-audio` |
| storytold/soundcraft (any case), getartcraft.com/apps/soundcraft | DanielPierre2023/add-audio |
| storytold/craft-libs (Cargo.toml, Cargo.lock) | DanielPierre2023/craft-libs, same revision |
| `CARGO_BIN_EXE_soundcraft…` | `CARGO_BIN_EXE_add-audio…` (Cargo keeps the dash) |
| `Programs\ArtCraft\SoundCraft`, MSI suite folder `ArtCraft` | `Programs\ADD\ADD Audio`, `ADD` |
| "ArtCraft Launcher" | "ADD Launcher" |
| Manufacturer / vendor / developer Learning Machines LLC | ADD Individual Solutions Ltd |
| track presets: `"format": "soundcraft-track-preset"` on save | `"add-audio-track-preset"` (loading accepts both; see below) |

"a ADD" in English text becomes "an ADD". The WiX UpgradeCode and the `AddAudioApp` /
`AddAudioCli` component GUIDs are ADD Audio's own and must never take upstream's values, so ADD
Audio installs beside SoundCraft. The display name has a space: quote it in shell scripts.

## Kept as upstream wrote them

Sessions, user files and the shared craft-libs crates depend on these:

- the session format itself: the `.scraft` extension and the MIME type
  `application/x-soundcraft-session` (macOS `Info.plist.in`, the Windows MSI, the Linux
  desktop/mime files and FreeBSD packaging all declare both), kept on purpose so sessions
  round-trip between both apps and double-click association keeps working for existing files.
  The session schema comes from `craft-scraft-format` in craft-libs, re-exported by
  `add-audio-model`;
- the track-preset format marker `soundcraft-track-preset`: new presets are written with
  `add-audio-track-preset`, and `track.load_preset` accepts both
  (`crates/engine/src/cmd/track_more.rs`; test
  `track_preset_with_the_upstream_format_marker_loads`), so presets saved by upstream keep
  loading. Upstream will not load this fork's marker;
- the synthetic test CLAP plugin ids `org.soundcraft.test.*` (`crates/clap-host/tests/fixture`),
  which are baked into test fixtures and state blobs;
- craft-libs identifiers and emitted text where there is no hook: the `craft_time::soundcraft`
  module, re-exported by `add-audio-time`; `craft-audio`'s names; `craft-scraft-format`'s
  too-large-to-save error, which says "more than SoundCraft opens" (the engine test asserts the
  library's wording);
- other storytold repositories: storytold/egui and storytold/winit (`[patch.crates-io]`, URLs
  unchanged at upstream's revisions), craft-contrib, and links to numbered upstream issues and
  pull requests;
- the ADD Launcher's on-disk layout: the `ArtCraftLauncher` directory literals in
  `apps/add-audio/src/profile_root.rs` and the Flatpak launcher path `xdg-data/ArtCraft/versions`
  (the launcher's own folder names, not this app's);
- authorship: "SoundCraft contributors" in ATTRIBUTION.md, the licences, NOTICE and
  `docs/contributors.md`; upstream's screenshots in `docs/images/` (names and links);
- `docs/feature-naming.md`'s historical note on the Harman "Soundcraft" audio brand, reworded to
  say it was upstream's naming concern.

## Not taken from upstream

- The ArtCraft brand: `docs/brand/` and the About window's Discord link ("Join us on Discord" and
  its catalog rows), and the Discord, getartcraft.com, SonarCloud and "Crafting Apps" parts of
  the README, docs and packaging metadata.
- The nightingale app icon: `assets/app-icon/` is the ADD mark with the AUDIO label
  (`add-audio.svg`, `add-audio-small.svg`), rendered by `packaging/icons.sh` (resvg; the Nightly
  variants are the same artwork on a deeper tile). The macOS DMG background and Finder layout
  (`packaging/macos/dmg/`) are regenerated from it.
- Upstream's workflows (`.github/workflows/*`), `.github/dependabot.yml`, the nightly-signing
  policy and Linux public key, their contract test (`packaging/nightly-release-tests.py`, and its
  line in `packaging/nightly-tests.py`), `docs/nightly-release-preparation.md` and
  `sonar-project.properties`. CI is `.github/workflows/build.yml`.
- LICENSE-MIT, NOTICE, README.md, AGENTS.md's "This repository" section, ATTRIBUTION.md's icon
  rows and `docs/releasing.md`'s first sections carry ADD's own text: merge upstream changes into
  them by hand.

## ADD's own additions

- A complete Romanian interface translation (`crates/ui-egui/locales/ro/`), wired as a third
  language beside English and Brazilian Portuguese (`crates/ui-egui/src/localization.rs`), with
  tests that hold its key set to the pt-BR catalog's.
- Self-update from this repository's releases, with the ADD icon, navy accent, developer and
  bundle id (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`); the Windows version resource's
  CompanyName and LegalCopyright (`apps/add-audio/build.rs`).
- About window links: "Source code" and "Report a problem" go to this repository only.
- The Windows MSI installs under the `ADD` suite folder with its own upgrade code and component
  GUIDs (`packaging/windows/add-audio.wxs`, `install-policy.json`).
