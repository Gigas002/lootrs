# lootrs

The lootrs binary: the command line and, behind the `tui` feature, the terminal UI. It
resolves the settings once (command line, `config.toml`, environment), then runs a
subcommand or the TUI over [liblootrs](../liblootrs/README.md). How to use it is in the
[README](../README.md).

May depend on: `liblootrs`, `lootrs-tui-ui`; restricted libraries: `clap`, `ratatui`,
`serde_json`, `toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config` | `config.toml` |
| `settings` | `Settings`: everything an invocation needs, resolved once in `main` |
| `logger` | The app log |
| `app` | The subcommands (`commands`), the detached supervisor, and the TUI's state (`tui`) |
| `ui` | The TUI's loop and drawing (feature `tui`) |
| `utils` | Small helpers shared by the modules |
