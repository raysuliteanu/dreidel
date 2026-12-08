# dreidel User Guide

A complete reference for every feature, keyboard shortcut, and
configuration option in dreidel.

---

## Table of Contents

1. [Interface Overview](#1-interface-overview)
2. [Keyboard Reference](#2-keyboard-reference)
3. [Components](#3-components)
   - [CPU](#31-cpu)
   - [Network](#32-network)
   - [Disk](#33-disk)
   - [Process](#34-process)
   - [Status Bar](#35-status-bar)
   - [Help Overlay](#36-help-overlay)
4. [Fullscreen Mode](#4-fullscreen-mode)
5. [Layouts](#5-layouts)
6. [Themes](#6-themes)
7. [CLI Reference](#7-cli-reference)
8. [Configuration File](#8-configuration-file)
9. [Troubleshooting](#9-troubleshooting)
10. [Platform Notes](#10-platform-notes)

---

## 1. Interface Overview

dreidel divides the terminal into panels. Each panel hosts one
component (CPU, Network, Disk, or Process). A status bar sits at
the top (or bottom) summarising uptime, CPU mode breakdown, task
counts, and RAM/swap detail.

```
┌─ hostname ─────────────────────────────────────── uptime · load avg · time ┐
│  5.2% user  0.2% sys  0.0% nice  84.8% idle  9.8% iowait  …               │
│  tasks  312 total  3 running  280 sleeping  0 stopped  0 zombie             │
│  [████████░░░░░░░░░░░░] RAM 4.2G/16G  free 8.1G  buffer/cache 3.4G  …      │
│  [░░░░░░░░░░░░░░░░░░░░] SWAP 0B/4G  free 4G                                │
├─────────────┬─────────────────────────────────────────────────────────────┤
│ [CPU]       │                                                             │
│  cpu00  12% │  PID   NAME             CPU%  MEM%   S                      │
│  cpu01   8% │  1234  firefox          42.1   3.2   R                      │
│  cpu02   3% │   891  code             12.3   2.1   S                      │
│  ...        │   ...                                                       │
├─────────────┤                                                             │
│ Net         │                                                             │
│ ▶ eth0      │                                                             │
│   lo        │                                                             │
├─────────────┤                                                             │
│ Disk        │                                                             │
│   sda  72%  │                                                             │
└─────────────┴─────────────────────────────────────────────────────────────┘
```

**Focus** is indicated by a highlighted border. Press the
component's focus key (`c`, `n`, `d`, `p`) or `Tab`/`Shift+Tab`
to move focus. Most navigation keys only act on the focused
component.

---

## 2. Keyboard Reference

### Global Keys

These work from any component at any time.

| Key             | Action                                      |
| --------------- | ------------------------------------------- |
| `c`             | Focus the CPU panel                         |
| `n`             | Focus the Network panel                     |
| `d`             | Focus the Disk panel                        |
| `p`             | Focus the Process panel                     |
| `Tab`           | Cycle focus forward through visible panels  |
| `Shift+Tab`     | Cycle focus backward through visible panels |
| `f`             | Toggle fullscreen for the focused panel     |
| `?`             | Open/close the help overlay                 |
| `q` / `Esc`     | Quit (or exit fullscreen / close overlay)   |

All focus keys (`c`, `n`, `d`, `p`, `f`, `?`) are remappable in
the [config file](#keybindings).

### CPU Keys

| Key             | Action                                      | Mode        |
| --------------- | ------------------------------------------- | ----------- |
| `↑` / `↓`       | Scroll the per-core view up/down            | Normal      |
| `PageUp` / `PageDown` | Scroll by visible rows minus one      | Normal      |
| `Home` / `End`  | Go to first/last visible row                        | Normal      |
| `Ctrl+Home` / `Ctrl+End` | Go to first/last row overall             | Normal      |
| `/`             | Enter filter mode                           | Normal      |
| Any character   | Append to filter query                      | Filter mode |
| `Backspace`     | Delete last filter character                | Filter mode |
| `Enter`         | Confirm filter and return to normal         | Filter mode |
| `Esc`           | Clear filter and return to normal           | Filter mode |

### Network Keys

| Key             | Action                                                           | Mode        |
| --------------- | ---------------------------------------------------------------- | ----------- |
| `↑` / `↓`       | Move interface selection                                         | List        |
| `PageUp` / `PageDown` | Jump by visible rows minus one                             | List        |
| `Home` / `End`  | Go to first/last visible row                                   | List        |
| `Ctrl+Home` / `Ctrl+End` | Go to first/last row overall                        | List        |
| `Enter`         | Open per-interface graph (auto-enters fullscreen if not already) | List        |
| `/`             | Enter filter mode                                                | List        |
| Any character   | Append to filter query                                           | Filter mode |
| `Backspace`     | Delete last filter character                                     | Filter mode |
| `Enter`         | Confirm filter and return to list                                | Filter mode |
| `Esc`           | Clear filter and return to list                                  | Filter mode |
| `Esc` / `q`     | Close graph and return to list                                   | Detail view |

### Disk Keys

| Key             | Action                                                           | Mode        |
| --------------- | ---------------------------------------------------------------- | ----------- |
| `↑` / `↓`       | Move device selection                                            | List        |
| `PageUp` / `PageDown` | Jump by visible rows minus one                             | List        |
| `Home` / `End`  | Go to first/last visible row                                   | List        |
| `Ctrl+Home` / `Ctrl+End` | Go to first/last row overall                        | List        |
| `Enter`         | Open per-device graph (auto-enters fullscreen if not already)    | List        |
| `/`             | Enter filter mode                                                | List        |
| Any character   | Append to filter query                                           | Filter mode |
| `Backspace`     | Delete last filter character                                     | Filter mode |
| `Enter`         | Confirm filter and return to list                                | Filter mode |
| `Esc`           | Clear filter and return to list                                  | Filter mode |
| `Esc` / `q`     | Close graph and return to list                                   | Detail view |

### Process Keys

| Key             | Action                                               | Mode         |
| --------------- | ---------------------------------------------------- | ------------ |
| `↑` / `↓`       | Move row selection                                   | List         |
| `PageUp` / `PageDown` | Jump by visible rows minus one                 | List         |
| `Home` / `End`  | Go to first/last visible row                           | List         |
| `Ctrl+Home` / `Ctrl+End` | Go to first/last row overall                | List         |
| `Enter`         | Open detailed process info                           | List         |
| `Esc` / `q`     | Close detail / filter / kill dialog; or quit app     | Any          |
| `/`             | Enter filter mode                                    | List         |
| Any character   | Append to filter query                               | Filter mode  |
| `Backspace`     | Delete last filter character                         | Filter mode  |
| `Enter`         | Confirm filter and return to list                    | Filter mode  |
| `s`             | Cycle sort column (left-to-right across visible columns) | List     |
| `S`             | Toggle sort direction (ascending ↔ descending)       | List         |
| `t`             | Toggle tree view (parent/child hierarchy)            | List         |
| `Space`         | Expand/collapse tree node                            | List (tree)  |
| `k`             | Kill selected process (prompts for confirmation); if a thread row is selected in tree view, kills the owning process | List |
| `Tab`           | Toggle focus between Cancel and OK buttons           | Kill confirm |
| `Enter`         | Activate focused button (Cancel or OK)               | Kill confirm |
| `Esc` / `q`     | Cancel kill                                          | Kill confirm |

---

## 3. Components

### 3.1 CPU

The CPU panel shows per-core usage history as a scrolling line
chart. Each core gets its own color, drawn with braille characters
for smooth resolution.

**Compact layout** (left column of sidebar/classic presets):

<!-- screenshot:cpu_compact:begin -->

```
╭ [C]PU ───────────────────────────────────────────────────╮
│                                              │cpu0  42.0%│
│                                              │cpu1  18.0%│
│                                             ⠁│cpu2  75.0%│
│                                              │cpu3   5.0%│
│                                             ⠄│           │
│                                              │           │
│                                             ⠂│           │
│                                             ⠂│           │
╰──────────────────────────────────────────────────────────╯
```

<!-- screenshot:cpu_compact:end -->

- The label column on the right shows the current percentage for
  each core. On Linux, per-core temperatures are shown alongside
  the percentages when sensor data is available.
- The number of visible cores depends on panel height. The default sidebar
  gives CPU first claim on spare rows, with no eight-core cap. Use `↑`/`↓`
  or `PageUp`/`PageDown` to scroll when not all cores fit.
- In narrow panels the chart gives up detail to stay readable.
  First the legend drops the temperatures. When even the
  percentage legend would leave too little room for the graph, the
  legend is dropped and the overall CPU usage is shown in the
  title instead (e.g. `[C]PU 35%`). In tiny panels (very narrow or
  only one or two rows high) the chart is replaced by one text line
  per core with its usage and a small sparkline:

  ```
  │cpu0   42% ▃                │
  │cpu1   18% ▂                │
  ```
- One row per detected GPU appears below the chart (macOS and
  Linux), in both compact and fullscreen views: model name, a
  usage gauge, the usage percentage, and used/total VRAM where the
  driver reports it. macOS GPUs share system memory, so no memory
  figure is shown there. When a driver doesn't report usage the row
  shows `n/a`. Machines with no detected GPU show no rows.

  ```
  │GPU Apple M4 Pro ██                             7%                  │
  │GPU RTX 4070     ███                           12%  1.2 GB / 12.0 GB│
  ```

**Filtering** (`/` when focused):

Press `/` to enter filter mode. The title changes to show the
active query:

```
┌─ [C]PU [/cpu0▌] ───────────────┐
```

Type a substring to narrow which cores are visible (case-insensitive
match against the core label, e.g. `cpu0` matches `cpu0`, `cpu00`,
`cpu01`…). Press `Enter` to keep the filter or `Esc` to clear it.
When a filter is active but not being edited the title shows
`[/query]` without the cursor.

**Fullscreen** (`f` when focused):

- A stats header appears at the top with: CPU brand,
  logical/physical core count, average frequency, temperature
  (Linux; package temperature on Apple Silicon Macs, updated every
  10 s), and CPU governor (Linux).
- All cores are visible and scrollable.

<!-- screenshot:cpu_fullscreen:begin -->

```
╭ [C]PU ───────────────────────────────────────────────────────────────────────╮
│CPU: 35.0%  Brand: Intel(R) Core(TM) i7-9750H CPU @ 2.60GHz  Cores: 4         │
│Freq: 3400 MHz                                                                │
│──────────────────────────────────────────────────────────────────────────────│
│                                                                  │cpu0  42.0%│
│                                                                  │cpu1  18.0%│
│                                                                  │cpu2  75.0%│
│                                                                 ⡀│cpu3   5.0%│
│                                                                  │           │
│                                                                  │           │
│                                                                  │           │
│                                                                  │           │
│                                                                 ⠄│           │
│                                                                  │           │
│                                                                  │           │
│                                                                  │           │
│                                                                 ⠁│           │
│                                                                  │           │
│                                                                 ⠁│           │
╰──────────────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:cpu_fullscreen:end -->

### 3.2 Network

The Network panel lists all interfaces with live RX/TX rates. An
aggregate chart is shown at the top of the panel when there is
enough vertical space to show it without hiding any interfaces.

**List view:**

<!-- screenshot:net_list:begin -->

```
╭ [N]ET ─────────────────────────────────────────────────────────────╮
│Iface                                           TX (B/s)    RX (B/s)│
│eth0                                              1.2 MB      4.8 MB│
│                                                                    │
│                                                                    │
│                                                                    │
│                                                                    │
╰────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:net_list:end -->

When fullscreen or in a wide layout (≥ 100 columns), additional
columns appear: TX packets/sec, RX packets/sec, and IP address.

When the panel is too narrow for both, the aggregate chart and the
per-interface detail chart drop their TX/RX legend so the graph
keeps enough room.

**Filtering** (`/` when focused):

Press `/` to enter filter mode. The title changes to show the query:

```
┌─ [N]ET [/eth▌] ─────────────────────────────────────────────────────────┐
```

Type a substring to narrow the interface list (case-insensitive).
Press `Enter` to keep the filter or `Esc` to clear it.

**Per-interface detail view** (`Enter` on a selected interface):

Pressing `Enter` opens a full-height graph for just that
interface. If the panel isn't already fullscreen, dreidel enters
fullscreen automatically.

```
┌─ eth0 ─────────────────────────────────────────────────────────────────┐
│  TX: 1.2 MB/s   RX: 3.4 MB/s   Pkts TX: 890/s   RX: 1.2k/s             │
│  IP: 192.168.1.42                                                      │
│                                                                        │
│  (full-height TX/RX line chart, up to the last 600 samples)            │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

Two datasets are plotted simultaneously (TX and RX) in distinct
colors. The Y-axis auto-scales to the current peak rate. How much
history is shown depends on the chart width: about two samples per
column, up to the 600 samples dreidel keeps. Press
`Esc` or `q` to return to the list (and exit fullscreen if it was
auto-opened).

### 3.3 Disk

The Disk panel lists storage devices with capacity and usage
information. Usage is color-coded green → orange (≥70%) → red
(≥90%). Read/write rate history is shown in the detail view.

In narrow panels the list drops trailing columns to stay readable: `%Free`
first, then `%Used`, then `Free`. Device, mount point and total size are
always shown.

**List view:**

<!-- screenshot:disk_list:begin -->

```
╭ [D]ISK ────────────────────────────────────────────────────────────╮
│Device Mount                            Size      Free  %Used  %Free│
│sda    /                            500.1 GB  275.1 GB  45.0%  55.0%│
│                                                                    │
│                                                                    │
│                                                                    │
│                                                                    │
╰────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:disk_list:end -->

**Filtering** (`/` when focused):

Press `/` to enter filter mode. The title changes to show the query:

```
┌─ [D]ISK [/sda▌] ──────────────────────────────────────────────────────┐
```

Type a substring to narrow the device list (case-insensitive).
Press `Enter` to keep the filter or `Esc` to clear it.

**Per-device detail view** (`Enter` on a selected device):

Same behavior as Network: pressing `Enter` opens a full-height
read/write graph for the selected device, auto-entering fullscreen
if needed. As with Network, the graph drops its legend when the
panel is too narrow for both. Press `Esc` or `q` to return.

The detail header's **Mount mode** describes the selected filesystem mount,
not whether the physical disk is writable. On modern macOS, the APFS system
snapshot mounted at `/` is read-only, while user data is stored on a separate
writable Data volume, typically mounted at `/System/Volumes/Data`. A
read-write mount does not guarantee write permission for every user or path.

On macOS, APFS disk details include a volume list when metadata is available
and the panel has enough room. It shows each volume’s space consumed and mount
point, with Data volumes first. Container capacity and shared free space are
shown once; they are not separate allocations for each volume. Use `↑` and `↓`
to scroll when not all volumes fit. The compact disk list is unchanged, and the
I/O graph still reports the selected disk’s counters, not per-volume I/O.

### 3.4 Process

The Process panel is a live, sortable, filterable process table.

**Two display modes**, switching automatically based on terminal
width:

| Mode     | Columns                                                   | When                                |
| -------- | --------------------------------------------------------- | ----------------------------------- |
| Normal   | PID · UID · Name · CPU% · MEM · Status | Panel width < 120 columns (UID and Status are hidden in narrow panels) |
| Extended | PID · UID · Name · PR · NI · VIRT · RES · SHR · S · %CPU · %MEM · TIME · Command | Panel width ≥ 120 columns |

In extended view, **Name** shows the short program name even when the
**Command** column is too narrow to show the executable at the end of a long
path. Names use the theme's highlight color. Command shows the command line,
including arguments, as space allows.

<!-- screenshot:process_list:begin -->

```
╭ [P]rocesses ─────────────────────────────────────────────────────────────────────────────────────╮
│PID     UID     Name                                                   CPU%▼   MEM      Status    │
│12345   1000    firefox                                                18.4    3.2%     running   │
│1       0       systemd                                                0.1     0.1%     sleeping  │
│501     1000    bash                                                   0.1     0.0%     sleeping  │
│500     0       sshd                                                   0.0     0.0%     sleeping  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
╰──────────────────────────────────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:process_list:end -->

The UID column shows the process’s real user ID. On macOS, if the usual
process lookup cannot provide it, Dreidel also tries the kernel lookup used
by `ps`. The cell stays blank if neither lookup succeeds.

**Sorting**

Press `s` to cycle through sortable columns in left-to-right
display order. The active sort column shows `▼` (descending) or
`▲` (ascending) in the header. Press `S` to flip direction.
UIDs sort numerically. Blank UIDs come first in ascending order and last
in descending order.

Default sort order is CPU% descending (configurable via
`process.default_sort`).

**Tree view**

Press `t` to toggle between flat list and tree view. In tree
mode, processes are arranged in a parent/child hierarchy with
indentation showing depth. Press `Space` to collapse or expand a
node's children. On Linux, per-process threads appear as children
of their owning process — they are never shown in flat list view.

Pressing `k` on a thread row targets the owning process, not the
thread TID, since threads cannot be killed independently.

To start in tree mode by default, set `show_tree = true` in the
`[process]` config section.

<!-- screenshot:process_tree:begin -->

```
╭ [P]rocesses [tree] ──────────────────────────────────────────────────────────────────────────────╮
│PID     UID     Name                                                   CPU%▼   MEM      Status    │
│1       0       systemd                                                0.1     0.1%     sleeping  │
│12345   1000    ├── firefox                                            18.4    3.2%     running   │
│500     0       └── sshd                                               0.0     0.0%     sleeping  │
│501     1000        └── bash                                           0.1     0.0%     sleeping  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
│                                                                                                  │
╰──────────────────────────────────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:process_tree:end -->

**Filtering**

Press `/` to open the filter prompt. The title bar changes to
show your current query:

```
[P]rocesses [filter: firefox▌]
```

The list updates in real time as you type.

| Input             | Filters by                                       |
| ----------------- | ------------------------------------------------ |
| _(empty)_         | No filter — all processes shown                  |
| `1234`            | Exact PID match                                  |
| `s:sleeping`      | Status substring (case-insensitive)              |
| `firefox`         | Name substring (case-insensitive)                |

Press `Esc` to clear the filter, or `Enter` to keep it and return
to the list.

**Detail view**

Press `Enter` on any process to open a two-column detail inspector:

<!-- screenshot:process_detail:begin -->

```
╭ [P]rocesses ─────────────────────────────────────────────────────────────────────────────────────╮
│ Name:     firefox                                                                                │
│ Command:  firefox                                                                                │
│ Exe:      /usr/bin/firefox                                                                       │
│ CWD:      /home/ray                                                                              │
│ ─────────────────────────────────────────────────────────────────────────────────────────────────│
│ PID             12345                            PPID            1                               │
│ User            1000                             Status          running                         │
│ Type            process                          Session         500                             │
│ CPU             18.4%                            CPU time        2m 03s                          │
│ User CPU        1m 40s                           Sys CPU         0m 23s                          │
│ MEM             3.2% (536.9 MB)                  VIRT            2.1 GB                          │
│ SHR             134.2 MB                         Swap            16.8 MB                         │
│ Threads         42                               FDs             300                             │
│ PR              15                               NI              -5                              │
│ Started         -                                Runtime         1h 00m 00s                      │
│ Minflt          20000                            Majflt          10                              │
│ Vol CS          5000                             Invol CS        250                             │
│ I/O read        0 B                              I/O write       0 B                             │
│ Read calls      5000                             Write calls     2500                            │
│ Read chars      134.2 MB                         Write chars     67.1 MB                         │
│ TTY             136:1                            Root            /                               │
│ GID             1000                             EGID            1000                            │
│ EUID            1000                             Cancelled W     4.1 KB                          │
│                                                                                                  │
│ ─────────────────────────────────────────────────────────────────────────────────────────────────│
│                                           [Esc/q] back                                           │
│                                                                                                  │
│                                                                                                  │
╰──────────────────────────────────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:process_detail:end -->

The left column shows identity, CPU, memory, scheduling, and fault
data; the right column shows corresponding paired fields. Press
`Esc` or `q` to close.

**Killing a process**

Press `k` to kill the selected process. A confirmation dialog
appears with **Cancel** (focused by default) and **OK** buttons.
Use `Tab` to switch focus between buttons. Press `Enter` to
activate the focused button, or `Esc`/`q` to cancel. Confirming
sends `SIGTERM` to the process. If the kill fails (e.g.,
insufficient permissions), an error dialog appears; press `Enter`,
`Esc`, or `Space` to dismiss.

If a thread row is selected in tree view, the confirmation dialog
will name the owning process — killing a thread TID individually
is not supported.

### 3.5 Status Bar

The status bar can be positioned at the `top` (default), `bottom`,
or `hidden` via `--status-bar` or `layout.status_bar` in the
config file.

<!-- screenshot:status_bar:begin -->

```
╭ dev-box ─────────────────────────────────────────────────────────────────────────────────────────╮
│cpu  —                                                                                            │
│█████████████                     RAM 6.0G/16.0G  free 4.0G  buffer/cache 6.0G  available 10.0G   │
╰──────────────────────────────────────────────────────────────────────────────────────────────────╯
```

<!-- screenshot:status_bar:end -->

- **Row 1 — uptime:** system uptime and 1/5/15-minute load averages;
  current time is right-aligned
- **Row 2 — cpu:** aggregate CPU time broken down by mode — user,
  sys, nice, idle, iowait, irq, softirq, steal; Linux-only (shows
  `—` on other platforms until the first delta is available)
- **Row 3 — tasks:** process counts by status — total, running,
  sleeping, stopped, zombie; threads are excluded from the counts
- **Row 4 — RAM:** gauge showing used/total, plus free, buffer/cache,
  and available memory; buffer/cache and available are Linux-only
- **Row 5 — SWAP:** shown only when swap is configured; gauge showing
  used/total plus free; turns orange when any swap is in use

### 3.6 Help Overlay

Press `?` from anywhere to open the help overlay. It shows all
key bindings, the config file path, and the log file path. Press
`?`, `h`, `Esc`, or `q` to close it. The dashboard continues
updating behind the overlay.

---

## 4. Fullscreen Mode

Pressing `f` while any component is focused expands it to fill
the entire terminal. Press `f` again, or `Esc`/`q`, to return to
the normal layout.

Several components also enter fullscreen automatically when you
open a detail view (Network, Disk). In that case, closing the
detail view also exits fullscreen.

**What changes in fullscreen:**

| Component | Fullscreen extras |
| --------- | ----------------- |
| CPU       | Stats header: brand, core count, frequency, temperature (Linux, macOS), governor (Linux) |
| Network   | Per-interface graph replaces the list; extended columns (packets/sec, IP) always visible |
| Disk      | Per-device graph replaces the list |
| Process   | Always uses the extended 12-column layout regardless of terminal width |

---

## 5. Layouts

Select a layout with `--preset <NAME>` or `layout.preset` in the
config file.

### sidebar _(default)_

Narrow left column (CPU, Net, Disk) beside a tall process list.
When all four panels fit, the sidebar reserves each panel’s minimum height
(Disk gets five rows, including its borders and table header). It uses the
remaining rows for CPU cores and GPUs first, then Net interfaces, then Disk
devices. Once they all fit, the Net chart gets room if possible and any
further space goes to the CPU chart.

```
┌─────────────────────────────────────────────────────┐
│ CPU (adaptive height)  │                            │
├────────────────────────┤   Process                  │
│ Net                    │                            │
├────────────────────────┤                            │
│ Disk                   │                            │
└────────────────────────┴────────────────────────────┘
```

### classic

CPU top-left, Disk and Net stacked top-right, Process fills the
bottom.

```
┌─────────────────────────────────────────────────────┐
│ CPU (adaptive height)  │ Disk                       │
│                        ├────────────────────────────┤
│                        │ Net                        │
├────────────────────────┴────────────────────────────┤
│ Process                                             │
└─────────────────────────────────────────────────────┘
```

### dashboard

CPU strip across the top, Disk and Net side-by-side in the middle,
Process fills the bottom.

```
┌─────────────────────────────────────────────────────┐
│ CPU (adaptive height)                               │
├──────────────────────────┬──────────────────────────┤
│ Disk                     │ Net                      │
├──────────────────────────┴──────────────────────────┤
│ Process  (always extended columns — panel is wide)  │
└─────────────────────────────────────────────────────┘
```

### grid

Two-column layout: Disk and Net stacked on the left; CPU and
Process stacked on the right.

```
┌───────────────────────┬─────────────────────────────┐
│ Disk                  │ CPU (adaptive height)       │
├───────────────────────┤                             │
│ Net                   │ Process                     │
└───────────────────────┴─────────────────────────────┘
```

### Slot Overrides

You can reassign which component occupies each slot in the config
file:

```toml
[layout]
preset = "sidebar"
# sidebar slots: left_top, left_bot, left_extra, right
left_top = "net"   # put Net at the top of the left column instead of CPU
```

Available slot names per preset:

| Preset      | Slot names                                      |
| ----------- | ----------------------------------------------- |
| `sidebar`   | `left_top`, `left_bot`, `left_extra`, `right`   |
| `classic`   | `top_left`, `top_right_top`, `top_right_bot`, `bottom` |
| `dashboard` | `top`, `mid_left`, `mid_right`, `bottom`        |
| `grid`      | `grid_left_mid`, `grid_left_bot`, `grid_right_top`, `grid_right_bot` |

### Small Terminals

When the terminal is too small for every panel to be usable, dreidel
drops panels instead of squeezing them. Panels are dropped in this
order: Disk, then Network, then CPU, then Process. The focused panel
is never dropped. Once a panel has been dropped, the remaining panels
are rearranged side by side to fill the space. When only two panels
are left and they do not fit side by side, they are stacked on top of
each other at full width before falling back to a single panel.

Each dropped panel is listed in the status bar's bottom border as a
hint such as `+[D]isk +[N]et` (listed in drop order). Press that panel's focus key to bring
it back. It becomes the focused panel, and another panel is dropped
in its place if needed. Tab and Shift-Tab skip dropped panels.

The smallest supported terminal is 40×10. Below that, dreidel shows
only the message `terminal too small (need 40×10)`. The status bar is
hidden automatically when showing it would leave fewer than 10 rows
for the panels. When the status bar is hidden, the dropped-panel hints
are not shown either.

---

## 6. Themes

| Flag / Config value | Behavior                                                                                  |
| ------------------- | ----------------------------------------------------------------------------------------- |
| `auto` _(default)_  | Queries the terminal background color on startup (OSC 11); falls back to dark if no reply |
| `dark`              | Dark background, vivid colors                                                             |
| `light`             | Light background, muted colors optimized for contrast                                     |

Pass `--theme <VALUE>` on the command line or set `theme` under
`[general]` in the config file. The command-line flag takes
precedence.

---

## 7. CLI Reference

```
dreidel [OPTIONS]
```

| Flag                    | Default                         | Description                                                        |
| ----------------------- | ------------------------------- | ------------------------------------------------------------------ |
| `--theme <THEME>`       | `auto`                          | Color theme: `auto` \| `light` \| `dark`                           |
| `--refresh-rate <RATE>` | `2s`                            | Stats refresh interval, e.g. `500ms`, `1s`                         |
| `--thread-refresh <RATE>` | `5s`                          | Thread enumeration interval (Linux), e.g. `5s`, `10s`             |
| `--preset <LAYOUT>`     | `sidebar`                       | Layout: `sidebar` \| `classic` \| `dashboard` \| `grid`            |
| `--show <COMPONENTS>`   | _(all)_                         | Comma-separated list of components to show: `cpu,net,disk,process` |
| `--hide <COMPONENTS>`   | _(none)_                        | Components to hide (takes precedence over `--show`)                |
| `--status-bar <POS>`    | `top`                           | Status bar position: `top` \| `bottom` \| `hidden`                 |
| `--config <PATH>`       | `~/.config/dreidel/config.toml` | Path to an alternate config file                                   |
| `--init-config`         | —                               | Print a default config template to stdout and exit                 |
| `--detect-theme`        | —                               | Print terminal theme detection diagnostics and exit                |
| `-v` / `-vv`            | —                               | Increase log verbosity (INFO / DEBUG)                              |
| `--help`                | —                               | Show usage and exit                                                |
| `--version`             | —                               | Show version and exit                                              |

**Examples:**

```sh
# Dark theme, half-second refresh, dashboard layout
dreidel --theme dark --refresh-rate 500ms --preset dashboard

# Show only CPU and Process
dreidel --show cpu,process

# Monitor network only (hide everything else)
dreidel --hide cpu,disk,process

# Use an alternate config file
dreidel --config ~/my-dreidel.toml
```

---

## 8. Configuration File

dreidel reads `~/.config/dreidel/config.toml` on startup, on both
Linux and macOS (`$XDG_CONFIG_HOME/dreidel/config.toml` if
`XDG_CONFIG_HOME` is set). All sections and keys are optional; omit
anything to keep the built-in default.

Run `dreidel --init-config` to generate a commented template you
can save and edit.

### \[general\]

```toml
[general]
# Stats refresh interval, e.g. "500ms", "1s", "2s", "1m 30s".
refresh_rate_ms = "2s"

# How often to enumerate per-process threads (Linux only).
# Thread enumeration is expensive; a slower cadence avoids thousands
# of syscalls every tick.
thread_refresh_ms = "5s"

# Color theme: "auto" | "light" | "dark"
theme = "auto"

# Bounded action-channel capacity (internal tuning; rarely needs changing)
channel_capacity = 128
```

### \[layout\]

```toml
[layout]
# Base layout preset: "sidebar" | "classic" | "dashboard" | "grid"
preset = "sidebar"

# Status bar position: "top" | "bottom" | "hidden"
status_bar = "top"

# Which components to show. Omit a component to hide it entirely.
show = ["cpu", "net", "disk", "process"]

# Slot overrides — assign a different component to a named slot.
# Sidebar slots:   left_top, left_bot, left_extra, right
# Classic slots:   top_left, top_right_top, top_right_bot, bottom
# Dashboard slots: top, mid_left, mid_right, bottom
# left_top = "net"
```

### \[process\]

```toml
[process]
# Default sort column.
# Normal view:   "pid" | "name" | "cpu" | "mem" | "status"
# Extended view: also "user" | "priority" | "nice" | "virt"
#                     "res"  | "shr"      | "time"
default_sort = "cpu"

# Default sort direction: "asc" | "desc"
default_sort_dir = "desc"

# Start in tree view (parent/child hierarchy) instead of flat list.
show_tree = false
```

### \[keybindings\]

All keys are single characters. Remapping them does not affect
arrow keys, `Tab`/`Shift+Tab`, or `Esc`.

```toml
[keybindings]
focus_proc = "p"   # Focus Process panel
focus_cpu  = "c"   # Focus CPU panel
focus_net  = "n"   # Focus Network panel
focus_disk = "d"   # Focus Disk panel
fullscreen = "f"   # Toggle fullscreen for focused panel
help       = "?"   # Open help overlay
```

---

## 9. Troubleshooting

| Symptom | Fix |
| ------- | --- |
| Colors look wrong | Use `--theme dark` or `--theme light` to override auto-detection |
| Terminal garbled after exit | Run `reset` or `stty sane` to restore terminal state |
| Help overlay won't close | Press `Esc`, `?`, `h`, or `q` |
| Fullscreen won't exit | Press `f` to toggle, or `Esc`/`q` |
| Config file ignored | Verify path is `~/.config/dreidel/config.toml`; use `--config <path>` to specify an alternate |
| Process list empty | Check that `process` is in `layout.show` and not in `--hide` |
| Filter not matching | Press `/` first to enter filter mode; `Esc` clears the filter (works in CPU, Net, Disk, and Process panels) |
| Can't kill a process | You need to own the process or run dreidel as root; the error dialog will explain |
| High CPU use by dreidel | Increase `--refresh-rate` (default `2s`) to `3s` or more |
| Temperature not shown | Requires a supported CPU sensor on Linux, or an Apple Silicon Mac (package temperature only, appears within a few seconds of startup) |

**Log file:** `~/.local/share/dreidel/dreidel.log` on Linux,
`~/Library/Application Support/dreidel/dreidel.log` on macOS

Run with `-vv` for verbose output when diagnosing unexpected
behavior.

---

## 10. Platform Notes

### macOS

dreidel runs on macOS with collection parity for most metrics. The
following table summarises what is and is not available.

**Available on macOS:**

| Component | Fields populated |
| --------- | ---------------- |
| CPU       | Per-core usage, frequency, brand string, aggregate %, physical core count, CPU mode percentages (user/system/idle/nice), package temperature (Apple Silicon, every 10 s) |
| Memory    | Free, active, inactive, wired, compressed; swap in/out bytes |
| Network   | TX/RX rates, errors, drop counters (TX and RX drops via NET_RT_IFLIST2) |
| Process   | Priority, nice value, TTY, thread count, CPU times, minor/major page faults, aggregate context switches, file descriptor count |

**Not available on macOS (accepted gaps):**

| Field | Reason |
| ----- | ------ |
| Per-core CPU temperature | Apple Silicon die sensors don't map to cores reliably |
| CPU scaling governor | Not applicable on macOS |
| Per-process I/O syscall counts (syscr/syscw) | Not exposed by libproc |
| Per-process shared memory (SHR) | No direct equivalent |
| Per-process swap usage | Deferred — requires an expensive VM region walk |
| Voluntary vs. nonvoluntary context switch split | macOS provides aggregate only |
| CPU iowait / irq / softirq / steal modes | Linux kernel scheduler states; zeroed on macOS |
| Memory Buffers field | No macOS equivalent |

Fields that are unavailable are shown as `—` or `0` in the UI rather
than being omitted entirely, so the layout remains consistent across
platforms.
