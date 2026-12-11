# SoupMashine

A **collaborative, multiplayer DAW** (Ableton/Bitwig‑style) written in Rust — up
to 4 players editing one shared session in real time, with a built‑in audio
engine, an audio‑plugin host (CLAP first), and the Native Instruments **Maschine
MK2** supported as a hardware control surface.

> Status: early but real. The collaborative session core, the audio engine, and
> the MK2 surface work today and are covered by tests. The arrangement GUI and
> full plugin instantiation are the active milestones (see the roadmap).

## What works now

- **Multiplayer session sync** — an authoritative server replicates one
  [`Session`](src/daw/mod.rs) (tracks, clips, MIDI notes, mixer, transport,
  players) to up to 4 clients. Clients submit `Op`s; the server assigns ids,
  orders them, and broadcasts so every peer converges to identical state. Audio
  renders locally on each machine; only the lightweight project document travels
  over the network.
- **Audio engine** — polyphonic sampler + step sequencer with a built‑in
  synthesized kit, dependency‑free WAV I/O.
- **Maschine MK2 control surface** — pads (velocity), LEDs and the protocol layer
  over USB HID (hidraw), usable as an input/feedback surface for the DAW.
- **Plugin host abstraction** — a `PluginHost`/`PluginInstance` trait with a
  working CLAP **discovery+validation** backend; full instantiation is next.

## Quick start

```bash
cargo test            # pure-Rust core, no system deps — 24 tests

# Multiplayer (works in any build):
cargo run -- serve 0.0.0.0:8421          # host a session
cargo run -- join  <server-ip>:8421 me   # join from each player's machine
```

`join` runs a short demo that creates a track + clip + note and prints the
shared session; edits from other players appear live.

### Optional features

| Feature | Adds | Needs |
|---------|------|-------|
| `audio` | real-time output via cpal | ALSA (`libasound2-dev`) |
| `hardware` | Maschine MK2 surface | libudev (`libudev-dev`) |
| `clap-host` | scan/validate CLAP plugins | — (libloading, vendored) |
| `full` | all of the above | ALSA + libudev |

```bash
cargo run --features full -- serve 0.0.0.0:8421
```

On Debian/Ubuntu/Mint, `./setup.sh` installs the toolchain + system libs and a
udev rule for the MK2.

### CachyOS / Arch: AppImage

Download `SoupMashine-<version>-x86_64.AppImage`, then:

```bash
chmod +x SoupMashine-*-x86_64.AppImage
./SoupMashine-*-x86_64.AppImage serve 0.0.0.0:8421
```

It uses the system's ALSA and udev (`alsa-lib`, `systemd-libs`; both are in a
default CachyOS install). To use the MK2 without root, add the udev rule once:

```bash
printf '%s\n' \
  'SUBSYSTEM=="usb", ATTR{idVendor}=="17cc", MODE="0666"' \
  'SUBSYSTEM=="hidraw", ATTRS{idVendor}=="17cc", MODE="0666"' \
  | sudo tee /etc/udev/rules.d/50-maschine.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Build it yourself with `packaging/appimage/build-appimage.sh` (x86_64 Linux).

## Plugin: SoupMashine Drums (VST3 / CLAP)

The engine's 16-pad drum kit also ships as an instrument plugin for Linux DAWs
(Bitwig, Reaper, Ardour, …), in [`plugin/`](plugin/), built with
[nih-plug](https://github.com/robbert-vdh/nih-plug). MIDI notes 36–51 (C1–D#2)
play pads 1–16 in MK2 order; it has one parameter, Gain.

```bash
cargo xtask bundle soupmashine-plugin --release   # -> target/bundled/
```

Install by copying the bundles to where hosts look for them:

```bash
mkdir -p ~/.vst3 ~/.clap
cp -r "SoupMashine Drums.vst3" ~/.vst3/
cp "SoupMashine Drums.clap" ~/.clap/
```

The plugin is **GPL-3.0-or-later** because the VST3 bindings it links are
GPLv3; the rest of SoupMashine remains MIT.

Validation (Linux x86_64 and arm64): Steinberg's VST3 `validator` passes all 47
tests. `clap-validator` passes 32 of 44; the 4 failures are its state
save/load tests, which nih-plug's own example plugins fail identically at the
pinned nih-plug commit, so they come from the framework, not this plugin.

## Architecture

```
src/
  daw/      Session document + collaborative Op model (apply is deterministic)
  net/      Authoritative server + client replica, newline-framed JSON over TCP
  host/     PluginHost/PluginInstance traits; CLAP backend (feature clap-host)
  engine/   Sampler + step sequencer + synth kit + WAV (the local audio renderer)
  protocol/ Maschine MK2 USB protocol (input decode, LED + display encode)
  transport/ MK2 byte transport (mock + hidapi/hidraw backend)
  app/ui    MK2 groovebox/control-surface logic and rendering
  main.rs   `serve` / `join` subcommands + the MK2 surface modes
```

Convergence guarantee: `Session::apply` is a pure function of the ordered op
stream, so replaying the server's broadcast on any peer reproduces identical
state. Creation ops get their ids from the server's `Authority`, avoiding
conflicts between players.

## Roadmap

1. **Arrangement/clip GUI** (egui) — session view, timeline, piano roll, mixer.
2. **Clip playback** — schedule clip MIDI through the engine on the synced clock.
3. **Full CLAP hosting** — drive the CLAP factory/process ABI to actually run
   plugins; then **VST3** (Steinberg SDK FFI) and **VST2** adapters behind the
   same `PluginHost` trait.
4. **Per‑player presence & track ownership/locking** in the UI.
5. **Audio clips & recording**, automation lanes.
6. **MK2 surface mapping** to DAW transport/clips once button decode is finalized.

## Plugin format reality check

CLAP is first because it's the only format with a clean, open, Rust‑hostable ABI.
VST3 hosting requires Steinberg's C++ SDK via unsafe FFI; VST2's SDK can't be
redistributed. All three are planned behind one host trait, but CLAP is the
pragmatic path to "load a plugin and hear it."

## License

MIT
