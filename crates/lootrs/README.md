# lootrs

The lootrs binary: the command line and, behind the `tui` feature, the terminal UI. It
resolves the settings once through [lootrs-app](../lootrs-app/README.md) (command line,
`config.toml`, environment), then runs a subcommand or the TUI over its use cases. How to
use it is in the [README](../../README.md).

May depend on: `lootrs-app`, `lootrs-core`, `lootrs-tui-ui`; restricted libraries: `clap`,
`ratatui`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `settings` | `CliOverrides` and `Action`: what the command line asks for, resolved into `lootrs-app`'s `Settings` once in `main` |
| `logger` | The app log |
| `app` | The subcommands, run through `lootrs-app`, and the TUI's start-up with its real ports (`tui`: the terminal, background threads) |
| `ui` | The TUI's loop over its ports: the `Terminal` and the `Work` done elsewhere (feature `tui`) |
| `screens` | The library screen: its state and keys, `form`, `view_model`, `view` (feature `tui`) |
| `widgets` | The screen's pieces: props from the state, drawn with `lootrs-tui-ui` (feature `tui`) |
| `testing` | Fakes at the TUI's ports, for tests |
