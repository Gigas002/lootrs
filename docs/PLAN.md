# Plan: lootrs

## Goal

Bring lootrs onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same commands and exit
codes, the same keys, the same TUI screens cell for cell, the same effects (runs, stops,
foreground commands) for each key, the same files written. Done when §0 lists no pending
item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md) as each lands):

- The TUI keeps its shape: keys become `Effect`s, which the loop carries out; results come
  back through `on_scan` and `on_job_done`. The loop's sources become ports: keys (with
  their wait), the background work (scans, jobs), and the terminal (draw, suspend for a
  foreground command).
- One screen, the library: the games and profiles tabs, the log pane, the status lines,
  the form with its list editor, and the dialogs (help, confirm, prompt).

## Interface

Unchanged: [README.md](../README.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| liblootrs | all | As today |
| lootrs-tui-ui | `tokens/` | The theme: running, error, warning, the accent, dim, the highlight |
| lootrs-tui-ui | `atoms/` | A text input with its cursor, a hint line, a marker, a centred popup area |
| lootrs-tui-ui | `molecules/` | The header, the status lines, a bordered panel (a table, lines or a placeholder), a dialog, the key reference |
| lootrs | `cli/`, `config/`, `settings/`, `logger/`, `app/commands`, `app/supervisor` | As today |
| lootrs | `ui/` | The loop over the terminal and work ports (feature `tui`) |
| lootrs | `screens/library/` | State and keys (the effects they ask for); `form/`; `view_model/`; `view/` |
| lootrs | `widgets/` | The tables, the log pane, the header, the status lines, the form, the list editor, the dialogs |
| lootrs | `app/` | The commands, and the TUI's start-up with the real ports |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what is drawn or done | 6 states (fixture, running, log pane, error, empty, broken files) × 44 key scripts × 7 terminal sizes: 1848 frames, and per script each key's effect, the status and `games.toml` after (264 logs), captured before and compared after | Nothing ships until identical |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (fd3fde0).
- [ ] 1.2 Workspace lints; public items documented; module folders with sibling tests;
      crate READMEs.
- [x] 1.3 `lootrs-tui-ui`: tokens, atoms, molecules, each tested on its own; the views
      draw with it. Done when the frames are identical.
- [x] 1.4 The loop with its ports in `ui/`, `screens/library` as state + view model +
      view, `widgets/`, the fakes. Done when the frames and logs are identical.
- [x] 1.5 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 fd3fde0: lockfile only; every direct dependency was on its latest major.
- 1.2 c679f1b: 350 public items documented; crate READMEs.
- 1.3: `lootrs-tui-ui` with 18 tests; the frames and logs are identical at three feature
  levels (`tui` alone, the defaults with `tui`, all features).
- 1.4: `ui::run` over the `Terminal` and `Work` ports; `screens/library` (state, `keys/`,
  `edit/`, `form/`, `view_model/`, `view/`); ten widgets; `testing.rs` fakes; 2112 golden
  files identical at three levels; the binary in a pty behaves as before (and as the old
  binary under the same script).
- Before 1.5, in a commit of its own: two flaky tests (a 200 ms sleep; game names shared across parallel test
  binaries) fixed; `scripts/stress.sh 20`: 0 failures of 140 runs.
- 1.5: the template's scripts, the `crates` gate in CI, stripped release builds; §0 has
  nothing pending.
