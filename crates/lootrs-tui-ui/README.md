# lootrs-tui-ui

lootrs's terminal design system, on `ratatui`: the look and the reusable pieces, taking
plain values (text, a cursor position, a few flags). It knows nothing of games or
profiles; the binary (`lootrs`) turns them into these values.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

| Level | Module | What |
| ----- | ------ | ---- |
| Tokens | `tokens::theme` | The colors and styles: running, error, warning, the accent, dim, the highlight; `Tone` |
| Atoms | `atoms::input` | A text input's spans with its block cursor |
| Atoms | `atoms::marker` | A row's marker and note in a tone |
| Atoms | `atoms::hints` | A dim line of key hints |
| Atoms | `atoms::popup` | A centred rectangle, clamped to the screen |
| Molecules | `molecules::header` | The top line: the app's name, the tabs, the activity |
| Molecules | `molecules::status_bar` | The bottom lines: the last message and the keys |
| Molecules | `molecules::panel` | A bordered panel: a table, lines, or a placeholder, with a warning under it |
| Molecules | `molecules::dialog` | A centred, bordered dialog over the screen |
| Molecules | `molecules::help` | The key reference: keys and what they do, by section |
