use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crate::algorithms::{benchmark_search, benchmark_sort, trace_search, trace_sort};
use crate::dataset::{generate_dataset, parse_custom_values, parse_range};
use crate::rng::Rng;
use crate::terminal::{read_key, terminal_size, Key, TerminalGuard};
use crate::types::{
    Category, DatasetConfig, Distribution, OpStats, RunRecord, SearchAlgo, SortAlgo, StepFrame,
};
use crate::ui::{render, RenderState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PromptKind {
    Size,
    Range,
    CustomValues,
    Target,
}

impl PromptKind {
    fn label(self) -> &'static str {
        match self {
            PromptKind::Size => "Dataset size (2..500)",
            PromptKind::Range => "Value range (min..max)",
            PromptKind::CustomValues => "Custom values (comma-separated)",
            PromptKind::Target => "Search target value",
        }
    }
}

pub struct App {
    rng: Rng,
    category: Category,
    sort_algo: SortAlgo,
    search_algo: SearchAlgo,
    config: DatasetConfig,
    base_data: Vec<i64>,
    target: i64,
    frames: Vec<StepFrame>,
    step_idx: usize,
    playing: bool,
    delay_ms: u64,
    last_tick: Instant,
    viz_start: Option<Instant>,
    viz_elapsed: Duration,
    pure_time: Option<Duration>,
    history: Vec<RunRecord>,
    show_history: bool,
    benchmark_rows: Option<Vec<RunRecord>>,
    prompt: Option<(PromptKind, String)>,
    message: Option<String>,
}

impl App {
    pub fn new(
        category: Category,
        sort_algo: SortAlgo,
        search_algo: SearchAlgo,
        config: DatasetConfig,
        custom_data: Option<Vec<i64>>,
        custom_target: Option<i64>,
    ) -> Self {
        let mut rng = Rng::from_time();
        let base_data = match custom_data {
            Some(v) if !v.is_empty() => v,
            _ => generate_dataset(&config, &mut rng),
        };
        let target = custom_target.unwrap_or_else(|| {
            base_data[rng.next_u64() as usize % base_data.len()]
        });

        let initial_frame = make_idle_frame(&base_data, "Press Space to run, n to step, or b to benchmark all algorithms.");

        Self {
            rng,
            category,
            sort_algo,
            search_algo,
            config,
            base_data,
            target,
            frames: vec![initial_frame],
            step_idx: 0,
            playing: false,
            delay_ms: 45,
            last_tick: Instant::now(),
            viz_start: None,
            viz_elapsed: Duration::ZERO,
            pure_time: None,
            history: Vec::new(),
            show_history: false,
            benchmark_rows: None,
            prompt: None,
            message: None,
        }
    }

    pub fn run(&mut self) -> io::Result<()> {
        let _guard = TerminalGuard::enter()?;

        loop {
            let (cols, rows) = terminal_size();
            let current_frame = &self.frames[self.step_idx.min(self.frames.len() - 1)];

            if self.playing {
                if let Some(start) = self.viz_start {
                    self.viz_elapsed = start.elapsed();
                }
            }

            let prompt_ref = self.prompt.as_ref().map(|(k, b)| (k.label(), b.as_str()));
            render(&RenderState {
                cols,
                rows,
                category: self.category,
                sort_algo: self.sort_algo,
                search_algo: self.search_algo,
                config: &self.config,
                target: self.target,
                frame: current_frame,
                step_idx: self.step_idx,
                total_steps: self.frames.len(),
                delay_ms: self.delay_ms,
                playing: self.playing,
                pure_time: self.pure_time,
                viz_elapsed: self.viz_elapsed,
                show_history: self.show_history,
                history: &self.history,
                benchmark_rows: self.benchmark_rows.as_deref(),
                prompt: prompt_ref,
                message: self.message.as_deref(),
            })?;

            // Handle playback tick
            if self.playing && self.last_tick.elapsed() >= Duration::from_millis(self.delay_ms) {
                self.advance_step();
                self.last_tick = Instant::now();
            }

            // Poll input
            if let Some(key) = read_key()? {
                if self.handle_key(key) {
                    break;
                }
            } else {
                thread::sleep(Duration::from_millis(12));
            }
        }

        Ok(())
    }

    fn handle_key(&mut self, key: Key) -> bool {
        if key == Key::CtrlC {
            return true;
        }

        // Handle inline prompt input mode
        if let Some((kind, mut buf)) = self.prompt.take() {
            match key {
                Key::Esc => {
                    self.message = Some("Cancelled.".to_string());
                }
                Key::Enter => {
                    self.apply_prompt(kind, &buf);
                }
                Key::Backspace => {
                    buf.pop();
                    self.prompt = Some((kind, buf));
                }
                Key::Char(c) if !c.is_control() => {
                    buf.push(c);
                    self.prompt = Some((kind, buf));
                }
                _ => {
                    self.prompt = Some((kind, buf));
                }
            }
            return false;
        }

        // Close benchmark/history overlay easily with Esc
        if key == Key::Esc && (self.show_history || self.benchmark_rows.is_some()) {
            self.show_history = false;
            self.benchmark_rows = None;
            return false;
        }

        match key {
            Key::Char('q') | Key::Char('Q') => return true,
            Key::Tab => {
                self.category = match self.category {
                    Category::Sorting => Category::Searching,
                    Category::Searching => Category::Sorting,
                };
                self.reset_trace("Switched mode. Press Space to run.");
            }
            Key::Left | Key::Char('k') => {
                self.cycle_algo(-1);
            }
            Key::Right | Key::Char('j') => {
                self.cycle_algo(1);
            }
            Key::Char(' ') | Key::Enter => {
                self.show_history = false;
                self.benchmark_rows = None;
                self.toggle_play();
            }
            Key::Char('n') => {
                self.show_history = false;
                self.benchmark_rows = None;
                if self.pure_time.is_none() || self.frames.len() <= 1 {
                    self.prepare_trace();
                }
                self.playing = false;
                self.advance_step();
            }
            Key::Char('r') => {
                self.regenerate();
            }
            Key::Char('d') => {
                self.config.distribution = self.config.distribution.next_preset();
                self.regenerate();
            }
            Key::Char('s') => {
                self.playing = false;
                self.prompt = Some((PromptKind::Size, self.config.size.to_string()));
                self.message = None;
            }
            Key::Char('v') => {
                self.playing = false;
                self.prompt = Some((
                    PromptKind::Range,
                    format!("{}..{}", self.config.min_val, self.config.max_val),
                ));
                self.message = None;
            }
            Key::Char('c') => {
                self.playing = false;
                self.prompt = Some((PromptKind::CustomValues, String::new()));
                self.message = None;
            }
            Key::Char('t') => {
                self.playing = false;
                self.prompt = Some((PromptKind::Target, self.target.to_string()));
                self.message = None;
            }
            Key::Char('+') | Key::Char('=') | Key::Char(']') => {
                self.delay_ms = match self.delay_ms {
                    0 => 0,
                    1..=5 => 0,
                    6..=20 => self.delay_ms - 5,
                    21..=100 => self.delay_ms - 10,
                    _ => self.delay_ms.saturating_sub(25),
                };
                self.message = Some(format!("Speed set to {} ms/step.", self.delay_ms));
            }
            Key::Char('-') | Key::Char('_') | Key::Char('[') => {
                self.delay_ms = match self.delay_ms {
                    0 => 5,
                    1..=20 => self.delay_ms + 5,
                    21..=100 => self.delay_ms + 10,
                    _ => (self.delay_ms + 25).min(500),
                };
                self.message = Some(format!("Speed set to {} ms/step.", self.delay_ms));
            }
            Key::Char('h') => {
                self.benchmark_rows = None;
                self.show_history = !self.show_history;
            }
            Key::Char('b') => {
                self.playing = false;
                self.run_benchmark();
            }
            _ => {}
        }

        false
    }

    fn cycle_algo(&mut self, dir: isize) {
        match self.category {
            Category::Sorting => {
                let len = SortAlgo::ALL.len() as isize;
                let idx = SortAlgo::ALL
                    .iter()
                    .position(|&a| a == self.sort_algo)
                    .unwrap_or(0) as isize;
                let next = ((idx + dir) % len + len) % len;
                self.sort_algo = SortAlgo::ALL[next as usize];
            }
            Category::Searching => {
                let len = SearchAlgo::ALL.len() as isize;
                let idx = SearchAlgo::ALL
                    .iter()
                    .position(|&a| a == self.search_algo)
                    .unwrap_or(0) as isize;
                let next = ((idx + dir) % len + len) % len;
                self.search_algo = SearchAlgo::ALL[next as usize];
            }
        }
        self.reset_trace("Algorithm selected. Press Space to run.");
    }

    fn toggle_play(&mut self) {
        if self.playing {
            self.playing = false;
            return;
        }
        if self.pure_time.is_none() || self.step_idx + 1 >= self.frames.len() {
            self.prepare_trace();
        }
        self.playing = true;
        self.last_tick = Instant::now();
        if self.viz_start.is_none() {
            self.viz_start = Some(Instant::now());
        }
        self.message = None;
    }

    fn prepare_trace(&mut self) {
        match self.category {
            Category::Sorting => {
                let (frames, pure_time, stats) = trace_sort(self.sort_algo, &self.base_data);
                self.frames = frames;
                self.pure_time = Some(pure_time);
                self.history.push(RunRecord {
                    algo_name: self.sort_algo.name().to_string(),
                    category: Category::Sorting,
                    dataset_size: self.base_data.len(),
                    distribution: self.config.distribution.name().to_string(),
                    pure_time,
                    comparisons: stats.comparisons,
                    swaps_or_writes: stats.swaps + stats.writes,
                    outcome: "Sorted".to_string(),
                });
            }
            Category::Searching => {
                let (frames, pure_time, stats, found) =
                    trace_search(self.search_algo, &self.base_data, self.target);
                self.frames = frames;
                self.pure_time = Some(pure_time);
                self.history.push(RunRecord {
                    algo_name: self.search_algo.name().to_string(),
                    category: Category::Searching,
                    dataset_size: self.base_data.len(),
                    distribution: self.config.distribution.name().to_string(),
                    pure_time,
                    comparisons: stats.comparisons,
                    swaps_or_writes: 0,
                    outcome: match found {
                        Some(i) => format!("Found @ [{i}]"),
                        None => "Not found".to_string(),
                    },
                });
            }
        }
        self.step_idx = 0;
        self.viz_start = Some(Instant::now());
        self.viz_elapsed = Duration::ZERO;
    }

    fn advance_step(&mut self) {
        if self.step_idx + 1 < self.frames.len() {
            self.step_idx += 1;
        } else {
            self.playing = false;
            if let Some(start) = self.viz_start {
                self.viz_elapsed = start.elapsed();
            }
        }
    }

    fn regenerate(&mut self) {
        if self.config.distribution == Distribution::Custom {
            self.config.distribution = Distribution::Random;
        }
        self.base_data = generate_dataset(&self.config, &mut self.rng);
        self.target = self.base_data[self.rng.next_u64() as usize % self.base_data.len()];
        self.reset_trace("Generated new dataset.");
    }

    fn reset_trace(&mut self, msg: &str) {
        self.playing = false;
        self.step_idx = 0;
        self.pure_time = None;
        self.viz_start = None;
        self.viz_elapsed = Duration::ZERO;
        self.benchmark_rows = None;
        let display_data = if self.category == Category::Searching && self.search_algo.requires_sorted() {
            let mut s = self.base_data.clone();
            s.sort();
            s
        } else {
            self.base_data.clone()
        };
        self.frames = vec![make_idle_frame(&display_data, msg)];
        self.message = None;
    }

    fn run_benchmark(&mut self) {
        let mut rows = Vec::new();
        match self.category {
            Category::Sorting => {
                for &algo in &SortAlgo::ALL {
                    let (t, stats, ok) = benchmark_sort(algo, &self.base_data);
                    rows.push(RunRecord {
                        algo_name: algo.name().to_string(),
                        category: Category::Sorting,
                        dataset_size: self.base_data.len(),
                        distribution: self.config.distribution.name().to_string(),
                        pure_time: t,
                        comparisons: stats.comparisons,
                        swaps_or_writes: stats.swaps + stats.writes,
                        outcome: if ok { "Sorted" } else { "ERROR" }.to_string(),
                    });
                }
            }
            Category::Searching => {
                for &algo in &SearchAlgo::ALL {
                    let (t, stats, found) = benchmark_search(algo, &self.base_data, self.target);
                    rows.push(RunRecord {
                        algo_name: algo.name().to_string(),
                        category: Category::Searching,
                        dataset_size: self.base_data.len(),
                        distribution: self.config.distribution.name().to_string(),
                        pure_time: t,
                        comparisons: stats.comparisons,
                        swaps_or_writes: 0,
                        outcome: match found {
                            Some(i) => format!("Found @ [{i}]"),
                            None => "Not found".to_string(),
                        },
                    });
                }
            }
        }
        rows.sort_by_key(|r| r.pure_time);
        self.history.extend(rows.iter().cloned());
        self.benchmark_rows = Some(rows);
        self.show_history = false;
        self.message = Some("Benchmark complete (sorted fastest first).".to_string());
    }

    fn apply_prompt(&mut self, kind: PromptKind, raw: &str) {
        match kind {
            PromptKind::Size => match raw.trim().parse::<usize>() {
                Ok(n) if (2..=500).contains(&n) => {
                    self.config.size = n;
                    self.regenerate();
                    self.message = Some(format!("Dataset size set to {n}."));
                }
                _ => {
                    self.message = Some("Size must be an integer between 2 and 500.".to_string());
                }
            },
            PromptKind::Range => match parse_range(raw) {
                Ok((min_v, max_v)) => {
                    self.config.min_val = min_v;
                    self.config.max_val = max_v;
                    self.regenerate();
                    self.message = Some(format!("Value range set to {min_v}..={max_v}."));
                }
                Err(e) => {
                    self.message = Some(e);
                }
            },
            PromptKind::CustomValues => match parse_custom_values(raw) {
                Ok(vals) => {
                    let min_v = *vals.iter().min().unwrap_or(&0);
                    let max_v = *vals.iter().max().unwrap_or(&1);
                    self.config.size = vals.len();
                    self.config.min_val = min_v;
                    self.config.max_val = max_v;
                    self.config.distribution = Distribution::Custom;
                    self.base_data = vals;
                    self.target = self.base_data[0];
                    self.reset_trace("Loaded custom dataset.");
                    self.message = Some(format!("Loaded {} custom values.", self.base_data.len()));
                }
                Err(e) => {
                    self.message = Some(e);
                }
            },
            PromptKind::Target => match raw.trim().parse::<i64>() {
                Ok(v) => {
                    self.target = v;
                    self.category = Category::Searching;
                    self.reset_trace("Updated search target. Press Space to run.");
                    self.message = Some(format!("Search target set to {v}."));
                }
                Err(_) => {
                    self.message = Some("Target must be a valid integer.".to_string());
                }
            },
        }
    }
}

fn make_idle_frame(data: &[i64], note: &str) -> StepFrame {
    StepFrame {
        data: data.to_vec(),
        compare: None,
        swap: None,
        write: None,
        pivot: None,
        range: None,
        found: None,
        sorted_indices: Vec::new(),
        stats: OpStats::default(),
        note: note.to_string(),
    }
}
