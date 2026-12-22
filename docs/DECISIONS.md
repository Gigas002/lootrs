# Decisions

Why lootrs is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-05 The target architecture, from the rust template

### Layers and crate rules

**Decision** (the user, through the QA selector): lootrs follows the rust template's
layers (ARCHITECTURE.md §1.1): `liblootrs` holds the domain and the use cases together
(one frontend shares them, so a separate use-case crate would add nothing yet); the look
is the design system `lootrs-tui-ui`. The crate rules are [CRATES.md](../crates/README.md), checked
by the template's `scripts/check_crates.py`; the crates stay at the repository root and
keep their names. **Why**: the frontends only read input and draw, so behaviour is the
same everywhere and tested without a UI; the compiler enforces the boundaries.
**Alternatives**: moving every crate into `crates/` (path churn for CI and packaging), a
use-case crate in every repository (busywork for one frontend). **Cost**: the refactor in
ARCHITECTURE.md §0.

### UI: design system, screens as state + view model + view

**Decision** (the user): the UI's look lives in its own design system crate (tokens, atoms,
molecules; plain values, no domain), and each screen is state, a pure view model and a pure
view; widgets are props and render (ARCHITECTURE.md §4.1). **Why**: what a screen says is
tested without a terminal, its layout from a view model built by hand; the look is set in
one place. **Alternatives**: a design-system module inside the frontend (nothing stops
domain types leaking in), draw functions reading state directly (every test through the
screen).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a service) sits behind
a port with a hand-written fake (ARCHITECTURE.md §7.7). **Why**: mocks pin how code works
inside and break on every refactor; fakes are asserted on results.

### Questions through the QA selector, up front

**Decision** (the user): agents ask every open question before a job, in the question
selector, each option with its pros and cons, the recommended one first (AGENTS.md rule
9); a point enters the docs only once agreed there (rule 12). **Why**: the user decides
what matters once, with the trade-offs in view, instead of finding a guess in the code.

### Dependabot: one grouped pull request

**Decision** (the user): dependabot groups every Cargo update, majors included, into one
weekly pull request, and every GitHub Actions update into another. **Why**: one pull
request a week to review, and the lockfile moves as a whole. **Alternatives**: majors in
pull requests of their own (more pull requests). **Cost**: a major that breaks the build
holds the whole group until it's fixed in that pull request.

### lootrs-tui-ui: a panel, a dialog and the header as widgets

**Decision** (2026-12-06): lootrs's design system draws whole pieces as `ratatui` widgets:
a bordered `Panel` (a table with a selected row, lines, or a placeholder, a warning in its
bottom border), a centred `Dialog`, the key reference, the header and the status lines;
its atoms are spans (a text input with its cursor, a row's marker and note) and a centred
area. The form and its list editor stay in the frontend, drawn with the tokens and atoms.
**Why**: every list, the log and every dialog of lootrs is one of those shapes; the form
is the one screen of its kind. 2112 golden files stayed identical through the move at each
feature level. **Alternatives**: a form molecule (one user; its fields are lootrs's own).
**Cost**: a new list shape (a tree, say) needs a new `Content`.

### The TUI loop's ports: the terminal and the work done elsewhere

**Decision** (2026-12-06): `ui::run` drives the library screen through two ports: the
`Terminal` (draw, wait for a key up to a timeout, hand itself to a foreground command) and
`Work` (start a job, the updates reported since the last turn: scans and finished jobs,
run a foreground command). The real ones are in `app::tui` (crossterm; a scan thread and a
thread per job); the fakes in `testing.rs` press scripted keys and record jobs. **Why**:
the loop's order (draw, key, effect, updates) is tested without a terminal, processes or
waiting. **Alternatives**: a clock port for the scan interval (the scan thread owns it, and
the loop never waits on it); one port per source (scans, jobs, foreground commands: three
fakes where one records all). **Cost**: a fake `Work` reports all its updates on the first
turn.


## 2026-12-07 Version 0.2.0 after the architecture refactor's audit

**Decision**: the audit ends with the version bump docs/agents/AUDIT.md §7 asks for: 0.1.0,
the last release, to 0.2.0. No tag and no release: that waits for the owner.
**Why**: the unreleased changes break liblootrs' API (the profile model moved to
libgameprofiles; `Profile::validate` and `Runner::is_available` changed), and before 1.0 a
breaking change bumps the minor version.

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 Crates in `crates/`

**Decision**: the crates sit in `crates/`, each in the folder of its name, as in the
template; they were at the repository root. **Why**: the user asked for it: the root keeps
the workspace, docs and scripts apart from the crates, and the layout matches the
template's other projects. **Alternatives**: the crates at the root (the old layout).

## 2026-12-21 `liblootrs` is `lootrs-core`

**Decision**: the domain crate is `lootrs-core` (folder `crates/lootrs-core`, Rust path
`lootrs_core`), the template's name for it, instead of `liblootrs`. **Why**: the user
chose the template's names for this project. crates.io keeps `liblootrs` at its last
version; `lootrs-core` is a new name there. **Alternatives**: keep `liblootrs` (no rename
for dependents, but unlike the template).

## 2026-12-21 crates.io publishing off for now

**Decision**: `deploy.yml`'s crates.io job is commented out; a tag makes the GitHub
release only. **Why**: the user stopped crates.io publishing until they decide what
happens there to the renamed crates. **Alternatives**: keep publishing (it would publish
the new names before that decision).

## 2026-12-21 Use cases in `lootrs-app`

**Decision**: a new crate, `lootrs-app`, holds what the CLI and the TUI share: the
commands, launching and supervising (the supervisor), the launch and validation contexts,
`AppError`, and `config.toml` with the settings resolution. The binary keeps argument
parsing (`cli`), the subcommand dispatch, logging and the TUI. **Why**: the user asked for
the CLI and the TUI to be separate crates; both need the same use cases and the same
settings, and the template's use-case layer is where a second frontend reuses them. The
settings and `config.toml` go there too, against ARCHITECTURE.md §1.1, by the user's
choice: both frontends read the same file and resolve the same `Settings`, so one copy
can't drift. `LogLevel` lost its `clap` derive; the CLI mirrors it as a value enum.
**Alternatives**: the use cases in `lootrs-core` (mixes the supervisor's process and
terminal handling into the domain); settings in each binary (two copies of the same
resolution).

## 2026-12-21 The TUI is `lootrs-tui`

**Decision**: the TUI is its own binary crate, `lootrs-tui`, and the `tui` Cargo feature
is gone. `lootrs` is the CLI only and prints its help without a subcommand; `lootrs-tui`
takes the CLI's global flags and no subcommands. A game or program the TUI starts in the
background runs under the `lootrs` command as its detached supervisor (`lootrs run ...
--supervised`), found next to `lootrs-tui` or else on `PATH`; without one the TUI reports
it. **Why**: the user asked for the TUI and the CLI to be separate crates, not one binary
with a feature. Spawning the CLI keeps one supervisor entry point, so `lootrs-tui` carries
no hidden command line (the user's choice). Each binary keeps its own `cli` and `logger`
(the TUI's logs to the file only), as frontends do in the template. **Alternatives**:
`lootrs-tui` re-running itself as the supervisor (works without the CLI installed, but
copies part of the CLI's command line into the TUI); keep the `tui` feature (one binary,
the old layout). **Cost**: two binaries to install; `cargo install lootrs --features tui`
no longer works.

## 2026-12-21 The crate rules in `crates/README.md`

**Decision**: the crate rules (the graph, what each crate may depend on, who owns what)
moved from `docs/CRATES.md` to `crates/README.md`, where the template keeps them.
**Why**: the user asked for a README at the `crates/` level, as in the way* projects; the
rules are what that README says, so one file holds them. **Alternatives**: keep
`docs/CRATES.md` and add a short `crates/README.md` pointing to it (two files to keep in
step).

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.
