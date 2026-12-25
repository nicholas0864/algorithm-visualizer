use std::io::{self, Write};
use std::time::Duration;

use crate::types::{
    format_duration, Category, DatasetConfig, RunRecord, SearchAlgo, SortAlgo, StepFrame,
};

// ANSI helpers
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const BRIGHT_CYAN: &str = "\x1b[96m";
const YELLOW: &str = "\x1b[93m";
const RED: &str = "\x1b[91m";
const MAGENTA: &str = "\x1b[95m";
const BLUE: &str = "\x1b[94m";
const GREEN: &str = "\x1b[92m";
const GRAY: &str = "\x1b[90m";
const BG_CYAN_DARK: &str = "\x1b[46;30m";
const BG_GREEN_DARK: &str = "\x1b[42;30m";

pub struct RenderState<'a> {
    pub cols: usize,
    pub rows: usize,
    pub category: Category,
    pub sort_algo: SortAlgo,
    pub search_algo: SearchAlgo,
    pub config: &'a DatasetConfig,
    pub target: i64,
    pub frame: &'a StepFrame,
    pub step_idx: usize,
    pub total_steps: usize,
    pub delay_ms: u64,
    pub playing: bool,
    pub pure_time: Option<Duration>,
    pub viz_elapsed: Duration,
    pub show_history: bool,
    pub history: &'a [RunRecord],
    pub benchmark_rows: Option<&'a [RunRecord]>,
    pub prompt: Option<(&'a str, &'a str)>,
    pub message: Option<&'a str>,
}

pub fn render(state: &RenderState<'_>) -> io::Result<()> {
    let mut out = String::with_capacity(8192);
    // Home cursor, write full frame using clear-to-eol per line to avoid flicker
    out.push_str("\x1b[H");

    let w = state.cols.clamp(60, 160);
    let inner_w = w.saturating_sub(2);

    // 1. Header bar
    let title = " Algorithm Visualizer (Rust) ";
    let sort_pill = if state.category == Category::Sorting {
        format!("{BG_CYAN_DARK}{BOLD} SORTING {RESET}")
    } else {
        format!("{GRAY} SORTING {RESET}")
    };
    let search_pill = if state.category == Category::Searching {
        format!("{BG_GREEN_DARK}{BOLD} SEARCHING {RESET}")
    } else {
        format!("{GRAY} SEARCHING {RESET}")
    };
    push_line(
        &mut out,
        &format!("{BOLD}{BRIGHT_CYAN}┌{}┐{RESET}", "─".repeat(inner_w)),
    );
    push_line(
        &mut out,
        &format!(
            "{BOLD}{BRIGHT_CYAN}│{RESET}{BOLD}{title}{RESET}  {sort_pill}  {search_pill}{DIM}  (Tab to switch){RESET}"
        ),
    );

    // 2. Algorithm selector row
    let mut algo_row = String::from("│ ");
    match state.category {
        Category::Sorting => {
            for a in SortAlgo::ALL {
                let short = a.name().trim_end_matches(" Sort");
                if a == state.sort_algo {
                    algo_row.push_str(&format!("{BG_CYAN_DARK}{BOLD} {short} {RESET} "));
                } else {
                    algo_row.push_str(&format!("{GRAY}[{short}]{RESET} "));
                }
            }
        }
        Category::Searching => {
            for a in SearchAlgo::ALL {
                let short = a.name().trim_end_matches(" Search");
                if a == state.search_algo {
                    algo_row.push_str(&format!("{BG_GREEN_DARK}{BOLD} {short} {RESET} "));
                } else {
                    algo_row.push_str(&format!("{GRAY}[{short}]{RESET} "));
                }
            }
        }
    }
    push_line(&mut out, &algo_row);

    // Complexity & status line
    let (algo_name, complexity) = match state.category {
        Category::Sorting => (state.sort_algo.name(), state.sort_algo.complexity()),
        Category::Searching => (state.search_algo.name(), state.search_algo.complexity()),
    };
    let status_badge = if state.playing {
        format!("{GREEN}{BOLD}▶ RUNNING{RESET}")
    } else if state.total_steps > 0 && state.step_idx + 1 >= state.total_steps {
        format!("{BRIGHT_CYAN}{BOLD}✓ DONE{RESET}")
    } else {
        format!("{YELLOW}{BOLD}⏸ READY{RESET}")
    };
    push_line(
        &mut out,
        &format!("│ {BOLD}{algo_name}{RESET}  {DIM}{complexity}{RESET}   {status_badge}"),
    );

    // 3. Telemetry & timing row
    let pure_str = state
        .pure_time
        .map(format_duration)
        .unwrap_or_else(|| "—".to_string());
    let viz_str = format_duration(state.viz_elapsed);
    let target_part = if state.category == Category::Searching {
        format!("  Target: {GREEN}{BOLD}{}{RESET}", state.target)
    } else {
        String::new()
    };
    push_line(
        &mut out,
        &format!("{BOLD}{BRIGHT_CYAN}├{}┤{RESET}", "─".repeat(inner_w)),
    );
    push_line(
        &mut out,
        &format!(
            "│ Size: {BOLD}{}{RESET}  Range: {BOLD}{}..={}{RESET}  Dist: {BOLD}{}{RESET}{target_part}  Speed: {BOLD}{} ms/step{RESET}",
            state.frame.data.len(),
            state.config.min_val,
            state.config.max_val,
            state.config.distribution.name(),
            state.delay_ms
        ),
    );
    push_line(
        &mut out,
        &format!(
            "│ Pure Time: {BRIGHT_CYAN}{BOLD}{pure_str}{RESET}  Viz Elapsed: {DIM}{viz_str}{RESET}  Comparisons: {YELLOW}{BOLD}{}{RESET}  Swaps/Writes: {RED}{BOLD}{}{RESET}  Step: {}/{}{}",
            state.frame.stats.comparisons,
            state.frame.stats.swaps + state.frame.stats.writes,
            if state.total_steps == 0 { 0 } else { state.step_idx + 1 },
            state.total_steps,
            if state.frame.found.is_some() {
                format!("  {GREEN}{BOLD}FOUND @ [{}]{RESET}", state.frame.found.unwrap())
            } else {
                String::new()
            }
        ),
    );
    push_line(
        &mut out,
        &format!("{BOLD}{BRIGHT_CYAN}├{}┤{RESET}", "─".repeat(inner_w)),
    );

    // 4. Main content: either History/Benchmark panel OR Bar chart
    // Reserve ~13 lines for chrome/footer/prompt
    let chart_h = state.rows.saturating_sub(14).clamp(6, 24);

    if state.show_history || state.benchmark_rows.is_some() {
        render_table_panel(&mut out, state, chart_h, inner_w);
    } else {
        render_bars(&mut out, state.frame, state.category, state.target, inner_w, chart_h);
    }

    // 5. Note / step explanation line
    push_line(
        &mut out,
        &format!("{BOLD}{BRIGHT_CYAN}├{}┤{RESET}", "─".repeat(inner_w)),
    );
    let note = if let Some(msg) = state.message {
        format!("{YELLOW}{msg}{RESET}")
    } else {
        format!("{DIM}{}{RESET}", state.frame.note)
    };
    push_line(&mut out, &format!("│ {note}"));

    // 6. Legend
    push_line(
        &mut out,
        &format!(
            "│ {CYAN}█{RESET} Normal  {YELLOW}█{RESET} Compare  {RED}█{RESET} Swap  {MAGENTA}█{RESET} Write  {BLUE}█{RESET} Pivot/Probe  {GREEN}█{RESET} Sorted/Found  {GRAY}░{RESET} Out-of-bounds"
        ),
    );

    // 7. Prompt or keybind footer
    if let Some((label, buf)) = state.prompt {
        push_line(
            &mut out,
            &format!("│ {BOLD}{BRIGHT_CYAN}{label}:{RESET} {buf}▌  {DIM}(Enter to apply, Esc to cancel){RESET}"),
        );
    } else {
        push_line(
            &mut out,
            &format!(
                "│ {BOLD}Space{RESET} Run/Pause  {BOLD}n{RESET} Step  {BOLD}←/→{RESET} Algo  {BOLD}Tab{RESET} Mode  {BOLD}r{RESET} New  {BOLD}d{RESET} Dist  {BOLD}s{RESET} Size  {BOLD}v{RESET} Range  {BOLD}c{RESET} Custom  {BOLD}t{RESET} Target  {BOLD}+/-{RESET} Speed  {BOLD}b{RESET} Bench  {BOLD}h{RESET} History  {BOLD}q{RESET} Quit"
            ),
        );
    }
    push_line(
        &mut out,
        &format!("{BOLD}{BRIGHT_CYAN}└{}┘{RESET}", "─".repeat(inner_w)),
    );

    // Clear any leftover lines below
    out.push_str("\x1b[J");

    let mut stdout = io::stdout();
    stdout.write_all(out.as_bytes())?;
    stdout.flush()
}

fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push_str("\x1b[K\r\n");
}

fn render_bars(
    out: &mut String,
    frame: &StepFrame,
    category: Category,
    target: i64,
    inner_w: usize,
    chart_h: usize,
) {
    let data = &frame.data;
    if data.is_empty() {
        for r in 0..chart_h {
            if r == chart_h / 2 {
                push_line(out, &format!("│  {DIM}(Empty dataset){RESET}"));
            } else {
                push_line(out, "│");
            }
        }
        return;
    }

    let plot_w = inner_w.saturating_sub(4).max(10);
    let n = data.len();

    // If too many bars for terminal columns, downsample cleanly for display
    let (display_vals, display_idx_map): (Vec<i64>, Vec<usize>) = if n <= plot_w {
        (data.clone(), (0..n).collect())
    } else {
        let mut vals = Vec::with_capacity(plot_w);
        let mut map = Vec::with_capacity(plot_w);
        for col in 0..plot_w {
            let i = col * n / plot_w;
            vals.push(data[i]);
            map.push(i);
        }
        (vals, map)
    };

    let m = display_vals.len();
    let bar_w = if m * 3 <= plot_w {
        2
    } else {
        1
    };
    let gap = if m * (bar_w + 1) <= plot_w { 1 } else { 0 };
    let show_labels = m <= 24 && bar_w + gap >= 3;

    let bar_rows = if show_labels {
        chart_h.saturating_sub(1).max(4)
    } else {
        chart_h
    };

    let min_v = *data.iter().min().unwrap_or(&0);
    let max_v = *data.iter().max().unwrap_or(&1);
    let floor = if min_v < 0 { min_v } else { 0 };
    let span = (max_v - floor).max(1) as f64;

    for row in (0..bar_rows).rev() {
        let mut line = String::from("│  ");
        let threshold_low = (row as f64) / (bar_rows as f64);
        let threshold_high = ((row + 1) as f64) / (bar_rows as f64);

        for (slot, &val) in display_vals.iter().enumerate() {
            let orig_idx = display_idx_map[slot];
            let norm = ((val - floor) as f64 / span).clamp(0.02, 1.0);

            let (color, is_dim_bg) = bar_style(frame, orig_idx, category, val, target);
            let ch = if norm >= threshold_high {
                "█"
            } else if norm > threshold_low {
                let frac = (norm - threshold_low) / (threshold_high - threshold_low);
                if frac >= 0.75 {
                    "▆"
                } else if frac >= 0.5 {
                    "▄"
                } else if frac >= 0.25 {
                    "▂"
                } else {
                    "▁"
                }
            } else if is_dim_bg {
                "░"
            } else {
                " "
            };

            if ch == " " {
                for _ in 0..bar_w {
                    line.push(' ');
                }
            } else {
                line.push_str(color);
                for _ in 0..bar_w {
                    line.push_str(ch);
                }
                line.push_str(RESET);
            }
            if gap > 0 {
                line.push(' ');
            }
        }
        push_line(out, &line);
    }

    if show_labels {
        let mut labels = String::from("│  ");
        let cell_w = bar_w + gap;
        for &val in &display_vals {
            let s = format!("{val}");
            if s.len() <= cell_w {
                labels.push_str(&format!("{DIM}{s:^cell_w$}{RESET}"));
            } else {
                labels.push_str(&format!("{DIM}{:.cell_w$}{RESET}", s));
            }
        }
        push_line(out, &labels);
    }
}

fn bar_style(
    frame: &StepFrame,
    idx: usize,
    category: Category,
    val: i64,
    target: i64,
) -> (&'static str, bool) {
    if frame.found == Some(idx) {
        return (GREEN, false);
    }
    if let Some((a, b)) = frame.swap {
        if idx == a || idx == b {
            return (RED, false);
        }
    }
    if frame.write == Some(idx) {
        return (MAGENTA, false);
    }
    if let Some((a, b)) = frame.compare {
        if idx == a || idx == b {
            return (YELLOW, false);
        }
    }
    if frame.pivot == Some(idx) {
        return (BLUE, false);
    }
    if frame.sorted_indices.contains(&idx) {
        return (GREEN, false);
    }
    if let Some((lo, hi)) = frame.range {
        if idx < lo || idx > hi {
            return (GRAY, true);
        }
    }
    if category == Category::Searching && val == target {
        return (BRIGHT_CYAN, false);
    }
    (CYAN, false)
}

fn render_table_panel(
    out: &mut String,
    state: &RenderState<'_>,
    chart_h: usize,
    _inner_w: usize,
) {
    let (heading, rows): (&str, &[RunRecord]) = if let Some(b) = state.benchmark_rows {
        ("Benchmark Results (same dataset snapshot, pure execution time — press h or Esc to close)", b)
    } else {
        ("Run History (recent executions — press h or Esc to close)", state.history)
    };

    push_line(out, &format!("│ {BOLD}{BRIGHT_CYAN}{heading}{RESET}"));
    push_line(
        out,
        &format!(
            "│ {BOLD}{:<22} {:<9} {:>6} {:<14} {:>12} {:>10} {:>10}  {}{RESET}",
            "Algorithm", "Mode", "Size", "Distribution", "Pure Time", "Comps", "Swaps/Wr", "Outcome"
        ),
    );

    let max_rows = chart_h.saturating_sub(2);
    if rows.is_empty() {
        push_line(out, &format!("│ {DIM}No runs recorded yet. Press Space to run or b to benchmark.{RESET}"));
        for _ in 0..max_rows.saturating_sub(1) {
            push_line(out, "│");
        }
        return;
    }

    let start = if state.benchmark_rows.is_some() {
        0
    } else {
        rows.len().saturating_sub(max_rows)
    };

    let mut shown = 0;
    for r in rows.iter().skip(start).take(max_rows) {
        let mode = match r.category {
            Category::Sorting => "Sort",
            Category::Searching => "Search",
        };
        let color = if shown == 0 && state.benchmark_rows.is_some() {
            GREEN
        } else {
            ""
        };
        push_line(
            out,
            &format!(
                "│ {color}{:<22} {:<9} {:>6} {:<14} {:>12} {:>10} {:>10}  {}{RESET}",
                r.algo_name,
                mode,
                r.dataset_size,
                r.distribution,
                format_duration(r.pure_time),
                r.comparisons,
                r.swaps_or_writes,
                r.outcome,
            ),
        );
        shown += 1;
    }
    for _ in shown..max_rows {
        push_line(out, "│");
    }
}
