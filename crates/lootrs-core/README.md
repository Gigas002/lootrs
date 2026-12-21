# lootrs-core

lootrs's library, without a terminal or a command line: the games and profiles, the
runners (wine, umu, native; each behind its feature), the prefixes lootrs sets up, the
launches it builds, the processes it finds and stops, and the run logs. The binary
(`lootrs`) resolves the settings and passes them in.

May depend on: no workspace crate; restricted libraries: `toml`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `model` | `Game`, `Profile` and `Runner`, and their validation (`Issue`) |
| `store` | `Catalog`: `games.toml` and `profiles/*.toml`, loaded and saved |
| `launch` | `LaunchSpec`: the resolved command for a game, a program or winetricks |
| `prefix` | Creating prefixes and linking DXVK and VKD3D-Proton into them |
| `process` | lootrs's tagged processes, read from `/proc`, and stopping them |
| `runlog` | Per-run log files and their retention |
| `paths` | The XDG directories and lootrs's own under them |
| `diag` | What `lootrs check` reports about the system |
