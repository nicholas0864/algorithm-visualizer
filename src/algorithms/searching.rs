use crate::types::{OpStats, SearchAlgo, StepFrame};

pub fn search_pure(
    algo: SearchAlgo,
    data: &[i64],
    target: i64,
    stats: &mut OpStats,
) -> Option<usize> {
    if data.is_empty() {
        return None;
    }
    match algo {
        SearchAlgo::Linear => linear_pure(data, target, stats),
        SearchAlgo::Binary => binary_pure(data, target, stats),
        SearchAlgo::Jump => jump_pure(data, target, stats),
        SearchAlgo::Interpolation => interpolation_pure(data, target, stats),
    }
}

pub fn search_trace(
    algo: SearchAlgo,
    data: &[i64],
    target: i64,
    stats: &mut OpStats,
    frames: &mut Vec<StepFrame>,
) -> Option<usize> {
    frames.push(StepFrame {
        data: data.to_vec(),
        compare: None,
        swap: None,
        write: None,
        pivot: None,
        range: if data.is_empty() {
            None
        } else {
            Some((0, data.len() - 1))
        },
        found: None,
        sorted_indices: Vec::new(),
        stats: stats.clone(),
        note: format!(
            "Searching for target = {target}{}",
            if algo.requires_sorted() {
                " (sorted view)"
            } else {
                ""
            }
        ),
    });

    if data.is_empty() {
        return None;
    }

    match algo {
        SearchAlgo::Linear => linear_trace(data, target, stats, frames),
        SearchAlgo::Binary => binary_trace(data, target, stats, frames),
        SearchAlgo::Jump => jump_trace(data, target, stats, frames),
        SearchAlgo::Interpolation => interpolation_trace(data, target, stats, frames),
    }
}

fn push_frame(
    frames: &mut Vec<StepFrame>,
    data: &[i64],
    stats: &mut OpStats,
    probe: Option<usize>,
    range: Option<(usize, usize)>,
    found: Option<usize>,
    note: impl Into<String>,
) {
    stats.steps += 1;
    frames.push(StepFrame {
        data: data.to_vec(),
        compare: probe.map(|i| (i, i)),
        swap: None,
        write: None,
        pivot: probe,
        range,
        found,
        sorted_indices: Vec::new(),
        stats: stats.clone(),
        note: note.into(),
    });
}

// ---------- Linear Search ----------

fn linear_pure(data: &[i64], target: i64, stats: &mut OpStats) -> Option<usize> {
    for (i, &v) in data.iter().enumerate() {
        stats.comparisons += 1;
        if v == target {
            return Some(i);
        }
    }
    None
}

fn linear_trace(
    data: &[i64],
    target: i64,
    stats: &mut OpStats,
    frames: &mut Vec<StepFrame>,
) -> Option<usize> {
    for (i, &v) in data.iter().enumerate() {
        stats.comparisons += 1;
        if v == target {
            push_frame(
                frames,
                data,
                stats,
                Some(i),
                Some((i, i)),
                Some(i),
                format!("Found target {target} at index {i}!"),
            );
            return Some(i);
        } else {
            push_frame(
                frames,
                data,
                stats,
                Some(i),
                Some((i, data.len() - 1)),
                None,
                format!("Check a[{i}]={v} != {target}"),
            );
        }
    }
    push_frame(
        frames,
        data,
        stats,
        None,
        None,
        None,
        format!("Target {target} not found in dataset."),
    );
    None
}

// ---------- Binary Search ----------

fn binary_pure(data: &[i64], target: i64, stats: &mut OpStats) -> Option<usize> {
    let (mut lo, mut hi) = (0isize, data.len() as isize - 1);
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let idx = mid as usize;
        stats.comparisons += 1;
        if data[idx] == target {
            return Some(idx);
        } else if data[idx] < target {
            lo = mid + 1;
        } else {
            hi = mid - 1;
        }
    }
    None
}

fn binary_trace(
    data: &[i64],
    target: i64,
    stats: &mut OpStats,
    frames: &mut Vec<StepFrame>,
) -> Option<usize> {
    let (mut lo, mut hi) = (0isize, data.len() as isize - 1);
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let idx = mid as usize;
        stats.comparisons += 1;
        if data[idx] == target {
            push_frame(
                frames,
                data,
                stats,
                Some(idx),
                Some((lo as usize, hi as usize)),
                Some(idx),
                format!("Found target {target} at mid index {idx}!"),
            );
            return Some(idx);
        } else if data[idx] < target {
            push_frame(
                frames,
                data,
                stats,
                Some(idx),
                Some((lo as usize, hi as usize)),
                None,
                format!("a[{idx}]={} < {target} -> search right half", data[idx]),
            );
            lo = mid + 1;
        } else {
            push_frame(
                frames,
                data,
                stats,
                Some(idx),
                Some((lo as usize, hi as usize)),
                None,
                format!("a[{idx}]={} > {target} -> search left half", data[idx]),
            );
            hi = mid - 1;
        }
    }
    push_frame(
        frames,
        data,
        stats,
        None,
        None,
        None,
        format!("Target {target} not found in dataset."),
    );
    None
}

// ---------- Jump Search ----------

fn jump_pure(data: &[i64], target: i64, stats: &mut OpStats) -> Option<usize> {
    let n = data.len();
    let step = (n as f64).sqrt().ceil() as usize;
    let mut prev = 0;
    let mut curr = step.min(n);

    while prev < n {
        stats.comparisons += 1;
        if data[curr - 1] >= target {
            break;
        }
        prev = curr;
        if prev >= n {
            return None;
        }
        curr = (prev + step).min(n);
    }

    for idx in prev..curr {
        stats.comparisons += 1;
        if data[idx] == target {
            return Some(idx);
        }
        if data[idx] > target {
            break;
        }
    }
    None
}

fn jump_trace(
    data: &[i64],
    target: i64,
    stats: &mut OpStats,
    frames: &mut Vec<StepFrame>,
) -> Option<usize> {
    let n = data.len();
    let step = (n as f64).sqrt().ceil() as usize;
    let mut prev = 0;
    let mut curr = step.min(n);

    while prev < n {
        stats.comparisons += 1;
        let check = curr - 1;
        if data[check] >= target {
            push_frame(
                frames,
                data,
                stats,
                Some(check),
                Some((prev, check)),
                None,
                format!(
                    "Jump hit block [{prev}..={check}] because a[{check}]={} >= {target}",
                    data[check]
                ),
            );
            break;
        }
        push_frame(
            frames,
            data,
            stats,
            Some(check),
            Some((prev, check)),
            None,
            format!("Jump past block: a[{check}]={} < {target}", data[check]),
        );
        prev = curr;
        if prev >= n {
            push_frame(
                frames,
                data,
                stats,
                None,
                None,
                None,
                format!("Target {target} exceeds max value; not found."),
            );
            return None;
        }
        curr = (prev + step).min(n);
    }

    for idx in prev..curr {
        stats.comparisons += 1;
        if data[idx] == target {
            push_frame(
                frames,
                data,
                stats,
                Some(idx),
                Some((prev, curr - 1)),
                Some(idx),
                format!("Found target {target} at index {idx}!"),
            );
            return Some(idx);
        }
        push_frame(
            frames,
            data,
            stats,
            Some(idx),
            Some((prev, curr - 1)),
            None,
            format!("Linear scan in block: a[{idx}]={} != {target}", data[idx]),
        );
        if data[idx] > target {
            break;
        }
    }
    push_frame(
        frames,
        data,
        stats,
        None,
        None,
        None,
        format!("Target {target} not found in dataset."),
    );
    None
}

// ---------- Interpolation Search ----------

fn interpolation_pure(data: &[i64], target: i64, stats: &mut OpStats) -> Option<usize> {
    let mut lo = 0usize;
    let mut hi = data.len() - 1;

    while lo <= hi && target >= data[lo] && target <= data[hi] {
        if lo == hi {
            stats.comparisons += 1;
            return if data[lo] == target { Some(lo) } else { None };
        }
        let denom = (data[hi] as i128) - (data[lo] as i128);
        let pos = if denom == 0 {
            lo
        } else {
            let num = (target as i128 - data[lo] as i128) * (hi - lo) as i128;
            lo + (num / denom) as usize
        }
        .clamp(lo, hi);

        stats.comparisons += 1;
        if data[pos] == target {
            return Some(pos);
        } else if data[pos] < target {
            lo = pos + 1;
        } else {
            if pos == 0 {
                break;
            }
            hi = pos - 1;
        }
    }
    None
}

fn interpolation_trace(
    data: &[i64],
    target: i64,
    stats: &mut OpStats,
    frames: &mut Vec<StepFrame>,
) -> Option<usize> {
    let mut lo = 0usize;
    let mut hi = data.len() - 1;

    while lo <= hi && target >= data[lo] && target <= data[hi] {
        if lo == hi {
            stats.comparisons += 1;
            if data[lo] == target {
                push_frame(
                    frames,
                    data,
                    stats,
                    Some(lo),
                    Some((lo, hi)),
                    Some(lo),
                    format!("Found target {target} at index {lo}!"),
                );
                return Some(lo);
            } else {
                break;
            }
        }
        let denom = (data[hi] as i128) - (data[lo] as i128);
        let pos = if denom == 0 {
            lo
        } else {
            let num = (target as i128 - data[lo] as i128) * (hi - lo) as i128;
            lo + (num / denom) as usize
        }
        .clamp(lo, hi);

        stats.comparisons += 1;
        if data[pos] == target {
            push_frame(
                frames,
                data,
                stats,
                Some(pos),
                Some((lo, hi)),
                Some(pos),
                format!("Found target {target} at interpolated index {pos}!"),
            );
            return Some(pos);
        } else if data[pos] < target {
            push_frame(
                frames,
                data,
                stats,
                Some(pos),
                Some((lo, hi)),
                None,
                format!("Probe a[{pos}]={} < {target} -> move lo right", data[pos]),
            );
            lo = pos + 1;
        } else {
            push_frame(
                frames,
                data,
                stats,
                Some(pos),
                Some((lo, hi)),
                None,
                format!("Probe a[{pos}]={} > {target} -> move hi left", data[pos]),
            );
            if pos == 0 {
                break;
            }
            hi = pos - 1;
        }
    }
    push_frame(
        frames,
        data,
        stats,
        None,
        None,
        None,
        format!("Target {target} not found in dataset."),
    );
    None
}
