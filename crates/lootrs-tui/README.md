# lootrs-tui

The lootrs terminal UI: games and profiles in two tabs, run, stop, logs, forms. It takes the
CLI's global flags (`--config-dir`, `--log-dir`, `--log-level`, `-v`, `-q`) and no
subcommands, resolves the settings once through [lootrs-app](../lootrs-app/README.md) and
runs its use cases. Games it starts run under a detached supervisor, which is the `lootrs`
command ([lootrs](../lootrs/README.md)) next to this executable or else on `PATH`. How to
use it is in [docs/TUI.md](../../docs/TUI.md).

May depend on: `lootrs-app`, `lootrs-core`, `lootrs-tui-ui`; restricted libraries: `clap`,
`ratatui`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments: the global flags only |
| `logger` | The app log, to the file only |
| `app` | The TUI's start-up with its real ports: the terminal, background threads |
| `ui` | The loop over its ports: the `Terminal` and the `Work` done elsewhere |
| `screens` | The library screen: its state and keys, `form`, `view_model`, `view` |
| `widgets` | The screen's pieces: props from the state, drawn with `lootrs-tui-ui` |
| `testing` | Fakes at the TUI's ports, for tests |
