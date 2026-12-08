# Architecture

dreidel is a terminal system monitor written in Rust. It uses an async event loop with
a message-passing action bus to decouple data collection from rendering.

## Crate Structure

The crate is a dual lib+bin package:

- `src/lib.rs` — re-exports public modules; used by integration tests and benchmarks
- `src/main.rs` — thin entry point: parses CLI args, loads config, runs `App`

## Key Third-Party Crates

| Crate                            | Purpose                                                                             |
| -------------------------------- | ----------------------------------------------------------------------------------- |
| `ratatui`                        | Terminal UI rendering (widgets, layout, styling)                                    |
| `crossterm`                      | Cross-platform terminal backend (raw mode, alternate screen, mouse, key events)     |
| `tokio`                          | Async runtime; powers the event loop and stats collector                            |
| `tokio-util`                     | `CancellationToken` for clean shutdown of background tasks                          |
| `sysinfo`                        | Cross-platform system metrics: CPU, memory, processes, networks, disks              |
| `procfs`                         | Linux-only `/proc` access for per-process priority, nice, threads, SHR, CPU split, faults, context switches, tty, fd count, and richer I/O; also used for aggregate CPU mode percentages (`/proc/stat`) and memory breakdown (`/proc/meminfo`) shown in the status bar |
| `libproc` / `libc`              | macOS-only; `libproc` provides per-process fd count, priority, nice, tty, thread count, CPU times, and page-fault counters; `libc` is used for network drop counters via `NET_RT_IFLIST2` |
| `clap`                           | CLI argument parsing (derive macro)                                                 |
| `serde` / `toml`                 | Config file deserialization                                                         |
| `jiff`                           | Duration parsing (`"1s"`, `"500ms"`) and local timestamps                           |
| `anyhow`                         | Application-level error context                                                     |
| `strum`                          | Derive `Display`, `EnumString`, `EnumIter` on enums (`ComponentId`, `LayoutPreset`) |
| `dirs`                           | Home and data directory resolution (config path, log file)                          |
| `tracing` / `tracing-subscriber` | Structured logging to `dreidel/dreidel.log` in the platform data dir                |
| `futures`                        | `StreamExt`/`FutureExt` used in the `Tui` event loop                                |
| `insta`                          | Snapshot testing for component `draw()` output                                      |

## Data Flow

```
sysinfo / procfs
      │
      ▼
stats/mod.rs  run_collector()          (own thread, current-thread Tokio runtime)
      │  builds *Snapshot structs
      │  sends Action::*Update variants
      ▼
tokio::mpsc channel  (bounded, capacity from config)
      │
      ▼
App::handle_actions()                  (main async loop)
      │  dispatches to every Component via comp.update(action)
      │  handles UI state (focus, fullscreen, help, quit)
      ▼
App::render()
      │  calls fit_layout() to place visible components (dropping some if too small)
      │  calls comp.draw(frame, rect) for each placed component
      ▼
ratatui Terminal::draw()               (double-buffered, diff-based)
      │
      ▼
crossterm / stdout
```

The stats collector runs on a dedicated OS thread (with its own current-thread
Tokio runtime) and is the sole writer to the channel. `App` is the sole reader. If the channel is full the collector drops the
update (backpressure) rather than blocking the render loop.

## Module Reference

### `src/app.rs` — `App`

The top-level application struct. Owns:

- The `mpsc` action channel (tx + rx)
- All `Component` boxed trait objects
- Focus state (`FocusState::Normal` / `FocusState::FullScreen`)
- Layout preset and visibility set

`App::run()` is the main loop. Each iteration waits (`tokio::select!`) for either
a terminal event (`handle_event`) or a collector action, then `handle_actions`
drains the action queue. There is no render timer: the UI renders on startup
(`Event::Init`), after each `ProcUpdate` (the last action of every collector
batch), on key presses, and on resize — so new data is drawn as soon as it
arrives and no frame is redundant.
`App::render()` calls `render_to()` internally, which accepts any `ratatui::Backend`
— this seam is what allows `TestBackend`-based render tests in `app.rs`.

Key dispatch: the focused component gets first right of refusal on every key event
via `handle_key_event`. If it returns `Ok(None)`, the global handler runs (focus
switching, fullscreen, help, quit). This lets sub-modes inside a component (e.g.
`FilterMode` in the process panel) intercept keys like `Esc` before the global
handler sees them.

### `src/action.rs` — `Action`

The single enum that all app logic communicates through:

- Infrastructure: `Render`, `Quit`, `Suspend`, `Resume`, `Resize`, `ClearScreen`
- UI state: `FocusComponent(ComponentId)`, `ToggleFullScreen`, `ToggleHelp`
- Metric payloads: `CpuUpdate(CpuSnapshot)`, `MemUpdate`, `NetUpdate`, `DiskUpdate`,
  `ProcUpdate`, `SysUpdate` — these carry the snapshot structs from the stats collector
  to every component. `ProcUpdate` holds an `Arc<ProcSnapshot>` so components can
  keep the (large) snapshot without deep-copying it

`Action` derives `Clone` for cases where the app needs to re-queue an action (e.g.
`Render`). It is **not** cloned to fan-out to components — `App::handle_actions` passes
`&action` to each component's `update` method. The enum is not serializable; it uses `strum::Display`
for debug/logging purposes only.

### `src/tui.rs` — `Tui`

Wraps the `ratatui::Terminal` and owns the crossterm event loop Tokio task.
Handles alternate screen, raw mode, mouse capture, and clean teardown.
`Tui::next_event()` is how `App::run` reads the next input event.

### `src/layout.rs` — `LayoutPreset` / `SlotId` / `SlotMap`

The layout engine. `LayoutPreset` has four variants:

- `Sidebar` (default) — 35% left column (CPU / Net / Disk), 65% right (Process)
- `Classic` — top 45% split left/right, bottom 55% for Process
- `Dashboard` — CPU full-width top, two small panels mid, Process fills rest
- `Grid` — two equal columns, each split in two

`LayoutPreset::compute(area, overrides, hints) → SlotMap` maps each `SlotId` to a
`(ComponentId, Rect)` pair. `LayoutHints` carries preferred heights from components.
For the default Sidebar slots, the compact height hints reflect matching cores,
interfaces, and devices (using the frozen compact filter behind fullscreen). The
left column reserves each panel’s minimum, then allocates rows to CPU (including
GPU rows), Net, and Disk in that order. Any surplus goes to the Net chart if it
fits whole, then to the CPU chart. `SlotOverrides` allows individual slots to be
reassigned to a different component via config.

`fit_layout(preset, area, overrides, hints, visible, focused) → FitResult` is what
`App::render_to()` calls each frame. With all four components visible it tries the
preset; with fewer it uses `compute_adaptive`. If any placed rect is below its
`ComponentId::min_size()`, a component is dropped in `DROP_ORDER` (Disk, Net, Cpu,
Process — never the focused one) and the rest are re-laid out adaptively, until all
fit or one remains. Side-by-side is preferred while it fits: only when two
components remain and the adaptive split fails does it try stacking them vertically
at full width (`compute_stacked`: CPU at its preferred height, Net/Disk at their
minimum height, Process taking the rest) before the final drop. `FitResult { placed, dropped }` drives drawing, `App::rendered_ids`
(Tab cycling) and `App::dropped_ids` (focus keys still accepted; shown as `+[X]name`
hints in the status bar's bottom border). A component that a slot override leaves
without a slot stays hidden and is not reported as dropped.

Before layout, `render_to()` checks the terminal against `MIN_TERMINAL` (40×10):
below it only a centered "terminal too small" message is drawn. The status bar is
auto-hidden when it would leave fewer than 10 rows for the panels.

`split_status_bar(area, pos, height)` carves the status bar rect from the total
terminal area. The height argument is supplied by `StatusBarComponent::preferred_height()`,
which returns 6 (4 content rows + 2 border) when no swap is configured, or 7 when
swap is present — so the SWAP gauge row appears only when relevant.

### `src/components/mod.rs` — `Component` trait

Every panel implements:

```rust
fn set_focused(&mut self, focused: bool) {}          // called before every render
fn preferred_height(&self) -> Option<u16> { None }   // layout hint
fn sidebar_height(&self) -> Option<u16>              // compact sidebar data height
fn handle_key_event(&mut self, key) -> Result<Option<Action>>
fn update(&mut self, action: &Action) -> Result<Option<Action>>
fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()>
```

Note that `update` receives `&Action` — the action is not cloned per component.

#### Fullscreen state isolation

The App renders every visible component in the compact sidebar layout first, then
renders the fullscreen-focused component again as a modal overlay in the same frame.
Because both passes call the same component instance, a two-part mechanism prevents
fullscreen interactions (navigation, sort, filter) from affecting the compact sidebar.

**Part 1 — save-and-restore on enter/exit:**

- On `Action::ToggleFullScreen` while entering: a `compact_snapshot` struct is frozen,
  capturing selection index, filter string, sort state, sub-mode, and (for Process)
  the displayed row list.
- On `Action::ToggleFullScreen` while exiting, or on `set_focused(false)` mid-fullscreen:
  the snapshot is restored and cleared, returning the component to its pre-fullscreen state.

**Part 2 — render-time isolation via `begin_overlay_render()`:**

`App::render()` calls `comp.begin_overlay_render()` immediately before the fullscreen
overlay draw. Components set a one-shot `rendering_as_overlay: bool` flag in that
method. Inside `draw()`, the flag is consumed:

- `is_fullscreen=true, rendering_as_overlay=false` → compact background pass:
  component temporarily swaps in snapshot state, calls `draw()` with `is_fullscreen=false`
  (which prevents re-entry and disables overlay-only rendering features), then restores
  live state. The compact sidebar always shows frozen pre-fullscreen content.
- `is_fullscreen=true, rendering_as_overlay=true` → overlay pass: component renders
  normally with live state, showing the current fullscreen view to the user.

Key events are not involved in this isolation: `App::handle_event` already dispatches
key events only to the focused component, which is the fullscreen modal when active.
The compact "view" never receives key events during fullscreen; it only needs render
isolation, which Part 2 provides.

The snapshot covers all mutable UI state the user can change during fullscreen.
This keeps the compact sidebar pixel-identical to how it was before the overlay
was opened.

`ComponentId` is a `strum`-derived enum with `#[strum(serialize_all = "lowercase")]`;
the lowercase string representations (`"cpu"`, `"mem"`, `"net"`, `"disk"`,
`"process"`) are what appear in config and CLI flags.

#### Shared view utilities

`src/components/mod.rs` also exports shared types used by the Net and Disk panels:

- **`ListView`** — the three-state view enum (`List`, `Filter { input }`, `Detail { name }`)
  shared by `NetComponent` and `DiskComponent` instead of per-component duplicates
- **`FilterEvent`** — result of a filter-mode keypress (`Clear`, `Commit`, `Update(String)`,
  `Ignored(String)`)
- **`FilterInput`** — stateless struct; `FilterInput::handle_key(input, key) → FilterEvent`
  is the shared filter key handler used by Net, Disk, and CPU panels
- **`handle_detail_key(key, is_fullscreen, view)`** — shared helper for the Detail arm:
  Esc/q/Q returns to `ListView::List` (toggling fullscreen if active), all other keys
  are swallowed
- **`panel_block(focus_key, rest, palette, focused)`** — shared rounded border/title builder
  used by the CPU, Net, Disk and Process panels

### `src/components/chart.rs` — `HistoryChart` widget

A reusable right-aligned braille line chart with a right-side legend column,
shared by the CPU, Net, and Disk panels. Implements `ratatui::widgets::Widget`
so it can be used with `frame.render_widget()`.

The widget handles:

1. **Visible window and right-alignment** — `visible_window(area_width, legend_width,
   history_len)` sizes the plotted window to about two samples per graph column
   (braille cells are two dots wide), clamped to `[1, history_len]`; panels retain
   `HISTORY_LEN` (600) samples. Only the last `window` samples are plotted, shifted
   so the newest sits at the right edge of the graph (`x = window`).
2. **Braille rendering** — each series is drawn as a `GraphType::Line` with
   `Marker::Braille` for high-density sparklines.
3. **Area splitting** — the widget splits its area into graph + legend using
   `Layout::horizontal` with `Constraint::Fill(1)` + `Constraint::Length(legend_width)`.
   `legend_width(0)` means no legend or separator: the graph spans the full area
   (used by narrow panels; `legend_fits` decides whether a legend leaves at least
   `MIN_GRAPH_W` graph columns).
4. **Legend separator** — a `Borders::LEFT` block between graph and legend acts as
   the y-axis line.
5. **Anchored legend entries** — `LegendEntry` items are placed at `Top` (stacks
   downward), `Center` (vertical midpoint), or `Bottom` (stacks upward) positions
   using direct `buf.set_span()` calls.

Builder API: `HistoryChart::new(history_len)` followed by `.series()`, `.y_bounds()`,
`.legend_width()`, `.legend()`, `.border_style()`, `.axis_style()`.

### `src/components/` — Panels

| File             | Component            | Key behaviour                                                    |
| ---------------- | -------------------- | ---------------------------------------------------------------- |
| `cpu.rs`         | `CpuComponent`       | Per-core line chart + aggregate gauge; per-core temps on Linux; one usage-gauge row per GPU; reports `preferred_height` |
| `net.rs`         | `NetComponent`       | Per-interface RX/TX table; uses shared `ListView` + `FilterInput` |
| `disk.rs`        | `DiskComponent`      | Per-device capacity/usage table (mount, size, free, %used/%free); detail view shows read/write rate graph; uses shared `ListView` + `FilterInput` |
| `process/mod.rs` | `ProcessComponent`   | Sortable, filterable process table; flat view shows processes only (threads excluded); tree view shows threads as children of their owning process; `k` on a thread row kills the owning process |
| `status_bar.rs`  | `StatusBarComponent` | Top/bottom strip: uptime/load/time · CPU mode breakdown · task counts · RAM/SWAP gauges with free/buffer/cache/available detail |
| `help.rs`        | `HelpComponent`      | Full-screen overlay listing all keybindings                      |

#### `ProcessComponent` state machine

The process panel has an explicit `ProcessState` enum:

- `NormalList` — default scrollable table
- `FilterMode { input }` — incremental filter bar, `Esc` returns to `NormalList`
- `DetailView { pid }` — expanded single-process view rendered as a two-column name/value inspector
- `KillConfirm { pid, name }` — confirmation dialog before sending `SIGTERM`
- `KillError { message }` — error dialog if kill fails

Sorting (`process/sort.rs`) and filtering (`process/filter.rs`) are in separate
submodules. The set of sortable columns changes between compact (< 120 cols) and
wide layouts, and `is_wide_layout` is stored in the component so key handlers use
the correct column order. In wide layouts, Name sorts by process name; Command
shows the command line without adding a second name-sort target.

### `src/stats/`

#### `stats/mod.rs` — Collector

`spawn_collector(tx, token, refresh_ms, thread_refresh_ms)` spawns a
`stats-collector` OS thread that runs `run_collector` on a current-thread Tokio
runtime. A dedicated thread is required because `sysinfo::Gpus` is not `Send` on
Linux (it holds `dlopen`ed NVML/Vulkan handles), and it also keeps sysinfo's
blocking refreshes off the main runtime's workers. The collector runs two
`tokio::time::interval` timers:

- **Fast interval** (`refresh_ms`, default 2s) — refreshes `sysinfo::System`,
  `Networks`, `Disks`, `Components` (Linux; on macOS the temperature sensors
  are read every 10 s instead — see "CPU temperature on macOS"), and `Gpus`, then builds and sends six
  `Action::*Update` variants. Process data includes the full process list but
  *not* per-process threads. Disk I/O counters are refreshed per disk every
  tick; the disk list and total/free space are refreshed every
  `DISK_STORAGE_REFRESH` (10s), since a full `Disks` refresh re-enumerates
  volumes (and on macOS queries CacheDelete for purgeable space). `ProcUpdate`
  is sent last so `App` can render once per complete batch. The first tick runs
  immediately after initialization; the second is pulled forward to
  `MINIMUM_CPU_UPDATE_INTERVAL + 100ms` so real CPU percentages appear well
  before a full refresh interval at startup.
- **Slow interval** (`thread_refresh_ms`, default 5s) — only enumerates threads
  for every process (`/proc/<pid>/task/` on Linux, `libproc` on macOS) against
  the process list from the last fast refresh; it does not refresh or publish
  anything else. The resulting thread entries are cached and merged into every
  subsequent `ProcUpdate` on the fast cadence.

This dual-interval design avoids thousands of `/proc` syscalls on every tick while
still keeping thread data visible in the UI.

`System` is refreshed with `refresh_specifics` rather than `refresh_all`, to exclude
per-process GPU stats: with sysinfo's `gpu` feature enabled, `refresh_all` would
walk `/proc/<pid>/fd` for every process on every tick, for data nothing displays.

**GPU** (cfg-free) — `build_gpus` maps each `sysinfo::Gpu` to a `GpuInfo` (model,
usage, used/total VRAM) in `CpuSnapshot::gpus`. sysinfo reads IOKit
`IOAccelerator` on macOS (usage only; memory is always `None` because the GPU
shares system memory) and sysfs, NVML, or Vulkan on Linux. If GPU enumeration
fails, the collector logs a warning and `gpus` stays empty.

Platform-specific metrics are collected behind three-way `cfg` guards:
`linux` / `macos` / `not(any(linux, macos))`. The third arm provides
zero/`None` stubs so the crate compiles on other Unix targets without
any collection logic.

**Linux** (`#[cfg(target_os = "linux")]`):

- **Status bar** — aggregate CPU mode percentages (user/sys/nice/idle/iowait/irq/softirq/steal)
  computed from `/proc/stat` jiffy deltas stored in `prev_cpu_total` between ticks;
  RAM free/buffers/cached/available from `/proc/meminfo` via `procfs::Meminfo`.
- **Per-process** — priority, nice, threads, SHR, CPU user/system split, page faults,
  context switches, tty, swap bytes, fd count, and `/proc/<pid>/io` counters from `procfs`.
- **Sensors** — package and per-core temperatures from hwmon (via `sysinfo`), mapped to
  logical cores through `/sys/devices/system/cpu/cpuN/topology/core_id`.
- **Swap I/O** — cumulative swap-in/out bytes from `/proc/vmstat`.
- **Thread enumeration** — per-process threads enumerated via `/proc/<pid>/task/` on the slow interval.

Per-core temperatures are mapped from physical core sensors (coretemp hwmon
labels like "Core 0") to logical core indices via
`/sys/devices/system/cpu/cpuN/topology/core_id`. Hyperthreaded siblings share
their physical core's temperature reading.

**macOS** (`#[cfg(target_os = "macos")]`) — implemented in `src/stats/macos.rs`:

- **Status bar** — CPU mode percentages (user/sys/nice/idle) from `host_cpu_load_info`;
  memory pressure fields (active, inactive, wired, compressed) from `host_vm_info64`.
- **Per-process** — priority, nice, tty, thread count, CPU user/system times, minor/major
  page faults, aggregate context switches, and open fd count via `libproc`.
- **Network** — TX and RX drop counters collected via the `NET_RT_IFLIST2` sysctl using `libc`.
- **Thread enumeration** — per-process threads enumerated via `libproc::listpidthreads` on
  the slow interval.
- **CPU temperature** — package temperature only, from Apple Silicon thermal sensors via
  `sysinfo::Components`; see below.
- Fields with no macOS equivalent (SHR, per-process swap, voluntary/nonvoluntary context
  switch split, I/O syscall counts, per-core CPU temperatures, scaling governor) are set to
  zero or `None`.

##### CPU temperature on macOS

`sysinfo::Components` on Apple Silicon reads the IOHIDEventSystem thermal sensors
(vendor usage page `0xFF00`, usage 5) — the same source btop uses. Labels are
opaque; on an M4 Pro there are 24 sensors: `PMU tdie1`–`tdie14` (die, ~30 °C idle),
`PMU tdev1`–`tdev8` (one reads −9201 °C), `PMU tcal` (a constant ~52 °C) and
`NAND CH0 temp` (SSD). None match the Linux label matching ("package", "Core N").

`macos::package_temp` derives one value, and `run_collector` reads the sensors every
`MACOS_TEMP_REFRESH` (10 s), after publishing a batch so the read never delays data.
How this compares with btop 1.4.x (`src/osx/sensors.cpp`, `btop_collect.cpp`), in case
the approach should change later:

| | dreidel | btop |
| --- | --- | --- |
| Sensor source (Apple Silicon) | IOHID thermal sensors via `sysinfo::Components` | Same, via its own `IOHIDEventSystemClient` code |
| Sensor source (Intel Macs) | Same `Components` path; no direct SMC reads (untested on Intel) | Falls back to SMC keys `TC0P` (package) and `TC{n}c`/`TC{n}C` (per core) |
| Valid readings | `0 < t < 150` °C | `0 < t < 150` °C |
| Package temperature | Average of the first non-empty group: `eACC*`/`pACC*`, then `PMU tdie*`, then `SOC MTR Temp Sensor*` | Same groups, same order, average |
| Per-core temperatures | Not shown on macOS | `PMU tdie*` sorted by index, assigned proportionally (`core × sensors / cores`); its source calls the mapping a guess |
| Read frequency | Every 10 s on the collector thread (~90–110 ms blocking IPC per read) | Every refresh, asynchronously; shows the previous read's result |

To switch to btop's behavior: per-core values can be built from the same `Components`
iteration (sort `PMU tdie*` by numeric suffix, map proportionally into
`per_core_temp`, and enable the per-core legend in `cpu.rs` for macOS); per-refresh
reads mean lowering `MACOS_TEMP_REFRESH` (each read is ~0.3% CPU at a 2 s refresh on
an M4 Pro when done every 10 s, so expect several times that per refresh).

On macOS, `stats/apfs.rs` joins `diskutil apfs list -plist` (container capacity
and volume usage) with `diskutil list -plist` (mount paths, including mounted
snapshots). A background worker refreshes this metadata on the disk-storage
cadence without blocking regular sampling. Disk snapshots attach the matching
container by mount path for detail rendering only; `sysinfo` still supplies the
compact list and I/O counters. If metadata is unavailable the standard detail
view still works.

Process snapshots combine cross-platform `sysinfo` fields (name, cmdline, RSS,
virtual memory, start/runtime, executable path, cwd, root, user/group IDs,
session ID, and cumulative disk I/O bytes) with platform-specific fields.
On macOS, when `sysinfo` lacks a real UID, `libproc` queries
`sysctl(KERN_PROC_PID)` as a fallback for both processes and thread entries;
a failed lookup leaves the UID blank.
The process detail modal currently surfaces the highest-value per-process fields in
two columns: identity, CPU, memory, runtime, filesystem paths, scheduling,
fault counters, context switches, descriptor count, and detailed I/O counters.

#### `stats/snapshots.rs` — Snapshot structs

Plain data structs — no logic, only fields. Each has a `.stub()` constructor used
in tests to avoid depending on the live stats collector. The structs are:

`SysSnapshot`, `CpuSnapshot` (includes `per_core_temp`, `package_temp`, and
`cpu_modes: Option<CpuModes>` — on Linux `CpuModes` carries eight per-mode
percentages from `/proc/stat` deltas; on macOS four modes from
`host_cpu_load_info`; on other platforms `None`), `MemSnapshot` (includes
`ram_free`, `ram_buffers`, `ram_cached`, `ram_available` from `/proc/meminfo` on
Linux; `ram_active`, `ram_inactive`, `ram_wired`, `ram_compressed`,
`swap_in_bytes`, `swap_out_bytes` on macOS), `NetSnapshot` / `InterfaceSnapshot`
(includes `tx_drop` and `rx_drop` on Linux and macOS),
`DiskSnapshot` / `DiskDeviceSnapshot`, `ProcSnapshot` / `ProcessEntry` / `ProcessStatus`.

`ProcessEntry` now includes both list-view fields and detail-only fields. The list
uses a compact subset for table rendering and sorting; the detail inspector reads the
same cached `ProcessEntry` and renders additional metadata such as `exe`, `cwd`,
`root`, effective IDs, session ID, tty, user/system CPU time split, minor/major
faults, context-switch counters, open file-descriptor count, swap usage, and
`/proc/<pid>/io` syscall and character-byte counters.

### `src/config.rs` — `Config`

Loaded from `config::default_config_path()`: `$XDG_CONFIG_HOME/dreidel/config.toml`,
else `~/.config/dreidel/config.toml`, on every platform (not
`dirs::config_dir()`, which is `~/Library/Application Support` on macOS). All fields have serde defaults
so a missing file is fine. Sub-structs:

- `GeneralConfig` — `refresh_rate_ms` (duration string, parsed by
  `config::parse_duration_ms`), `thread_refresh_ms` (same, default 5s), `theme`, `channel_capacity`
- `LayoutConfig` — `preset`, `status_bar` position, `show` component list, per-slot
  overrides
- `ProcessConfig` — `default_sort`, `default_sort_dir`, `show_tree`
- `KeyBindings` — all focus/action keys as `char` fields

### `src/theme.rs` — `Theme` / `ColorPalette`

`Theme` is a three-variant enum (`Auto`, `Light`, `Dark`). `Theme::palette()` returns
a `ColorPalette` with named semantic roles: `fg`, `bg`, `border`, `accent`, `warn`,
`critical`, `dim`, `highlight`. All components receive a cloned `ColorPalette` at
construction time; they do not query a global.

### `src/cli.rs` — CLI

`clap` derive-based struct. Flags:

- `--config <path>` — override config file location
- `--init-config` — print the default config template and exit
- `--detect-theme` — print terminal theme detection diagnostics and exit
- `--theme <THEME>` — override color theme (`auto`, `light`, `dark`)
- `--refresh-rate <RATE>` — override refresh interval (e.g. `500ms`, `2s`)
- `--thread-refresh <RATE>` — override thread enumeration interval (e.g. `5s`, `10s`)
- `--preset <LAYOUT>` — override layout preset (`sidebar`, `classic`, `dashboard`, `grid`)
- `--status-bar <POS>` — override status bar position (`top`, `bottom`, `hidden`)
- `--show` / `--hide` — override which components are visible (comma-separated
  `ComponentId` strings)
- `-v` / `--verbose` — increase log verbosity (`-v` = info, `-vv` = debug)

## Testing

Tests live in two places:

1. **Inline `#[cfg(test)]` modules** — unit tests in the same file as the code.
   Snapshot structs have `.stub()` constructors so tests never touch the live
   stats collector.

2. **`tests/snapshots.rs`** — integration-style tests that call `comp.draw()` on a
   `ratatui::backend::TestBackend` and assert the rendered buffer with
   `insta::assert_snapshot!`. Snapshots live in `src/components/snapshots/`.

To regenerate snapshots after an intentional rendering change:

```bash
INSTA_UPDATE=always cargo test
```

## Adding a New Component

1. Create `src/components/mywidget.rs` and implement the `Component` trait.
2. Add a `MyWidget` variant to `ComponentId` in `src/components/mod.rs`.
3. Register the component in `App::new()` in `src/app.rs`.
4. Add a `SlotId` variant and wire it into at least one `LayoutPreset` in
   `src/layout.rs`.
5. If the component needs data, add an `Action::MyWidgetUpdate(MySnapshot)` variant
   to `src/action.rs` and build the snapshot in `src/stats/mod.rs`.
6. Add a `.stub()` constructor to the snapshot struct and write snapshot tests.

## Conventions

### Unit system for byte formatting

All byte-formatting helpers (`fmt_rate_col`, `fmt_bytes`, and related functions)
use **SI / decimal units** (1 KB = 1,000 bytes, 1 MB = 1,000,000 bytes, etc.)
with conventional SI labels (`B`, `KB`, `MB`, `GB`, `TB`). This matches the
convention used by `sysinfo` and is consistent across the entire codebase —
network rates, disk rates, memory amounts, and process I/O all use the same
divisors.

If a future change switches to binary units (1 KiB = 1,024 bytes), it should
be done codebase-wide and the labels should change to `KiB`/`MiB`/`GiB`/`TiB`
to avoid ambiguity.

## Logging

All log output goes to `dreidel/dreidel.log` under the platform data directory
(`dirs::data_dir()`: `~/.local/share` on Linux, `~/Library/Application Support` on
macOS) via `tracing`. Nothing
is written to stderr — stderr would corrupt the alternate-screen TUI.
