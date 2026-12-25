use crate::algorithms::MAX_TRACE_FRAMES;
use crate::types::{OpStats, SortAlgo, StepFrame};

struct Recorder<'a> {
    frames: &'a mut Vec<StepFrame>,
    truncated: bool,
}

impl<'a> Recorder<'a> {
    fn new(frames: &'a mut Vec<StepFrame>) -> Self {
        Self {
            frames,
            truncated: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        data: &[i64],
        stats: &mut OpStats,
        compare: Option<(usize, usize)>,
        swap: Option<(usize, usize)>,
        write: Option<usize>,
        pivot: Option<usize>,
        range: Option<(usize, usize)>,
        sorted_indices: &[usize],
        note: impl Into<String>,
    ) -> bool {
        if self.frames.len() >= MAX_TRACE_FRAMES {
            self.truncated = true;
            return false;
        }
        stats.steps += 1;
        self.frames.push(StepFrame {
            data: data.to_vec(),
            compare,
            swap,
            write,
            pivot,
            range,
            found: None,
            sorted_indices: sorted_indices.to_vec(),
            stats: stats.clone(),
            note: note.into(),
        });
        true
    }
}

pub fn sort_pure(algo: SortAlgo, data: &mut [i64], stats: &mut OpStats) {
    if data.len() <= 1 {
        return;
    }
    match algo {
        SortAlgo::Bubble => bubble_pure(data, stats),
        SortAlgo::Selection => selection_pure(data, stats),
        SortAlgo::Insertion => insertion_pure(data, stats),
        SortAlgo::Merge => {
            let mut buf = data.to_vec();
            merge_pure(data, &mut buf, 0, data.len(), stats);
        }
        SortAlgo::Quick => quick_pure(data, 0, data.len() - 1, stats),
        SortAlgo::Heap => heap_pure(data, stats),
        SortAlgo::Shell => shell_pure(data, stats),
    }
}

pub fn sort_trace(
    algo: SortAlgo,
    data: &mut [i64],
    stats: &mut OpStats,
    frames: &mut Vec<StepFrame>,
) -> bool {
    let mut rec = Recorder::new(frames);
    let n = data.len();
    rec.push(data, stats, None, None, None, None, None, &[], "Initial array");

    if n > 1 {
        match algo {
            SortAlgo::Bubble => bubble_trace(data, stats, &mut rec),
            SortAlgo::Selection => selection_trace(data, stats, &mut rec),
            SortAlgo::Insertion => insertion_trace(data, stats, &mut rec),
            SortAlgo::Merge => {
                let mut buf = data.to_vec();
                merge_trace(data, &mut buf, 0, n, stats, &mut rec);
            }
            SortAlgo::Quick => quick_trace(data, 0, n - 1, stats, &mut rec),
            SortAlgo::Heap => heap_trace(data, stats, &mut rec),
            SortAlgo::Shell => shell_trace(data, stats, &mut rec),
        }
    }

    if !rec.truncated {
        let all_sorted: Vec<usize> = (0..n).collect();
        rec.push(
            data,
            stats,
            None,
            None,
            None,
            None,
            None,
            &all_sorted,
            format!("{} complete!", algo.name()),
        );
    }

    rec.truncated
}

// ---------- Bubble Sort ----------

fn bubble_pure(data: &mut [i64], stats: &mut OpStats) {
    let n = data.len();
    for i in 0..n {
        let mut swapped = false;
        for j in 0..n - 1 - i {
            stats.comparisons += 1;
            if data[j] > data[j + 1] {
                data.swap(j, j + 1);
                stats.swaps += 1;
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }
}

fn bubble_trace(data: &mut [i64], stats: &mut OpStats, rec: &mut Recorder) {
    let n = data.len();
    let mut sorted = Vec::new();
    for i in 0..n {
        let mut swapped = false;
        for j in 0..n - 1 - i {
            stats.comparisons += 1;
            if !rec.push(
                data,
                stats,
                Some((j, j + 1)),
                None,
                None,
                None,
                Some((0, n - 1 - i)),
                &sorted,
                format!("Compare a[{j}]={} and a[{}]={}", data[j], j + 1, data[j + 1]),
            ) {
                return;
            }
            if data[j] > data[j + 1] {
                data.swap(j, j + 1);
                stats.swaps += 1;
                swapped = true;
                if !rec.push(
                    data,
                    stats,
                    None,
                    Some((j, j + 1)),
                    None,
                    None,
                    Some((0, n - 1 - i)),
                    &sorted,
                    format!("Swap indices {j} and {}", j + 1),
                ) {
                    return;
                }
            }
        }
        sorted.push(n - 1 - i);
        if !swapped {
            break;
        }
    }
}

// ---------- Selection Sort ----------

fn selection_pure(data: &mut [i64], stats: &mut OpStats) {
    let n = data.len();
    for i in 0..n {
        let mut min_idx = i;
        for j in (i + 1)..n {
            stats.comparisons += 1;
            if data[j] < data[min_idx] {
                min_idx = j;
            }
        }
        if min_idx != i {
            data.swap(i, min_idx);
            stats.swaps += 1;
        }
    }
}

fn selection_trace(data: &mut [i64], stats: &mut OpStats, rec: &mut Recorder) {
    let n = data.len();
    let mut sorted = Vec::new();
    for i in 0..n {
        let mut min_idx = i;
        for j in (i + 1)..n {
            stats.comparisons += 1;
            if !rec.push(
                data,
                stats,
                Some((min_idx, j)),
                None,
                None,
                Some(min_idx),
                Some((i, n - 1)),
                &sorted,
                format!(
                    "Find min: compare current min a[{min_idx}]={} vs a[{j}]={}",
                    data[min_idx], data[j]
                ),
            ) {
                return;
            }
            if data[j] < data[min_idx] {
                min_idx = j;
            }
        }
        if min_idx != i {
            data.swap(i, min_idx);
            stats.swaps += 1;
            if !rec.push(
                data,
                stats,
                None,
                Some((i, min_idx)),
                None,
                None,
                Some((i, n - 1)),
                &sorted,
                format!("Place min value {} at index {i}", data[i]),
            ) {
                return;
            }
        }
        sorted.push(i);
    }
}

// ---------- Insertion Sort ----------

fn insertion_pure(data: &mut [i64], stats: &mut OpStats) {
    for i in 1..data.len() {
        let key = data[i];
        let mut j = i;
        while j > 0 {
            stats.comparisons += 1;
            if data[j - 1] > key {
                data[j] = data[j - 1];
                stats.writes += 1;
                j -= 1;
            } else {
                break;
            }
        }
        data[j] = key;
        stats.writes += 1;
    }
}

fn insertion_trace(data: &mut [i64], stats: &mut OpStats, rec: &mut Recorder) {
    for i in 1..data.len() {
        let key = data[i];
        let mut j = i;
        let sorted_prefix: Vec<usize> = (0..i).collect();
        while j > 0 {
            stats.comparisons += 1;
            if !rec.push(
                data,
                stats,
                Some((j - 1, j)),
                None,
                None,
                Some(j),
                Some((0, i)),
                &sorted_prefix,
                format!("Compare a[{}]={} with key={key}", j - 1, data[j - 1]),
            ) {
                return;
            }
            if data[j - 1] > key {
                data[j] = data[j - 1];
                stats.writes += 1;
                if !rec.push(
                    data,
                    stats,
                    None,
                    None,
                    Some(j),
                    None,
                    Some((0, i)),
                    &sorted_prefix,
                    format!("Shift a[{}]={} right to index {j}", j - 1, data[j - 1]),
                ) {
                    return;
                }
                j -= 1;
            } else {
                break;
            }
        }
        data[j] = key;
        stats.writes += 1;
        if !rec.push(
            data,
            stats,
            None,
            None,
            Some(j),
            None,
            Some((0, i)),
            &(0..=i).collect::<Vec<_>>(),
            format!("Insert key={key} at index {j}"),
        ) {
            return;
        }
    }
}

// ---------- Merge Sort ----------

fn merge_pure(data: &mut [i64], buf: &mut [i64], lo: usize, hi: usize, stats: &mut OpStats) {
    if hi - lo <= 1 {
        return;
    }
    let mid = lo + (hi - lo) / 2;
    merge_pure(data, buf, lo, mid, stats);
    merge_pure(data, buf, mid, hi, stats);

    buf[lo..hi].copy_from_slice(&data[lo..hi]);
    let (mut i, mut j, mut k) = (lo, mid, lo);
    while i < mid && j < hi {
        stats.comparisons += 1;
        if buf[i] <= buf[j] {
            data[k] = buf[i];
            i += 1;
        } else {
            data[k] = buf[j];
            j += 1;
        }
        stats.writes += 1;
        k += 1;
    }
    while i < mid {
        data[k] = buf[i];
        i += 1;
        k += 1;
        stats.writes += 1;
    }
    while j < hi {
        data[k] = buf[j];
        j += 1;
        k += 1;
        stats.writes += 1;
    }
}

fn merge_trace(
    data: &mut [i64],
    buf: &mut [i64],
    lo: usize,
    hi: usize,
    stats: &mut OpStats,
    rec: &mut Recorder,
) {
    if hi - lo <= 1 || rec.truncated {
        return;
    }
    let mid = lo + (hi - lo) / 2;
    merge_trace(data, buf, lo, mid, stats, rec);
    merge_trace(data, buf, mid, hi, stats, rec);
    if rec.truncated {
        return;
    }

    buf[lo..hi].copy_from_slice(&data[lo..hi]);
    let (mut i, mut j, mut k) = (lo, mid, lo);
    while i < mid && j < hi {
        stats.comparisons += 1;
        if !rec.push(
            data,
            stats,
            Some((i, j)),
            None,
            None,
            Some(mid),
            Some((lo, hi - 1)),
            &[],
            format!("Merge [{lo}..{hi}): compare {} and {}", buf[i], buf[j]),
        ) {
            return;
        }
        if buf[i] <= buf[j] {
            data[k] = buf[i];
            i += 1;
        } else {
            data[k] = buf[j];
            j += 1;
        }
        stats.writes += 1;
        if !rec.push(
            data,
            stats,
            None,
            None,
            Some(k),
            None,
            Some((lo, hi - 1)),
            &[],
            format!("Write {} into index {k}", data[k]),
        ) {
            return;
        }
        k += 1;
    }
    while i < mid {
        data[k] = buf[i];
        i += 1;
        stats.writes += 1;
        if !rec.push(
            data,
            stats,
            None,
            None,
            Some(k),
            None,
            Some((lo, hi - 1)),
            &[],
            format!("Copy left remainder {} -> index {k}", data[k]),
        ) {
            return;
        }
        k += 1;
    }
    while j < hi {
        data[k] = buf[j];
        j += 1;
        stats.writes += 1;
        if !rec.push(
            data,
            stats,
            None,
            None,
            Some(k),
            None,
            Some((lo, hi - 1)),
            &[],
            format!("Copy right remainder {} -> index {k}", data[k]),
        ) {
            return;
        }
        k += 1;
    }
}

// ---------- Quick Sort (Lomuto) ----------

fn quick_pure(data: &mut [i64], lo: usize, hi: usize, stats: &mut OpStats) {
    if lo >= hi {
        return;
    }
    let p = partition_pure(data, lo, hi, stats);
    if p > lo {
        quick_pure(data, lo, p - 1, stats);
    }
    if p + 1 <= hi {
        quick_pure(data, p + 1, hi, stats);
    }
}

fn partition_pure(data: &mut [i64], lo: usize, hi: usize, stats: &mut OpStats) -> usize {
    let pivot = data[hi];
    let mut i = lo;
    for j in lo..hi {
        stats.comparisons += 1;
        if data[j] <= pivot {
            if i != j {
                data.swap(i, j);
                stats.swaps += 1;
            }
            i += 1;
        }
    }
    if i != hi {
        data.swap(i, hi);
        stats.swaps += 1;
    }
    i
}

fn quick_trace(
    data: &mut [i64],
    lo: usize,
    hi: usize,
    stats: &mut OpStats,
    rec: &mut Recorder,
) {
    if lo >= hi || rec.truncated {
        return;
    }
    let pivot_val = data[hi];
    let mut i = lo;
    for j in lo..hi {
        stats.comparisons += 1;
        if !rec.push(
            data,
            stats,
            Some((j, hi)),
            None,
            None,
            Some(hi),
            Some((lo, hi)),
            &[],
            format!("Partition [{lo}..={hi}]: a[{j}]={} vs pivot={pivot_val}", data[j]),
        ) {
            return;
        }
        if data[j] <= pivot_val {
            if i != j {
                data.swap(i, j);
                stats.swaps += 1;
                if !rec.push(
                    data,
                    stats,
                    None,
                    Some((i, j)),
                    None,
                    Some(hi),
                    Some((lo, hi)),
                    &[],
                    format!("Swap a[{i}] and a[{j}] (<= pivot)"),
                ) {
                    return;
                }
            }
            i += 1;
        }
    }
    if i != hi {
        data.swap(i, hi);
        stats.swaps += 1;
        if !rec.push(
            data,
            stats,
            None,
            Some((i, hi)),
            None,
            Some(i),
            Some((lo, hi)),
            &[],
            format!("Move pivot={pivot_val} to final index {i}"),
        ) {
            return;
        }
    }
    if i > lo {
        quick_trace(data, lo, i - 1, stats, rec);
    }
    if i + 1 <= hi {
        quick_trace(data, i + 1, hi, stats, rec);
    }
}

// ---------- Heap Sort ----------

fn heap_pure(data: &mut [i64], stats: &mut OpStats) {
    let n = data.len();
    for start in (0..n / 2).rev() {
        sift_down_pure(data, start, n, stats);
    }
    for end in (1..n).rev() {
        data.swap(0, end);
        stats.swaps += 1;
        sift_down_pure(data, 0, end, stats);
    }
}

fn sift_down_pure(data: &mut [i64], mut root: usize, end: usize, stats: &mut OpStats) {
    loop {
        let left = 2 * root + 1;
        if left >= end {
            break;
        }
        let mut largest = root;
        stats.comparisons += 1;
        if data[left] > data[largest] {
            largest = left;
        }
        let right = left + 1;
        if right < end {
            stats.comparisons += 1;
            if data[right] > data[largest] {
                largest = right;
            }
        }
        if largest == root {
            break;
        }
        data.swap(root, largest);
        stats.swaps += 1;
        root = largest;
    }
}

fn heap_trace(data: &mut [i64], stats: &mut OpStats, rec: &mut Recorder) {
    let n = data.len();
    let mut sorted = Vec::new();
    for start in (0..n / 2).rev() {
        sift_down_trace(data, start, n, stats, &sorted, rec);
        if rec.truncated {
            return;
        }
    }
    for end in (1..n).rev() {
        data.swap(0, end);
        stats.swaps += 1;
        if !rec.push(
            data,
            stats,
            None,
            Some((0, end)),
            None,
            None,
            Some((0, end - 1)),
            &sorted,
            format!("Extract max {} to index {end}", data[end]),
        ) {
            return;
        }
        sorted.push(end);
        sift_down_trace(data, 0, end, stats, &sorted, rec);
        if rec.truncated {
            return;
        }
    }
}

fn sift_down_trace(
    data: &mut [i64],
    mut root: usize,
    end: usize,
    stats: &mut OpStats,
    sorted: &[usize],
    rec: &mut Recorder,
) {
    loop {
        let left = 2 * root + 1;
        if left >= end {
            break;
        }
        let mut largest = root;
        stats.comparisons += 1;
        if !rec.push(
            data,
            stats,
            Some((root, left)),
            None,
            None,
            Some(root),
            Some((0, end - 1)),
            sorted,
            format!("Heapify: compare root a[{root}] vs left a[{left}]"),
        ) {
            return;
        }
        if data[left] > data[largest] {
            largest = left;
        }
        let right = left + 1;
        if right < end {
            stats.comparisons += 1;
            if !rec.push(
                data,
                stats,
                Some((largest, right)),
                None,
                None,
                Some(root),
                Some((0, end - 1)),
                sorted,
                format!("Heapify: compare a[{largest}] vs right a[{right}]"),
            ) {
                return;
            }
            if data[right] > data[largest] {
                largest = right;
            }
        }
        if largest == root {
            break;
        }
        data.swap(root, largest);
        stats.swaps += 1;
        if !rec.push(
            data,
            stats,
            None,
            Some((root, largest)),
            None,
            None,
            Some((0, end - 1)),
            sorted,
            format!("Sift down: swap indices {root} and {largest}"),
        ) {
            return;
        }
        root = largest;
    }
}

// ---------- Shell Sort ----------

fn shell_pure(data: &mut [i64], stats: &mut OpStats) {
    let n = data.len();
    let mut gap = n / 2;
    while gap > 0 {
        for i in gap..n {
            let temp = data[i];
            let mut j = i;
            while j >= gap {
                stats.comparisons += 1;
                if data[j - gap] > temp {
                    data[j] = data[j - gap];
                    stats.writes += 1;
                    j -= gap;
                } else {
                    break;
                }
            }
            data[j] = temp;
            stats.writes += 1;
        }
        gap /= 2;
    }
}

fn shell_trace(data: &mut [i64], stats: &mut OpStats, rec: &mut Recorder) {
    let n = data.len();
    let mut gap = n / 2;
    while gap > 0 {
        for i in gap..n {
            let temp = data[i];
            let mut j = i;
            while j >= gap {
                stats.comparisons += 1;
                if !rec.push(
                    data,
                    stats,
                    Some((j - gap, j)),
                    None,
                    None,
                    Some(j),
                    None,
                    &[],
                    format!("Gap={gap}: compare a[{}]={} vs temp={temp}", j - gap, data[j - gap]),
                ) {
                    return;
                }
                if data[j - gap] > temp {
                    data[j] = data[j - gap];
                    stats.writes += 1;
                    if !rec.push(
                        data,
                        stats,
                        None,
                        None,
                        Some(j),
                        None,
                        None,
                        &[],
                        format!("Gap={gap}: shift a[{}] -> a[{j}]", j - gap),
                    ) {
                        return;
                    }
                    j -= gap;
                } else {
                    break;
                }
            }
            data[j] = temp;
            stats.writes += 1;
            if !rec.push(
                data,
                stats,
                None,
                None,
                Some(j),
                None,
                None,
                &[],
                format!("Gap={gap}: place temp={temp} at index {j}"),
            ) {
                return;
            }
        }
        gap /= 2;
    }
}
