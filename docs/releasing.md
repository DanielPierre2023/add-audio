# Releasing ADD Audio

ADD Audio has one workflow, `.github/workflows/build.yml`. On every push and pull request it runs
upstream's quality gate on Linux (`cargo xtask ci`) and builds the Windows x64 installer and
portable zip. On `main`, once both jobs pass, it publishes a GitHub Release tagged
`v<[workspace.package] version>` with the `.msi`, the portable `.zip` and `SHA256SUMS.txt` — if
that tag does not exist yet.

To ship a release: on a branch, bump the version with `cargo xtask version set <version>`, open a
pull request and merge it. The next run on `main` publishes the release. The files are not
code-signed, so Windows SmartScreen warns on first launch (**More info** → **Run anyway**); ADD
Launcher and the in-app updater verify every download against `SHA256SUMS.txt`.

User-facing names say **ADD Audio**. Files, binaries and ids stay lowercase
(`add-audio-<version>-<platform>-<arch>.<ext>`, `com.addindividualsolutions.add-audio`). The
fork's MSI is the same dual-scope package as upstream's, under the `ADD` suite folder
(per-user by default into `%LOCALAPPDATA%\Programs\ADD\ADD Audio`, per-machine into
`Program Files\ADD\ADD Audio`; see `packaging/windows/INSTALLATION.md`) with its own fixed
upgrade code, so it never upgrades or is upgraded by upstream's SoundCraft package.

## Local packaging

The packaging scripts for the other platforms stay in the repository and work locally, unsigned:

- **macOS:** `packaging/macos/package.sh` (or `--arch aarch64` for a quicker host-only build)
  builds `ADD Audio.app`, signs it ad-hoc and skips notarization without certificates, and puts
  it on a DMG whose Finder window comes from [`packaging/macos/dmg/`](../packaging/macos/dmg/README.md).
  The `Info.plist` declares the `.scraft` session type (MIME `application/x-soundcraft-session`,
  kept for compatibility with upstream) and lists WAV, AIFF/AIFC, FLAC, MP3 and MIDI under
  *Open With*.
- **Windows:** `dotnet tool install -g wix --version 5.0.2`, then
  `pwsh packaging/windows/package.ps1 -Arch x64`. Builds are statically linked
  (`+crt-static`), so neither the MSI nor the portable zip needs the Visual C++ redistributable.
  `apps/add-audio/build.rs` embeds the icon and VERSIONINFO; release packaging sets
  `ADD_AUDIO_REQUIRE_WINRES=1` so a missing resource compiler fails the build. ADD Audio becomes
  the default app for `.scraft` and is listed under *Open with* for `.wav`, `.aif`, `.aiff`,
  `.flac`, `.mp3`, `.mid` and `.midi`.
- **Linux:** install [nfpm](https://nfpm.goreleaser.com/), then `packaging/linux/package.sh`
  (or `--formats "deb tar"`). It stages one FHS tree and makes the AppImage, `.deb`, `.rpm` and
  `.tar.gz` from it, with desktop entry, MIME type, metainfo, hicolor icons, man pages and shell
  completions. `packaging/linux/flatpak-bundle.sh` repackages the tarball as a Flatpak bundle.
  Builds need the ALSA headers (`libasound2-dev` and `pkg-config` on Ubuntu) and **glibc ≥ 2.35**
  at runtime.
- **FreeBSD:** `packaging/freebsd/package.sh` stages a `/usr/local`-style tree as a `.tar.gz`.
  Builds need `alsa-lib`; at runtime `alsa-plugins-oss` routes ALSA to the OSS `sound(4)`
  devices, and without a device the player falls back to its silent clock.
- **Web:** `packaging/web/package.sh` runs `trunk build --release` in `apps/add-audio-web` and
  zips the static site with sample `_headers` and `.htaccess` files and the hosting guide (see
  [`packaging/web/README.md`](../packaging/web/README.md)). Browsers start audio only after a
  user gesture, and the web build has no recording.

ADD Audio plays and records through [cpal](https://github.com/RustAudio/cpal): CoreAudio on
macOS, WASAPI on Windows, ALSA on Linux and FreeBSD (PulseAudio and PipeWire through their ALSA
plugins), and WebAudio in the browser.

## Icons

`assets/app-icon/add-audio.svg` is the canonical icon: the ADD brand mark with the app's label
(see [`assets/app-icon/README.md`](../assets/app-icon/README.md)). `packaging/icons.sh`
regenerates the 1024 px PNG, the macOS 512 px window icon, the `.icns`, the `.ico` (packed by
`cargo xtask ico`) and the hicolor PNGs from it, for the release and nightly identities. It needs
`resvg`, plus `iconutil` on macOS (elsewhere a Python fallback writes the `.icns`). The outputs
are committed, so packaging never needs those tools. `apps/add-audio/src/main.rs` sets the
runtime window/Dock/taskbar icon from them.

## Upstream: releasing SoundCraft

The rest of this page summarizes SoundCraft's release process upstream, whose workflows, signing
secrets and Nightly channel are not part of this fork (see `tools/add-sync/README.md`). It is
kept for a later sync.

1. On a branch, bump the version with `cargo xtask version set 0.2.0`, then open and merge a pull
   request into `main` (the one source of truth is `[workspace.package] version`; the app shows
   it in `--version` and *About*).
2. Merge `main` into `release` and push. Upstream's `release.yml` builds signed installers for
   macOS (universal `.dmg` + CLI zip, Developer ID + notarization), Windows (x64, x86 and arm64
   `.msi` + portable `.zip`, Azure Trusted Signing), Linux (x86_64 and aarch64 `.AppImage` with
   `.zsync`, `.flatpak`, `.deb`, `.rpm`, `.tar.gz`; riscv64 `.tar.gz`), FreeBSD (x86_64
   `.tar.gz`, built in a FreeBSD 14.3 VM) and the web (static-site zip).
3. The run drafts a GitHub Release `SoundCraft v<version>` with `SHA256SUMS.txt`; a maintainer
   reviews and publishes it, which creates the `v<version>` tag.

Signing secrets live in the upstream repository's `release` environment, restricted to the
`release` branch; a missing secret leaves that platform's artifacts unsigned with a `::warning::`.
Upstream's `packaging-lint.yml` lints `packaging/` (actionlint, shellcheck, a PowerShell parse,
xmllint, `desktop-file-validate`, `appstreamcli validate`).

### Upstream: the Nightly channel

Upstream also has a **Nightly** channel: a build channel (`ADD_AUDIO_BUILD_CHANNEL=nightly-v1`)
with its own version line, identity, icon and data profile, packaged by the `nightly*` scripts
under `packaging/` and qualified by the synthetic suites `packaging/nightly-tests.py` and
`packaging/nightly-checks.sh` (which run without an app build and are kept green in this fork).
Its producer and signer workflows, signing policy and activation steps are upstream's
(storytold/soundcraft) and are not part of this fork.
