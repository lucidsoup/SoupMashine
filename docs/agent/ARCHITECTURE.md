# Architecture log: SoupMashine

This file has two parts. "Current map" describes the system as it is now; edit it in place when the system changes. "Decision log" records each architectural decision; it is append-only. Rules: `CLAUDE.md`, section "Agent harness".

## Current map

Last checked: 2026-11-27, against `claude/maschine-mk2-standalone-Mq1Vy` at `0f7c630`.

**Purpose.** A collaborative multiplayer DAW in Rust (up to 4 players), with a built-in audio engine, a plug-in host (CLAP first), and the Native Instruments Maschine MK2 as a hardware control surface.

**Default branch.** `claude/maschine-mk2-standalone-Mq1Vy` is the default branch. `main` also exists.

**Stack.** Rust (Cargo). Optional features: `audio` (cpal, needs ALSA), `hardware` (MK2 over hidapi/hidraw, needs libudev), `clap-host` (libloading), `full`.

| Path | What it is |
|---|---|
| `src/daw/` | The shared `Session` model (tracks, clips, notes, mixer, transport, players). |
| `src/net/` | Authoritative server and clients. Clients submit `Op`s; the server assigns ids, orders and broadcasts. |
| `src/transport/` | Hardware transport for the MK2: `hid.rs` (hidraw) and `mock.rs` (tests). |
| `src/engine/`, `src/audio/` | Polyphonic sampler, step sequencer, built-in kit, WAV I/O, real-time output. |
| `src/app.rs`, `src/ui.rs`, `src/main.rs` | CLI entry (`serve`, `join`) and app shell. |
| `src/protocol/` | Maschine MK2 USB HID protocol (pads, buttons, encoders, LEDs, displays). |
| `src/host/` | `PluginHost` / `PluginInstance` traits. CLAP discovery and validation work; instantiation is next. |
| `tests/`, `deploy/`, `setup.sh` | Tests, deploy files, one-shot setup for Debian, Ubuntu and Mint. |

**Boundaries.** Audio renders on each machine. Only the project document goes over the network.

## Decision log

Add a decision with `scripts/agent/log.sh decision "<title>"`. To change a decision, add a new ADR and set the old status to `Superseded by ADR-NNN`. ADRs dated before 2026-11-27 were recorded on 2026-11-27 from the commit history.

### ADR-001 — 2026-06-16 — Use hidapi (hidraw) for the MK2
- Status: Accepted
- Context: The libusb path did not report buttons from the MK2.
- Decision: Switch the hardware backend to hidapi over hidraw.
- Consequences: Needs libudev on Linux. The `hardware` feature is optional.
- Recorded: 2026-11-27, from the commit history and the README.

### ADR-002 — 2026-06-21 — Pivot to a collaborative multiplayer DAW core
- Status: Accepted
- Context: A standalone MK2 instrument was too narrow.
- Decision: Build a shared-session DAW with the MK2 as one control surface.
- Consequences: The MK2 code is now one surface among others.
- Recorded: 2026-11-27, from the commit history and the README.

### ADR-003 — 2026-11-27 — Adopt the LucidSoup agent harness v1
- Status: Accepted
- Context: Agent sessions started cold. Each session read the repo again and lost what earlier sessions learned.
- Decision: Add `docs/agent/MEMORY.md`, `docs/agent/ARCHITECTURE.md`, a SessionStart hook that loads them, a Stop hook that makes the agent log changed work, and `scripts/agent/log.sh`.
- Consequences: Each session that changes files adds a memory entry. Structural changes update the current map and add an ADR. `.claude/state/` is local and ignored by git.
