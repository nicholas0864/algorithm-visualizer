use std::time::{SystemTime, UNIX_EPOCH};

/// Lightweight deterministic/time-seeded XorShift64 PRNG (zero external dependencies).
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn from_seed(seed: u64) -> Self {
        let s = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Self { state: s }
    }

    pub fn from_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xDEAD_BEEF_CAFE_BABE);
        // Mix bits slightly so rapid calls still differ
        let mixed = nanos ^ (nanos.rotate_left(17)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        Self::from_seed(mixed)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Inclusive range [min, max]. If min >= max, returns min.
    pub fn range_i64(&mut self, min: i64, max: i64) -> i64 {
        if min >= max {
            return min;
        }
        let span = (max as i128 - min as i128 + 1) as u128;
        let v = self.next_u64() as u128 % span;
        (min as i128 + v as i128) as i64
    }
}
