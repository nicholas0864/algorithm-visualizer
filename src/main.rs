#![forbid(unsafe_code)]

mod algorithms;
mod app;
mod dataset;
mod rng;
mod terminal;
mod types;
mod ui;

use std::env;
use std::process;

use algorithms::{benchmark_search, benchmark_sort};
use app::App;
use dataset::{generate_dataset, parse_custom_values, parse_range};
use rng::Rng;
use types::{format_duration, Category, DatasetConfig, Distribution, SearchAlgo, SortAlgo};

fn print_help() {
    println!(
        "\
Algorithm Visualizer (Rust)
Interactive terminal visualizer for searching & sorting algorithms with customizable datasets and time tracking.

USAGE:
    algorithm-visualizer [OPTIONS]

OPTIONS:
    --size <N>           Initial dataset size (2..500, default: 28)
    --range <MIN..MAX>   Value range (e.g. 1..100 or -50..50, default: 1..99)
    --values <LIST>      Custom comma-separated values (e.g. \"42,7,19,3,88\")
    --target <VAL>       Initial search target value
    --algo <NAME>        Initial algorithm (bubble, selection, insertion, merge, quick, heap, shell, linear, binary, jump, interpolation)
    --benchmark          Run headless timing benchmark on all sorting & searching algorithms and exit
    -h, --help           Show this help message"
    );
}

fn run_headless_benchmark(config: &DatasetConfig, data: &[i64], target: i64) {
    println!(
        "Algorithm Benchmark — size={}, range={}..={}, distribution={}, target={}",
        data.len(),
        config.min_val,
        config.max_val,
        config.distribution.name(),
        target
    );
    println!();
    println!(
        "{:<22} {:<8} {:>12} {:>10} {:>10}  {}",
        "Algorithm", "Mode", "Pure Time", "Comps", "Swaps/Wr", "Outcome"
    );
    println!("{}", "-".repeat(78));

    let mut sort_rows = Vec::new();
    for &algo in &SortAlgo::ALL {
        let (t, stats, ok) = benchmark_sort(algo, data);
        sort_rows.push((
            algo.name(),
            "Sort",
            t,
            stats.comparisons,
            stats.swaps + stats.writes,
            if ok { "Sorted" } else { "ERROR" }.to_string(),
        ));
    }
    sort_rows.sort_by_key(|r| r.2);
    for (name, mode, t, comps, sw, outcome) in sort_rows {
        println!(
            "{:<22} {:<8} {:>12} {:>10} {:>10}  {}",
            name,
            mode,
            format_duration(t),
            comps,
            sw,
            outcome
        );
    }

    println!("{}", "-".repeat(78));
    let mut search_rows = Vec::new();
    for &algo in &SearchAlgo::ALL {
        let (t, stats, found) = benchmark_search(algo, data, target);
        search_rows.push((
            algo.name(),
            "Search",
            t,
            stats.comparisons,
            0u64,
            match found {
                Some(i) => format!("Found @ [{i}]"),
                None => "Not found".to_string(),
            },
        ));
    }
    search_rows.sort_by_key(|r| r.2);
    for (name, mode, t, comps, sw, outcome) in search_rows {
        println!(
            "{:<22} {:<8} {:>12} {:>10} {:>10}  {}",
            name,
            mode,
            format_duration(t),
            comps,
            sw,
            outcome
        );
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut config = DatasetConfig::default();
    let mut custom_data: Option<Vec<i64>> = None;
    let mut custom_target: Option<i64> = None;
    let mut category = Category::Sorting;
    let mut sort_algo = SortAlgo::Quick;
    let mut search_algo = SearchAlgo::Binary;
    let mut benchmark_only = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--benchmark" => {
                benchmark_only = true;
            }
            "--size" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("Missing value for --size");
                    process::exit(1);
                };
                match val.parse::<usize>() {
                    Ok(n) if n >= 2 => config.size = n,
                    _ => {
                        eprintln!("Invalid --size: {val} (expected integer >= 2)");
                        process::exit(1);
                    }
                }
            }
            "--range" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("Missing value for --range");
                    process::exit(1);
                };
                match parse_range(val) {
                    Ok((min_v, max_v)) => {
                        config.min_val = min_v;
                        config.max_val = max_v;
                    }
                    Err(e) => {
                        eprintln!("Invalid --range: {e}");
                        process::exit(1);
                    }
                }
            }
            "--values" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("Missing value for --values");
                    process::exit(1);
                };
                match parse_custom_values(val) {
                    Ok(v) => {
                        config.size = v.len();
                        config.min_val = *v.iter().min().unwrap_or(&0);
                        config.max_val = *v.iter().max().unwrap_or(&1);
                        config.distribution = Distribution::Custom;
                        custom_data = Some(v);
                    }
                    Err(e) => {
                        eprintln!("Invalid --values: {e}");
                        process::exit(1);
                    }
                }
            }
            "--target" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("Missing value for --target");
                    process::exit(1);
                };
                match val.parse::<i64>() {
                    Ok(t) => custom_target = Some(t),
                    Err(_) => {
                        eprintln!("Invalid --target: {val}");
                        process::exit(1);
                    }
                }
            }
            "--algo" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("Missing value for --algo");
                    process::exit(1);
                };
                if let Some(s) = SortAlgo::from_cli(val) {
                    category = Category::Sorting;
                    sort_algo = s;
                } else if let Some(sr) = SearchAlgo::from_cli(val) {
                    category = Category::Searching;
                    search_algo = sr;
                } else {
                    eprintln!("Unknown --algo: {val}");
                    process::exit(1);
                }
            }
            other => {
                eprintln!("Unknown option: {other}\nUse --help for usage.");
                process::exit(1);
            }
        }
        i += 1;
    }

    if benchmark_only {
        let mut rng = Rng::from_time();
        let data = custom_data.unwrap_or_else(|| generate_dataset(&config, &mut rng));
        let target = custom_target.unwrap_or_else(|| data[rng.next_u64() as usize % data.len()]);
        run_headless_benchmark(&config, &data, target);
        return;
    }

    let mut app = App::new(category, sort_algo, search_algo, config, custom_data, custom_target);
    if let Err(e) = app.run() {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::{trace_search, trace_sort};

    #[test]
    fn all_sorts_produce_sorted_output_on_various_distributions() {
        let mut rng = Rng::from_seed(42);
        let dists = [
            Distribution::Random,
            Distribution::NearlySorted,
            Distribution::Reversed,
            Distribution::FewUnique,
        ];

        for dist in dists {
            let cfg = DatasetConfig {
                size: 37,
                min_val: -20,
                max_val: 50,
                distribution: dist,
            };
            let data = generate_dataset(&cfg, &mut rng);
            let mut expected = data.clone();
            expected.sort();

            for &algo in &SortAlgo::ALL {
                let (frames, _time, _stats) = trace_sort(algo, &data);
                let last = frames.last().expect("at least one frame");
                assert_eq!(
                    last.data, expected,
                    "{} failed on {:?}",
                    algo.name(),
                    dist
                );

                let mut pure = data.clone();
                let mut stats = types::OpStats::default();
                algorithms::sorting::sort_pure(algo, &mut pure, &mut stats);
                assert_eq!(pure, expected, "{} pure failed on {:?}", algo.name(), dist);
            }
        }
    }

    #[test]
    fn all_searches_find_present_and_miss_absent_values() {
        let data = vec![-15, -3, 0, 4, 7, 12, 19, 25, 31, 44, 60, 88];
        for &algo in &SearchAlgo::ALL {
            for (expected_idx, &target) in data.iter().enumerate() {
                let (frames, _time, _stats, found) = trace_search(algo, &data, target);
                assert_eq!(
                    found,
                    Some(expected_idx),
                    "{} missed {target}",
                    algo.name()
                );
                assert_eq!(frames.last().and_then(|f| f.found), Some(expected_idx));
            }
            let (_frames, _time, _stats, miss_low) = trace_search(algo, &data, -100);
            assert_eq!(miss_low, None, "{} false positive low", algo.name());

            let (_frames, _time, _stats, miss_mid) = trace_search(algo, &data, 13);
            assert_eq!(miss_mid, None, "{} false positive mid", algo.name());

            let (_frames, _time, _stats, miss_high) = trace_search(algo, &data, 999);
            assert_eq!(miss_high, None, "{} false positive high", algo.name());
        }
    }

    #[test]
    fn custom_values_and_range_parsers() {
        assert_eq!(
            parse_custom_values("42, 7, -3; 19 8").unwrap(),
            vec![42, 7, -3, 19, 8]
        );
        assert!(parse_custom_values("   ").is_err());
        assert!(parse_custom_values("1, abc, 3").is_err());

        assert_eq!(parse_range("1..100").unwrap(), (1, 100));
        assert_eq!(parse_range("-50..50").unwrap(), (-50, 50));
        assert_eq!(parse_range("10, 20").unwrap(), (10, 20));
        assert!(parse_range("50..10").is_err());
        assert!(parse_range("invalid").is_err());
    }

    #[test]
    fn duration_formatting_scales_units() {
        use std::time::Duration;
        assert_eq!(format_duration(Duration::from_nanos(450)), "450 ns");
        assert!(format_duration(Duration::from_micros(12)).contains("µs"));
        assert!(format_duration(Duration::from_millis(5)).contains("ms"));
        assert!(format_duration(Duration::from_secs(2)).contains('s'));
    }
}
