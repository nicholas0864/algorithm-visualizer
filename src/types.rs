use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Sorting,
    Searching,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortAlgo {
    Bubble,
    Selection,
    Insertion,
    Merge,
    Quick,
    Heap,
    Shell,
}

impl SortAlgo {
    pub const ALL: [SortAlgo; 7] = [
        SortAlgo::Bubble,
        SortAlgo::Selection,
        SortAlgo::Insertion,
        SortAlgo::Merge,
        SortAlgo::Quick,
        SortAlgo::Heap,
        SortAlgo::Shell,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SortAlgo::Bubble => "Bubble Sort",
            SortAlgo::Selection => "Selection Sort",
            SortAlgo::Insertion => "Insertion Sort",
            SortAlgo::Merge => "Merge Sort",
            SortAlgo::Quick => "Quick Sort",
            SortAlgo::Heap => "Heap Sort",
            SortAlgo::Shell => "Shell Sort",
        }
    }

    pub fn complexity(self) -> &'static str {
        match self {
            SortAlgo::Bubble => "Time: O(n²)  Space: O(1)",
            SortAlgo::Selection => "Time: O(n²)  Space: O(1)",
            SortAlgo::Insertion => "Time: O(n²)  Space: O(1)",
            SortAlgo::Merge => "Time: O(n log n)  Space: O(n)",
            SortAlgo::Quick => "Time: O(n log n) avg  Space: O(log n)",
            SortAlgo::Heap => "Time: O(n log n)  Space: O(1)",
            SortAlgo::Shell => "Time: O(n log²n)  Space: O(1)",
        }
    }

    pub fn from_cli(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "bubble" => Some(SortAlgo::Bubble),
            "selection" => Some(SortAlgo::Selection),
            "insertion" => Some(SortAlgo::Insertion),
            "merge" => Some(SortAlgo::Merge),
            "quick" => Some(SortAlgo::Quick),
            "heap" => Some(SortAlgo::Heap),
            "shell" => Some(SortAlgo::Shell),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchAlgo {
    Linear,
    Binary,
    Jump,
    Interpolation,
}

impl SearchAlgo {
    pub const ALL: [SearchAlgo; 4] = [
        SearchAlgo::Linear,
        SearchAlgo::Binary,
        SearchAlgo::Jump,
        SearchAlgo::Interpolation,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SearchAlgo::Linear => "Linear Search",
            SearchAlgo::Binary => "Binary Search",
            SearchAlgo::Jump => "Jump Search",
            SearchAlgo::Interpolation => "Interpolation Search",
        }
    }

    pub fn complexity(self) -> &'static str {
        match self {
            SearchAlgo::Linear => "Time: O(n)  Space: O(1)",
            SearchAlgo::Binary => "Time: O(log n)  Space: O(1) [sorted]",
            SearchAlgo::Jump => "Time: O(√n)  Space: O(1) [sorted]",
            SearchAlgo::Interpolation => "Time: O(log log n) avg  Space: O(1) [sorted]",
        }
    }

    pub fn requires_sorted(self) -> bool {
        !matches!(self, SearchAlgo::Linear)
    }

    pub fn from_cli(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "linear" => Some(SearchAlgo::Linear),
            "binary" => Some(SearchAlgo::Binary),
            "jump" => Some(SearchAlgo::Jump),
            "interpolation" => Some(SearchAlgo::Interpolation),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distribution {
    Random,
    NearlySorted,
    Reversed,
    FewUnique,
    Custom,
}

impl Distribution {
    pub fn name(self) -> &'static str {
        match self {
            Distribution::Random => "Random",
            Distribution::NearlySorted => "Nearly Sorted",
            Distribution::Reversed => "Reversed",
            Distribution::FewUnique => "Few Unique",
            Distribution::Custom => "Custom",
        }
    }

    pub fn next_preset(self) -> Self {
        match self {
            Distribution::Random => Distribution::NearlySorted,
            Distribution::NearlySorted => Distribution::Reversed,
            Distribution::Reversed => Distribution::FewUnique,
            Distribution::FewUnique | Distribution::Custom => Distribution::Random,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DatasetConfig {
    pub size: usize,
    pub min_val: i64,
    pub max_val: i64,
    pub distribution: Distribution,
}

impl Default for DatasetConfig {
    fn default() -> Self {
        Self {
            size: 28,
            min_val: 1,
            max_val: 99,
            distribution: Distribution::Random,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct OpStats {
    pub comparisons: u64,
    pub swaps: u64,
    pub writes: u64,
    pub steps: usize,
}

#[derive(Clone, Debug)]
pub struct StepFrame {
    pub data: Vec<i64>,
    pub compare: Option<(usize, usize)>,
    pub swap: Option<(usize, usize)>,
    pub write: Option<usize>,
    pub pivot: Option<usize>,
    pub range: Option<(usize, usize)>, // Active search/partition bounds [lo, hi]
    pub found: Option<usize>,
    pub sorted_indices: Vec<usize>,
    pub stats: OpStats,
    pub note: String,
}

#[derive(Clone, Debug)]
pub struct RunRecord {
    pub algo_name: String,
    pub category: Category,
    pub dataset_size: usize,
    pub distribution: String,
    pub pure_time: Duration,
    pub comparisons: u64,
    pub swaps_or_writes: u64,
    pub outcome: String,
}

pub fn format_duration(d: Duration) -> String {
    let nanos = d.as_nanos();
    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", nanos as f64 / 1_000.0)
    } else if nanos < 1_000_000_000 {
        format!("{:.3} ms", nanos as f64 / 1_000_000.0)
    } else {
        format!("{:.3} s", d.as_secs_f64())
    }
}
