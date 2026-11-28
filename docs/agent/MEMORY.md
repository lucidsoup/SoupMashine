# Memory log: SoupMashine

This file is the memory of the agents that work in this repo. The start hook loads the standing facts and the last 3 entries into each session. Rules: `CLAUDE.md`, section "Agent harness".

## Standing facts

Facts that every session must know. Keep this section short and true. Remove a fact when it stops being true.

- Tests: `cargo test` (no system dependencies). With all features: `cargo run --features full -- serve 0.0.0.0:8421`.
- Host and join: `cargo run -- serve 0.0.0.0:8421`, `cargo run -- join <server-ip>:8421 <name>`.
- The MK2 is not class-compliant. Its HID protocol is community reverse-engineered. Confirm constants on real hardware (`--monitor`) before you trust them.
- The MK2 needs SET_IDLE and SET_PROTOCOL before it sends button and encoder reports, and the hidraw backend (hidapi) to report buttons.
- The 2026-11-19 security review reported an unauthenticated local listener. Check its status before you change the network code.

## Entries

One entry for each work session, oldest first. Add an entry with `scripts/agent/log.sh memory "<summary>"`. Do not rewrite old entries.

### 2026-11-27 — Installed the agent harness v1 (`claude/agent-harness`)
- Did: Added this memory log, `docs/agent/ARCHITECTURE.md`, the SessionStart and Stop hooks in `.claude/`, `scripts/agent/log.sh`, `AGENTS.md`, and the "Agent harness" section of `CLAUDE.md`. Wrote the current map and the standing facts from the code, the READMEs and the commit history of `claude/maschine-mk2-standalone-Mq1Vy`.
- Learned: The standing facts above record what was known on 2026-11-27. Facts marked as reported by the 2026-11-19 security review were not checked again for this change.
- Tested: `scripts/agent/log.sh check` passed. The start hook printed the logs. The Stop hook returned 0 on a clean tree and 2 after a code change with no memory entry. The project's own build and tests were not run for this change, because it adds only documentation and agent scripts.
- Next: Each agent session that changes files adds an entry here.
- Architecture: ADR-003
