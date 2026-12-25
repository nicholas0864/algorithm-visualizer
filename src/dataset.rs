use crate::rng::Rng;
use crate::types::{DatasetConfig, Distribution};

pub fn generate_dataset(config: &DatasetConfig, rng: &mut Rng) -> Vec<i64> {
    let n = config.size.max(1);
    let min = config.min_val.min(config.max_val);
    let max = config.max_val.max(config.min_val);

    match config.distribution {
        Distribution::Random | Distribution::Custom => {
            (0..n).map(|_| rng.range_i64(min, max)).collect()
        }
        Distribution::NearlySorted => {
            let mut v = make_linear(n, min, max);
            let swaps = (n / 8).max(1);
            for _ in 0..swaps {
                let i = rng.next_u64() as usize % n;
                let j = rng.next_u64() as usize % n;
                v.swap(i, j);
            }
            v
        }
        Distribution::Reversed => {
            let mut v = make_linear(n, min, max);
            v.reverse();
            v
        }
        Distribution::FewUnique => {
            let buckets = 4usize.min(n).max(1);
            let palette: Vec<i64> = make_linear(buckets, min, max);
            (0..n)
                .map(|_| palette[rng.next_u64() as usize % palette.len()])
                .collect()
        }
    }
}

fn make_linear(n: usize, min: i64, max: i64) -> Vec<i64> {
    if n == 1 {
        return vec![min];
    }
    let span = (max as f64) - (min as f64);
    (0..n)
        .map(|i| {
            let t = i as f64 / (n - 1) as f64;
            (min as f64 + t * span).round() as i64
        })
        .collect()
}

/// Parses comma- or whitespace-separated integers (e.g. "42, 7, -3, 19 8").
pub fn parse_custom_values(input: &str) -> Result<Vec<i64>, String> {
    let tokens: Vec<&str> = input
        .split(|c: char| c == ',' || c.is_whitespace() || c == ';')
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.is_empty() {
        return Err("Enter at least one integer (e.g. 42, 7, 19, 3).".to_string());
    }

    let mut values = Vec::with_capacity(tokens.len());
    for tok in tokens {
        match tok.parse::<i64>() {
            Ok(v) => values.push(v),
            Err(_) => return Err(format!("Invalid integer: '{tok}'")),
        }
    }

    Ok(values)
}

/// Parses range string like "1..100", "1-100", "1, 100", or "1 100".
pub fn parse_range(input: &str) -> Result<(i64, i64), String> {
    let trimmed = input.trim();
    let parts: Vec<&str> = if trimmed.contains("..") {
        trimmed.split("..").map(str::trim).filter(|s| !s.is_empty()).collect()
    } else if trimmed.contains(',') {
        trimmed.split(',').map(str::trim).filter(|s| !s.is_empty()).collect()
    } else {
        trimmed.split_whitespace().collect()
    };

    if parts.len() != 2 {
        return Err("Use format: min..max (e.g. 1..100 or -50..50)".to_string());
    }

    let a = parts[0]
        .parse::<i64>()
        .map_err(|_| format!("Invalid minimum value: '{}'", parts[0]))?;
    let b = parts[1]
        .parse::<i64>()
        .map_err(|_| format!("Invalid maximum value: '{}'", parts[1]))?;

    if a >= b {
        return Err("Minimum must be less than maximum.".to_string());
    }

    Ok((a, b))
}
