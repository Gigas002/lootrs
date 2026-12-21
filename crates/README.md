# The crates

Every crate of lootrs, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14; how they map onto this repository,
its §0.

The crates sit in `crates/`, each in the folder of its name.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        lootrs[lootrs]
        lootrs_tui[lootrs-tui]
    end
    subgraph l1 [Design system: no domain logic]
        lootrs_tui_ui[lootrs-tui-ui]
    end
    subgraph l2 [Use cases]
        lootrs_app[lootrs-app]
    end
    subgraph l3 [Domain]
        lootrs_core[lootrs-core]
    end

    lootrs --> lootrs_app
    lootrs --> lootrs_core
    lootrs_tui --> lootrs_app
    lootrs_tui --> lootrs_core
    lootrs_tui --> lootrs_tui_ui
    lootrs_app --> lootrs_core
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `lootrs-core` |  |  | `toml` |
| `lootrs-app` | `lootrs-core` |  | `serde_json`, `toml` |
| `lootrs-tui-ui` |  |  | `ratatui` |
| `lootrs` | `lootrs-app`, `lootrs-core` |  | `clap`, `tracing-subscriber` |
| `lootrs-tui` | `lootrs-app`, `lootrs-core`, `lootrs-tui-ui` |  | `clap`, `ratatui`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `lootrs-core` | Domain | Games, prefixes and runners (wine, umu, native), the launches built for them, the processes lootrs finds and stops, run logs, the store; headless | the terminal, argument parsing |
| `lootrs-app` | Use cases | What both frontends do with the domain: `config.toml` and the settings, the commands, launching and supervising games and programs | the terminal, argument parsing, logging setup |
| `lootrs-tui-ui` | Design system | The terminal's look: `tokens/` (the theme), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `lootrs` | Frontend | The CLI binary, and the detached supervisor of every launch: cli, logger, the subcommands' dispatch | launch logic, settings resolution, the terminal UI |
| `lootrs-tui` | Frontend | The TUI binary: cli (the global flags), logger, screens (state, view model, view), widgets, and the loop (`ui/`) over its terminal and work ports | launch logic, settings resolution, subcommands |

**Headless first**: everything lootrs does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
