<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/com.addindividualsolutions.add-audio.png" width="128" height="128" alt="ADD Audio icon: the ADD mark with the AUDIO label">
</p>

<h1 align="center">ADD Audio</h1>

<p align="center">
  <b>Recording, editing and mixing audio; an open-source, modern digital audio workstation (DAW), built in pure Rust.</b>
</p>

<p align="center">
  A complete digital audio workstation that runs natively on macOS, Windows, Linux and FreeBSD, and
  in the browser. Multitrack editing, a full mixer with plugins, sends and automation, MIDI,
  recording and bouncing, and every action scriptable from the command line or by an AI agent.<br>
  <i>ADD Individual Solutions Ltd's version of SoundCraft by the ArtCraft team.</i>
</p>

<p align="center">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-2b47b5?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, FreeBSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-3b5bdb?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-2b47b5?style=flat-square">
  <img alt="Agent-drivable over MCP" src="https://img.shields.io/badge/agents-MCP%20%C2%B7%20CLI-3b5bdb?style=flat-square">
  <br>
  <a href="https://github.com/DanielPierre2023/add-audio/actions/workflows/build.yml"><img alt="Build" src="https://github.com/DanielPierre2023/add-audio/actions/workflows/build.yml/badge.svg"></a>
</p>

<p align="center">
  <a href="https://github.com/DanielPierre2023/add-audio/releases/latest"><b>Download</b></a> ·
  <a href="https://github.com/DanielPierre2023/add-audio/issues">Report a problem</a> ·
  <a href="https://github.com/DanielPierre2023/add-audio">Source</a>
</p>

> **ADD Audio is ADD Individual Solutions Ltd's modified version of
> [SoundCraft](https://github.com/storytold/soundcraft)** by the ArtCraft Team, under the same
> MIT OR Apache-2.0 licence. It renames the product to ADD Audio, uses the ADD brand mark as its
> icon, removes the ArtCraft brand and community links, adds a complete Romanian interface
> translation and builds its Windows release with its own workflow. Sessions round-trip between
> both apps: the `.scraft` session format is unchanged, and track presets saved by either open in
> the other. ADD Audio is not made or endorsed by the ArtCraft Team. Details are in
> [NOTICE](NOTICE).

<br>

<p align="center">
  <img alt="ADD Audio's Edit window with a nine-track session: drums, bass, pad, keys and lead, a reverb aux and a master fader" src="docs/images/edit.png" width="100%">
  <br>
  <sub>The Edit window: tracks, waveforms, MIDI, rulers, markers and the transport, playing the built-in demo song (every sound in it is synthesised by the app itself).
  <br>The screenshots in this README were taken of SoundCraft, before the rename.</sub>
</p>

<p align="center">
  <a href="#what-it-does">What it does</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#for-agents-and-scripts">Agents &amp; scripts</a> ·
  <a href="#how-its-built">How it's built</a> ·
  <a href="#status-and-roadmap">Status</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#help-and-feedback">Help and feedback</a> ·
  <a href="#license-and-credits">License</a>
</p>

## What it does

ADD Audio follows the workflow audio engineers already know: an **Edit window** for arranging and
editing, a **Mix window** for balancing, edit modes, tools, playlists, memory locations, AudioSuite
processing and the rest. If you've spent years in that workflow, your hands should already know
where things are.

<table>
  <tr>
    <td width="50%"><img alt="The Mix window with channel strips, inserts, sends, I/O, pan knobs, faders and meters, and an EQ plugin window" src="docs/images/mix.png"></td>
    <td width="50%"><img alt="The MIDI editor showing a lead melody as a piano roll with a velocity lane" src="docs/images/midi.png"></td>
  </tr>
  <tr>
    <td><b>Mix window.</b> Ten inserts and ten sends per track, busses and aux inputs, master faders, VCAs, routing folders, solo-in-place with implicit solo, and meters with peak hold.</td>
    <td><b>MIDI editor.</b> Instrument tracks with built-in synths, a piano roll with a velocity lane, step input, quantize, transpose, and Standard MIDI File import and export.</td>
  </tr>
  <tr>
    <td width="50%"><img alt="Volume automation drawn on the Pad track, with the Memory Locations and Big Counter windows open" src="docs/images/automation.png"></td>
    <td width="50%"><img alt="The Video window showing a colour-bar test movie with a timecode burn-in, above a Video track with thumbnails in the Edit window" src="docs/images/video.png"></td>
  </tr>
  <tr>
    <td><b>Automation and markers.</b> Breakpoint automation for volume, pan, mute, sends and every plugin parameter, written live in Write, Touch and Latch, plus memory locations and a big counter.</td>
    <td><b>Video.</b> A picture track with thumbnails and a Video window that follows the playhead, decoding H.264, ProRes and Motion JPEG in pure Rust, with timecode burn-in and sync offset.</td>
  </tr>
  <tr>
    <td width="50%"><img alt="The Renderer window showing a 7.1.4 speaker layout with two object tracks, beside the Mix window with surround panners and Object/Bed buttons" src="docs/images/surround.png"></td>
    <td width="50%"><img alt="The Score Editor showing the lead melody in standard notation on a treble and bass staff" src="docs/images/score.png"></td>
  </tr>
  <tr>
    <td><b>Surround and immersive.</b> Main and bus formats from stereo to 9.1.6 and Ambisonics, a surround panner with divergence and height, object/bed routing and a Renderer window with live speaker levels.</td>
    <td><b>Notation.</b> A Score Editor for MIDI tracks, MusicXML export for notation programs, and printable engraved scores. And your plugins too: CLAP, VST3 and Audio Units, with their own editors, their state saved in the session, and every instance created off the audio thread.</td>
  </tr>
</table>

### Feature tour

- **Editing:** Shuffle, Slip, Spot and Grid modes; Smart, Selector, Grabber, Trim, Pencil, Zoom and
  Scrubber tools; cut, copy, paste, duplicate, repeat, shift, insert silence, separate (at
  selection, on grid, at transients), heal, consolidate, strip silence, nudge; fades and
  crossfades in five shapes, drawn straight from the clip corners; playlists with comping lanes;
  clip gain lines; edit groups; single-key Commands Focus shortcuts; trackpad scrolling that
  follows your fingers and pinch-to-zoom around the pointer; undo for everything.
- **Mixing:** fader and pan with automation, pre/post sends, busses, aux inputs, master faders,
  VCA masters, routing folders, solo modes, mute and solo groups, phase invert and trim, clip
  effects, and automatic plugin delay compensation.
- **Automation:** volume, pan, mute, send and every plugin parameter; Write, Touch, Latch and
  Trim passes recorded live from the faders; thin, glide, coalesce and convert to clip gain.
- **Plugins:** 7-band and 1-band EQ, compressor/limiter, expander/gate, de-esser, maximizer,
  channel strip, room and plate reverbs, mod delay, auto pan, chorus, flanger, phaser, ring
  modulator, frequency shifter, saturator, lo-fi, rectifier, subharmonic, pitch shifter, time
  shift, gain, trim, invert, DC removal, signal generator, dither, a subtractive synth, a drum
  synth and a sampler (plays any WAV, AIFF, FLAC, MP3 or OGG across the keyboard), all original.
  **CLAP plugins** load too. Any processor runs offline as AudioSuite, and user presets save
  per plugin.
- **MIDI:** instrument and MIDI tracks, a piano-roll MIDI editor with a velocity lane, an event
  list, a score view, step input, quantize, transpose, real-time properties, Standard MIDI Files,
  and Audio-to-MIDI from a sung or played melody. MIDI keyboards play the instruments live and
  are recorded into MIDI clips ([how](docs/midi-input.md)).
- **Recording:** punch in on a selection or on the fly, pre/post-roll, loop recording with a
  playlist per take, input monitoring through the full channel strip, and autosave with recovery.
- **Time and tempo:** Bars|Beats, Min:Secs, Timecode (every rate, drop-frame included),
  Feet+Frames and Samples; tempo and meter maps with a tempo editor; linear, parabolic and
  S-curve tempo ramps; key signatures and detected chords; Beat Analysis and Identify Beat;
  pitch-preserving Elastic Audio warping.
- **Audio files:** WAV/BWF/RF64, AIFF/AIFC and FLAC in and out; MP3, Ogg Vorbis, AAC, ALAC, CAF
  and the audio of MP4/MOV movies in. Any sample rate and bit depth.
- **Bounce:** mix or stems to WAV, AIFF or FLAC at 16/24/32-bit float with optional dither and
  normalisation, reporting peak, true peak and integrated loudness (LUFS).
- **Fast:** a parallel mix engine, copy-on-write undo, and a UI that holds 120 frames per second
  with seventy-odd tracks playing.

## Getting started

Download a build from the [releases page](https://github.com/DanielPierre2023/add-audio/releases), or build
from source with Rust 1.95 or later:

```sh
git clone https://github.com/DanielPierre2023/add-audio
cd add-audio
cargo run --release -p add-audio -- --demo     # opens the demo song
```

Linux needs the ALSA headers (`libasound2-dev` on Debian/Ubuntu, `alsa-lib-devel` on Fedora).

The web build:

```sh
cd apps/add-audio-web && trunk serve --release   # then open http://127.0.0.1:8080
```

Useful shortcuts: <kbd>Space</kbd> play/stop, <kbd>⌘</kbd><kbd>=</kbd> Mix/Edit,
<kbd>F1</kbd>–<kbd>F4</kbd> edit modes, <kbd>F5</kbd>–<kbd>F10</kbd> tools, <kbd>⌘</kbd><kbd>E</kbd>
separate, <kbd>⌘</kbd><kbd>D</kbd> duplicate, <kbd>Enter</kbd> new marker, <kbd>⌘</kbd><kbd>⇧</kbd><kbd>N</kbd>
new tracks. **Setup › Keyboard Shortcuts** lists them all. The interface language (English,
Brazilian Portuguese or Romanian) is **Setup › Appearance › Language**.

In **New Tracks**, each row has its own count, format, type, Samples/Ticks timebase and name.
Use **+** to add a row below or **−** to remove it; **Create** makes all rows in order, with one
Undo step (up to 128 tracks per creation). The last row stays available. The dropdown widths
fit their longest option and remain fixed when the selection changes.

On macOS, **⌘←/→** changes the active row's format, **⌘↑/↓** its type (also with **⌃**),
and **⌥⌘↑/↓** its timebase. **⇧⌃⌘↓/↑** adds/removes the active row, also with **⌥**;
**⇧⌘↓/↑** works too. Windows/Linux use **Ctrl** for **⌘**. The active row follows the
field you click. A new row starts with its count focused and selected; Enter creates and Escape cancels.

### MIDI keyboards

Plug a keyboard in, record-enable an instrument track (its **R** button) and play: the keyboard
is heard through the track's instrument, and a record pass turns what you play into a MIDI clip.
**Setup › Playback Engine…** lists the MIDI devices with a switch each (**Setup › MIDI › MIDI
Input Devices…** opens the same window), and a track's input selector chooses a device and a
channel. Tried on Linux so far; on macOS and Windows it builds but has not been tried with a
device, and there is no MIDI input on FreeBSD or the web. The guide is
[docs/midi-input.md](docs/midi-input.md).

### Logs

The desktop app writes its `log` records to standard error and to `logs/add-audio.log` in the
settings directory, beside `ui.json`, `Autosave/` and `Presets/` (Linux `~/.config/add-audio/logs/`,
or `$XDG_CONFIG_HOME/add-audio/logs/`; macOS `~/Library/Application Support/ADD Audio/logs/`;
Windows `%APPDATA%\ADD Audio\logs\`). A start from a desktop menu or the Dock has no terminal, so
this file is what to attach to a bug report: the engine's panic report, audio devices that failed to
open or broke, plugins that refused their stored state, CLAP plugins' own messages and files that
failed to open land there. Each launch moves the previous log to `add-audio.1.log` (and that one to
`add-audio.2.log`), so the log of a run that crashed survives the next start. The file stops
growing at 16 MiB. `--version` writes no file, and runs with `ADD_AUDIO_NO_PREFS` log to standard
error only.

| Variable | Effect |
|---|---|
| `RUST_LOG` | Log levels for standard error and the log file. Default: `info` for ADD Audio's own crates, `warn` for everything else. env_logger-style directives replace that, e.g. `RUST_LOG=debug`, `RUST_LOG=warn,add_audio_mix=trace` or `RUST_LOG=info,wgpu_core=warn`; a directive ending in `*` covers every target starting with it (`add_audio*=debug`). |
| `ADD_AUDIO_NO_PREFS` | `1`: no preferences read or written and no log file (agents' test runs). |

The realtime audio thread never writes a record itself: the logger keeps the first one it logs
(without waiting or allocating), counts the rest, and the UI thread writes them. The logger is
`apps/add-audio/src/logging.rs`. The web app logs to the browser console instead.

## For agents and scripts

Everything you can click is also a command with an id and JSON parameters, and the same commands
are reachable from the menus, the keyboard, the command line, a JSON control channel and an
[MCP](https://modelcontextprotocol.io) server. Programmatic calls never open dialogs, and
`session.inspect` reports exactly what changed, so an agent can check its own work.

```sh
# Headless: load the demo, turn the kick down, add an EQ, bounce.
add-audio-cli run --demo \
  --cmd 'mix.volume={"track":"Kick","db":-6}' \
  --cmd 'mix.insert={"track":"Bass","plugin":"eq_7band"}' \
  --bounce mix.wav

# Drive the running app.
add-audio --demo --control 7801 &
add-audio-cli app --port 7801 transport.play
add-audio-cli app --port 7801 ui.screenshot '{"path":"shot.png"}'

# Give Claude a DAW.
claude mcp add add-audio -- add-audio-cli mcp --demo

# Or keep the agent to some folders (reads and writes are separate roots).
add-audio-cli mcp --automation-read-root DIR --automation-write-root DIR
```

See [`docs/cli.md`](docs/cli.md) for the command-line tool (subcommands, exit codes, environment
variables, man pages and completions), [`docs/control-protocol.md`](docs/control-protocol.md) and
[`docs/mcp.md`](docs/mcp.md). `add-audio-cli commands` lists every command (`--json` for each
one's parameters and details, as JSON).

Open **ADD Audio › Session Audio Health** to check loaded audio availability, sample-rate
mismatches and clip source bounds across all playlists, including alternate takes. The report
offers a refresh button and suggests how to resolve each issue. Scripts can obtain the same JSON
report with `add-audio-cli run --demo --cmd 'session.audio_health={}'`. This checks loaded media,
not files on disk, signal levels, plugins or routing.

## How it's built

ADD Audio is a Cargo workspace of small crates with strict layering: nothing below the UI knows
about egui, so the interface could be swapped for another one.

| Crate | What it does |
|---|---|
| `add-audio-time` | Compatibility re-export of `craft-time`'s sample-index API |
| `add-audio-midi` | Standard MIDI Files and MIDI operations |
| `add-audio-dsp` | Plugins, offline processing, meters, loudness, FFT |
| `add-audio-model` | Compatibility re-export of `craft-scraft-format`'s schema, validation and JSON API |
| `add-audio-mix` | The mix engine (realtime and offline share it) |
| `add-audio-engine` | Commands, undo, editing, import/export, bounce |
| `add-audio-playback` | Audio devices (CoreAudio, WASAPI, ALSA, WebAudio), MIDI input devices and recording |
| `add-audio-automation` | MCP server and control-channel client |
| `add-audio-ui-egui` | The user interface |

The code never panics on bad input: errors are values, and a malformed file or a bad agent call
produces a message, never a crash. `cargo xtask ci` runs formatting, clippy, the tests, the asset
and layering checks and the WebAssembly build. Contributor and agent instructions:
[AGENTS.md](AGENTS.md).

## Status and roadmap

ADD Audio is **pre-alpha**: it covers 94 % of the incumbent's menu items (measured), about 70 % of
its features by presence, and is roughly 40 % of the way to replacing it for real work: record,
edit, mix and bounce work end to end, but choosing an audio interface and buffer size,
recording MIDI from a controller and session interchange (AAF/OMF) are still missing, and those
are the alpha checklist.

**Translations:** the interface ships in English, Brazilian Portuguese (`pt-BR`) and Romanian
(`ro`). Both catalogs are **100 % complete** for every fixed UI string found in the current
source — menus, dialogs and buttons, tooltips (including those localized inside buttons and
toggles), accessibility names, the Edit-window status bar, the remove-session question, formatted
messages, engine error templates and engine error text at display time. All these entries are
covered by tests (placeholders match, keys are unique, and the Romanian catalog covers exactly the
keys the pt-BR one does), and a catalog is chosen with `ui.language` (`pt-BR`, `ro`) or under
**Setup › Appearance**. Engine errors keep their run-time values and a decimal comma in both. The
remaining localization work is a native-speaker (human) review of wording plus CJK / Devanagari /
Arabic font fallbacks and RTL layout — not new UI translation. The status, the stage
and our effort estimates are in [`ROADMAP.md`](ROADMAP.md); the full assessment is in
[`docs/target-app-parity.md`](docs/target-app-parity.md), the ranked list of what's missing in
[`docs/gaps.md`](docs/gaps.md), and the menu-by-menu comparison in
[`docs/parity-checklist.md`](docs/parity-checklist.md). Bug reports and wish lists are very
welcome, in the [issues](https://github.com/DanielPierre2023/add-audio/issues).

## Downloads

Each new version merged to `main` is published as a [GitHub release](https://github.com/DanielPierre2023/add-audio/releases/latest) for Windows ([all releases](https://github.com/DanielPierre2023/add-audio/releases)):

| Windows | Installer | Portable |
|---|---|---|
| x64 (64-bit Intel/AMD) | `add-audio-<ver>-windows-x64.msi` | `add-audio-<ver>-windows-x64-portable.zip` |

Each release lists `SHA256SUMS.txt`, the SHA-256 checksums of both files. The files are not
code-signed yet, so Windows SmartScreen warns on first launch: choose **More info**, then **Run
anyway**. ADD Launcher and the in-app updater check every download against `SHA256SUMS.txt`.

The installer is one dual-scope package. By default it installs for your account only, into
`%LOCALAPPDATA%\Programs\ADD\ADD Audio`, and needs no administrator rights; choosing
"Everyone on this computer" on the first page installs into `C:\Program Files\ADD\ADD Audio`
and asks for an administrator. Install only one copy: a copy for another scope is refused, so
uninstall first to change who ADD Audio is installed for. The portable zip runs from any folder
and keeps its settings beside `add-audio.exe`.

ADD Audio's releases are built for Windows x64 only. The source still builds for macOS, Linux,
FreeBSD and the web: see [Getting started](#getting-started).

**If the app doesn't open on Windows:** the desktop app initializes only DirectX 12 by default.
Letting wgpu also create an OpenGL instance can crash some graphics drivers (AMD's
`atio6axx.dll`) before the window appears, so the app would flash in Task Manager and quit.
`WGPU_BACKEND` overrides the default for troubleshooting (for example `dx12` or `vulkan`). In
PowerShell, from the folder containing the executable:

```powershell
$env:WGPU_BACKEND = "vulkan"
& .\add-audio.exe
Remove-Item Env:WGPU_BACKEND                     # restore the default for later launches
```

An explicit `gl` override can bring the driver crash back on affected systems. The macOS, Linux
and web backend defaults are unchanged.

DirectX 12 shaders are compiled with FXC, which is part of Windows, so no `dxcompiler.dll` or
`dxil.dll` is needed ("Parent device is lost" at start, #185). `$env:WGPU_DX12_COMPILER = "dxc"`
(or `"auto"`) selects wgpu's DXC handling again for troubleshooting.

## Help and feedback

- **Report a problem or ask for a feature:** [github.com/DanielPierre2023/add-audio/issues](https://github.com/DanielPierre2023/add-audio/issues). The About window's "Report a problem" link opens the same page.
- **Source:** [github.com/DanielPierre2023/add-audio](https://github.com/DanielPierre2023/add-audio)
- **Upstream:** [storytold/soundcraft](https://github.com/storytold/soundcraft), the project ADD Audio is based on.

## License and credits

ADD Audio is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the SoundCraft contributors; modifications Copyright (c) 2026
ADD Individual Solutions Ltd. Required notices are in [NOTICE](NOTICE).

Bundled fonts, icons, images and other assets keep their own open licenses; each one is listed
with its author, source and license in [ATTRIBUTION.md](ATTRIBUTION.md).

Every icon in the interface is drawn in code, and the demo song and the screenshots' audio are
synthesised by the app itself, so there are no samples or artwork from anyone else in this
repository.

The ADD name and the ADD mark (the app icon, [`assets/app-icon/`](assets/app-icon/README.md)) are
ADD Individual Solutions Ltd's. The ArtCraft name and logos of the original SoundCraft are not
part of ADD Audio.

<br>

<p align="center">
  <img alt="" src="assets/app-icon/hicolor/32x32/apps/com.addindividualsolutions.add-audio.png" width="28"><br>
  <sub>Made by ADD Individual Solutions Ltd, based on <a href="https://github.com/storytold/soundcraft">SoundCraft</a> by the ArtCraft team and community.</sub>
</p>
