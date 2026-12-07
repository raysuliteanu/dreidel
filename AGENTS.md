# AGENTS.md

## Documentation

The project contains the following key documents:

- **[README.md](README.md)** — general project info
- **[User Guide](USER_GUIDE.md)** — complete reference: all components,
keyboard shortcuts, fullscreen behavior, layouts, themes, CLI flags, and config
options
- **[ARCHITECTURE.md](ARCHITECTURE.md)** — technical deep-dive into the data
flow, component model, and layout engine
- **[BUILDING.md](BUILDING.md)** — build, test, and release instructions

They should be checked after feature/fix/refactoring changes to ensure they are
up to date with code changes.

## Source Control

This repo uses **jj (jujutsu)** in co-located mode — always use `jj` commands,
never `git commit`. Commits use conventional-commits format (`feat:`, `fix:`,
`refactor:`, etc.).

```bash
jj status
jj diff
jj commit -m 'fix: description'
```

## Build & Test

```bash
cargo build
cargo test                          # all tests
cargo test components::cpu          # filter by module/name
INSTA_UPDATE=always cargo test      # accept updated insta snapshots
cargo run -- --help                 # CLI flags
cargo run -- --init-config          # print default config template
```

## Architecture

The codebase is a dual lib+bin crate (`src/lib.rs` exports modules;
`src/main.rs` is the binary entry point).

### Data flow

```
sysinfo → stats/mod.rs (spawn_collector) → Action::*Update → App::handle_actions
                                                              → Component::update()
                                                              → render() → draw()
```

`spawn_collector` owns a `sysinfo::System` on a dedicated `stats-collector` OS
thread (current-thread Tokio runtime; needed because `sysinfo::Gpus` is not
`Send` on Linux) and sends typed `Action::*Update(Snapshot)` variants on a
bounded `mpsc::Sender<Action>`.
It runs two intervals: a **fast interval** (`refresh_rate_ms`, default 2s) that
refreshes CPU/GPU/mem/net/disk/process data, and a **slow interval**
(`thread_refresh_ms`, default 5s) that enumerates per-process threads via
`/proc/<pid>/task/` on Linux and `libproc` on macOS. Thread entries are cached
between slow ticks and merged into every `ProcUpdate`. `App` is the sole receiver.

### Action bus

`action.rs` defines the `Action` enum. All app logic communicates via this
channel. Key variants:

- `*Update(Snapshot)` — metric payloads from the stats collector
- `FocusComponent(ComponentId)`, `ToggleFullScreen`, `ToggleHelp` — UI state
- `Render`, `Quit` — infrastructure

### Component trait

Every panel implements `src/components/mod.rs::Component`:

```rust
fn set_focused(&mut self, focused: bool) {}          // called before every render
fn preferred_height(&self) -> Option<u16> { None }   // layout hint
fn sidebar_height(&self) -> Option<u16>              // compact sidebar data height
fn handle_key_event(&mut self, key) -> Result<Option<Action>>
fn update(&mut self, action: &Action) -> Result<Option<Action>>
fn begin_overlay_render(&mut self) {}                // before the fullscreen overlay pass
fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()>
```

`App::render()` calls `set_focused` on all components before drawing and reads
`preferred_height` and `sidebar_height` to compute `LayoutHints`.
The `draw` closure captures pre-computed values — components are not accessible
inside `tui.draw(|frame| { ... })`.

### Layout system

`layout.rs` maps `SlotId → (ComponentId, Rect)` via `LayoutPreset::compute(area,
overrides, hints)`. The sidebar preset has 4 slots: `LeftTop`=CPU,
`LeftBot`=Net, `LeftExtra`=Disk, `Right`=Process. The default left column
reserves each panel’s minimum (five rows for Disk), then allocates extra data
rows in CPU, Net, Disk order. `App::render_to` calls `fit_layout`, which drops
panels (Disk, Net, Cpu, Process order; never the focused one) when their rects
fall below `ComponentId::min_size()`.

### Key dispatch

In `App::handle_event`, `Event::Key` goes to the _focused component_ first via
`handle_key_event`. If the component returns `Ok(None)`, the global handler runs
(focus-switch keys `p/c/n/d`, `Tab`/`Shift-Tab`, `f` fullscreen, `?` help, `q`
quit).

Focus-switch keys (`p/c/n/d`) are **no-ops for hidden components** — pressing
`p` when process is not in the layout does nothing. The guard accepts ids in
`rendered_ids` or `dropped_ids` (both populated after the first render from
`fit_layout`'s `FitResult`) and falls back to `visible` before the first render.
Focusing a panel that was dropped for lack of space brings it back (the focused
component is never dropped). Initial focus defaults to the first listed
component in `visible`; when all four components are present it defaults to
Process.

Tab cycling uses `App::rendered_ids` — the components `fit_layout` placed in the
last render, in `components` order — so dropped panels are skipped.

### ComponentId ↔ config string mapping

`ComponentId` uses `#[strum(serialize_all = "lowercase")]`. The strings used in
`config.layout.show` and `--show`/`--hide` CLI flags must match exactly:
`"cpu"`, `"net"`, `"disk"`, `"process"`. (`"mem"` and `"proc"` will silently
fail to match.)

### HistoryChart widget

`src/components/chart.rs` defines `HistoryChart`, a custom
`ratatui::widgets::Widget` used by CPU, Net, and Disk for their time-series
graphs. It handles right-aligning series data, rendering braille `Chart`
datasets, splitting graph/legend areas, drawing the `Borders::LEFT` y-axis
separator, and placing legend entries at anchored positions (Top/Center/Bottom).
Builder API:
`HistoryChart::new(history_len).series(...).y_bounds(...).legend_width(...).legend(...).border_style(...).axis_style(...)`.

### Snapshot testing

Component `draw()` methods are tested with `ratatui::backend::TestBackend` +
`insta::assert_snapshot!`. Snapshots live in `src/components/snapshots/`. When
rendering changes intentionally, run `INSTA_UPDATE=always cargo test` to accept
new snapshots, then verify the diff looks correct.

### Snapshot stubs

Each `*Snapshot` struct in `stats/snapshots.rs` has a `.stub()` constructor for
use in tests, so tests don't depend on the stats collector.

## Development Checks

These run automatically on every edit — fix any issues before moving to the next
file:

- **`.rs` save** → `cargo clippy -D warnings` runs immediately and blocks on any
warning.
- **Pre-push** → `cargo fmt --check` must pass before a push is accepted.

Because clippy fires after every single `.rs` save, multi-file changes that
create temporary broken states will block. Strategy: complete the full change
within one file before saving, or temporarily add `#[allow(dead_code)]` /
`#[allow(unused_imports)]` and remove it once the chain is wired up.

## Key Conventions

- Use `.context("present tense phrase")` on every `?` propagation (`anyhow`).
- Use `expect("why this can't fail")` over `unwrap()`.
- Platform guards use a three-way pattern: `#[cfg(target_os = "linux")]`,
`#[cfg(target_os = "macos")]`, and `#[cfg(not(any(target_os = "linux", target_os = "macos")))]`.
`#[cfg(target_os = "linux")]` guards per-core temperature and governor
(CpuSnapshot) and swap activity (MemSnapshot, `/proc/vmstat`). Thread
enumeration is guarded for both Linux (`/proc/<pid>/task/`) and macOS (`libproc`).
Package temperature is shown on Linux and macOS (`macos::package_temp`, read every
10 s; ARCHITECTURE.md compares it with btop's approach).
- Logs go to `~/.local/share/dreidel/dreidel.log` on Linux and
`~/Library/Application Support/dreidel/dreidel.log` on macOS (never stderr —
would corrupt the TUI).
- Config file: `~/.config/dreidel/config.toml` (TOML, all fields optional with
serde defaults).
- Process flat view shows **processes only** — threads are excluded. Threads
appear as children of their owning process in tree view only. `k` on a thread
row targets the owning process.
- Disk compact view shows: device name, mount point, total size, free space,
%used, %free; narrower panels drop trailing columns (%free, then %used, then
free space). Read/write rate history is available in the per-device detail
view.
