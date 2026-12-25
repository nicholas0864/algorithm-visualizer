# Algorithm Visualizer (Rust)

An interactive terminal searching and sorting algorithm visualizer written in pure Rust (`#![forbid(unsafe_code)]`, zero external dependencies) with customizable datasets and execution time tracking.

## Features

- **7 Sorting Algorithms**: Bubble, Selection, Insertion, Merge, Quick, Heap, and Shell Sort
- **4 Searching Algorithms**: Linear, Binary, Jump, and Interpolation Search (automatically sorts the working view for algorithms that require sorted data)
- **Customizable Datasets**:
  - Editable dataset size (`2..=500` in the TUI, or any size `>= 2` via `--size`)
  - Editable value range including negative numbers (e.g. `-50..50`)
  - Distributions: Random, Nearly Sorted, Reversed, Few Unique
  - Direct custom comma-separated values (`c` in the TUI or `--values`)
  - Editable search target value (`t` in the TUI or `--target`)
- **Time Tracking & Metrics**:
  - Pure algorithm execution time measured with `std::time::Instant` without visualization overhead (`ns` / `µs` / `ms` / `s`)
  - Live visualization elapsed timer during animation playback
  - Comparison, swap/write, and step counters
  - History table (`h`) and one-key benchmark (`b`) comparing algorithms on the exact same dataset snapshot
- **Safe Interactive TUI**:
  - Color-coded bar chart highlighting comparisons, swaps, writes, pivots/probes, sorted/found elements, and out-of-bounds search/partition regions
  - Uses `stty` with a `Drop` guard so your terminal is always restored on exit

## Requirements

- Rust (2021 edition, `cargo`)
- A POSIX terminal (macOS/Linux) with `stty` for the interactive TUI

## Usage

```bash
# Run the interactive visualizer
cargo run --release

# Launch with custom values, target, and algorithm
cargo run --release -- --values "42,7,19,-3,88,12,5,31" --target 19 --algo binary

# Run a headless benchmark across all sorting & searching algorithms
cargo run --release -- --benchmark --size 1000 --range 1..10000
```

### CLI Options

| Flag | Description |
| --- | --- |
| `--size <N>` | Initial dataset size (`>= 2`, default: `28`) |
| `--range <MIN..MAX>` | Value range (e.g. `1..100` or `-50..50`, default: `1..99`) |
| `--values <LIST>` | Custom comma-separated values (e.g. `"42,7,19,3,88"`) |
| `--target <VAL>` | Initial search target value |
| `--algo <NAME>` | `bubble`, `selection`, `insertion`, `merge`, `quick`, `heap`, `shell`, `linear`, `binary`, `jump`, `interpolation` |
| `--benchmark` | Run headless timing benchmark on all algorithms and exit |
| `-h`, `--help` | Show help message |

### Keyboard Controls

| Key | Action |
| --- | --- |
| `Space` / `Enter` | Run or pause visualization |
| `n` | Single-step forward |
| `←` / `→` (or `k` / `j`) | Switch algorithm |
| `Tab` | Switch between Sorting and Searching |
| `r` | Regenerate dataset |
| `d` | Cycle distribution preset |
| `s` | Edit dataset size |
| `v` | Edit value range (`min..max`) |
| `c` | Enter custom comma-separated values |
| `t` | Edit search target value |
| `+` / `-` | Adjust animation speed (`ms/step`) |
| `b` | Benchmark all algorithms in the current mode |
| `h` | Toggle run history table |
| `Esc` | Cancel prompt or close table overlay |
| `q` / `Ctrl-C` | Quit |

## Development

```bash
cargo test
```

Unit tests verify all sorting algorithms across every preset distribution, all searching algorithms for hit and miss cases, custom value/range parsing, and duration formatting.
