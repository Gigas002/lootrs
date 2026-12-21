# lootrs

The `lootrs` command. It resolves the settings once through
[lootrs-app](../lootrs-app/README.md) (command line, `config.toml`, environment), then runs
a subcommand over its use cases; without one it prints its help. It is also the detached
supervisor of the games it, or [lootrs-tui](../lootrs-tui/README.md), starts. How to use it
is in the [README](../../README.md).

May depend on: `lootrs-app`, `lootrs-core`; restricted libraries: `clap`,
`tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `settings` | `CliOverrides` and `Action`: what the command line asks for, resolved into `lootrs-app`'s `Settings` once in `main` |
| `logger` | The app log |
| `app` | The subcommands, run through `lootrs-app` |
