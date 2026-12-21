# lootrs-app

lootrs's use cases, shared by its frontends: the settings (`config.toml`, the environment
and what a command line overrides), the commands, and launching and supervising games and
programs over [lootrs-core](../lootrs-core/README.md). A frontend parses its own input,
resolves `Settings` here and calls the use cases; it never repeats them.

May depend on: `lootrs-core`; restricted libraries: `serde_json`, `toml`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `config` | `config.toml` |
| `settings` | `Settings`: everything an invocation needs, resolved once in a frontend's `main` |
| `commands` | `list`, `profiles`, `status`, `stop`, `killall`, `check`, `logs` |
| `supervisor` | Launching a game, a program or winetricks, and the detached supervisor that owns the run log |
| `utils` | Small helpers shared by the commands and the frontends |

The crate root holds `AppError` (each maps to an exit code) and the launch and validation
contexts built from the settings.
