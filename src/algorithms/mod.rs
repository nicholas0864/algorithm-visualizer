pub mod searching;
pub mod sorting;

use std::hint::black_box;
use std::time::{Duration, Instant};

use crate::types::{OpStats, SearchAlgo, SortAlgo, StepFrame};

pub const MAX_TRACE_FRAMES: usize = 4000;

pub fn trace_sort(algo: SortAlgo, input: &[i64]) -> (Vec<StepFrame>, Duration, OpStats) {
    let mut pure_data = input.to_vec();
    let mut pure_stats = OpStats::default();
    let start = Instant::now();
    sorting::sort_pure(algo, &mut pure_data, &mut pure_stats);
    let pure_time = start.elapsed();
    black_box(&pure_data);

    let mut frames = Vec::new();
    let mut trace_data = input.to_vec();
    let mut trace_stats = OpStats::default();
    let truncated = sorting::sort_trace(algo, &mut trace_data, &mut trace_stats, &mut frames);
    if truncated {
        frames.push(StepFrame {
            data: pure_data,
            compare: None,
            swap: None,
            write: None,
            pivot: None,
            range: None,
            found: None,
            sorted_indices: (0..input.len()).collect(),
            stats: pure_stats.clone(),
            note: format!(
                "Trace capped at {MAX_TRACE_FRAMES} frames; jumped to sorted result (pure timing is exact)."
            ),
        });
    }

    (frames, pure_time, pure_stats)
}

pub fn benchmark_sort(algo: SortAlgo, input: &[i64]) -> (Duration, OpStats, bool) {
    let mut data = input.to_vec();
    let mut stats = OpStats::default();
    let start = Instant::now();
    sorting::sort_pure(algo, &mut data, &mut stats);
    let elapsed = start.elapsed();
    let is_sorted = data.windows(2).all(|w| w[0] <= w[1]);
    black_box(&data);
    (elapsed, stats, is_sorted)
}

pub fn trace_search(
    algo: SearchAlgo,
    input: &[i64],
    target: i64,
) -> (Vec<StepFrame>, Duration, OpStats, Option<usize>) {
    let work: Vec<i64> = if algo.requires_sorted() {
        let mut s = input.to_vec();
        s.sort();
        s
    } else {
        input.to_vec()
    };

    let mut pure_stats = OpStats::default();
    let start = Instant::now();
    let found = searching::search_pure(algo, &work, target, &mut pure_stats);
    let pure_time = start.elapsed();
    black_box(found);

    let mut frames = Vec::new();
    let mut trace_stats = OpStats::default();
    let _ = searching::search_trace(algo, &work, target, &mut trace_stats, &mut frames);

    (frames, pure_time, pure_stats, found)
}

pub fn benchmark_search(
    algo: SearchAlgo,
    input: &[i64],
    target: i64,
) -> (Duration, OpStats, Option<usize>) {
    let work: Vec<i64> = if algo.requires_sorted() {
        let mut s = input.to_vec();
        s.sort();
        s
    } else {
        input.to_vec()
    };

    let mut stats = OpStats::default();
    let start = Instant::now();
    let found = searching::search_pure(algo, &work, target, &mut stats);
    let elapsed = start.elapsed();
    black_box(found);
    (elapsed, stats, found)
}
