//! Hash tables for the translator's own keys (values, block and site
//! numbers, small tuples). The keys come from the shaders being translated,
//! never from a network peer, so SipHash's flooding defence buys nothing,
//! and it was the translator's hottest function in the 0.8.6 training
//! profile. This is FxHash (rustc's hasher) with the final rotation of
//! `rustc-hash` 2, which moves the well-mixed high bits to where the table
//! picks its bucket.
//!
//! Lookups are unchanged. Iteration order differs from `RandomState`, which
//! was already different on every run, so no output may depend on it.

use std::hash::{BuildHasherDefault, Hasher};

pub type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<FxHasher>>;
pub type HashSet<K> = std::collections::HashSet<K, BuildHasherDefault<FxHasher>>;

#[derive(Default, Clone, Copy)]
pub struct FxHasher(u64);

impl FxHasher {
    const K: u64 = 0xf135_7aea_2e62_a9c5;

    #[inline]
    fn add(&mut self, word: u64) {
        self.0 = self.0.wrapping_add(word).wrapping_mul(Self::K);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }

    #[inline]
    fn write(&mut self, mut bytes: &[u8]) {
        while let Some((word, rest)) = bytes.split_first_chunk::<8>() {
            self.add(u64::from_le_bytes(*word));
            bytes = rest;
        }
        if let Some((word, rest)) = bytes.split_first_chunk::<4>() {
            self.add(u64::from(u32::from_le_bytes(*word)));
            bytes = rest;
        }
        for &b in bytes {
            self.add(u64::from(b));
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(u64::from(i));
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, BuildHasherDefault};

    #[test]
    fn keys_with_empty_low_bits_still_spread() {
        // Keys that differ only above bit 32 (packed pairs, addresses) must
        // not all land in one bucket of a small table.
        let build = BuildHasherDefault::<FxHasher>::default();
        let buckets: HashSet<u64> = (0..1024u64).map(|i| build.hash_one(i << 32) & 1023).collect();
        assert!(buckets.len() > 400, "{} of 1024 buckets", buckets.len());
        let small: HashSet<u64> = (0..1024u32).map(|i| build.hash_one(i) & 1023).collect();
        assert!(small.len() > 400, "{} of 1024 buckets", small.len());
    }

    #[test]
    fn same_lookups_as_the_std_table() {
        let mut ours: HashMap<(u32, u64), usize> = HashMap::default();
        let mut std_map = std::collections::HashMap::new();
        for i in 0..10_000u64 {
            let key = ((i * 7 % 513) as u32, i << 40);
            ours.insert(key, i as usize);
            std_map.insert(key, i as usize);
        }
        assert_eq!(ours.len(), std_map.len());
        assert!(std_map.iter().all(|(k, v)| ours.get(k) == Some(v)));
    }

    /// `cargo test -p larp-shader --release --lib fx::tests::lookup_speed -- --ignored --nocapture`
    #[test]
    #[ignore = "timing measurement; run by hand"]
    fn lookup_speed_against_siphash() {
        fn run<S: std::hash::BuildHasher + Default>() -> std::time::Duration {
            let at = std::time::Instant::now();
            let mut hits = 0usize;
            for round in 0..200u32 {
                // A shader's worth of value numbers and (block, slot) pairs.
                let mut values = std::collections::HashMap::<u32, u32, S>::default();
                let mut pairs = std::collections::HashMap::<(u32, u32), bool, S>::default();
                for v in 0..5000u32 {
                    values.insert(v * 3 + round, v);
                    pairs.insert((v / 7, v % 7), v & 1 == 0);
                }
                for v in 0..20_000u32 {
                    hits += usize::from(values.contains_key(&(v + round)));
                    hits += usize::from(pairs.get(&(v / 9, v % 9)).copied().unwrap_or(false));
                }
            }
            std::hint::black_box(hits);
            at.elapsed()
        }
        let sip = run::<std::collections::hash_map::RandomState>();
        let fx = run::<BuildHasherDefault<FxHasher>>();
        let sip2 = run::<std::collections::hash_map::RandomState>();
        let fx2 = run::<BuildHasherDefault<FxHasher>>();
        eprintln!("SipHash {sip:?} / {sip2:?}; Fx {fx:?} / {fx2:?}");
        assert!(fx.min(fx2) < sip.min(sip2));
    }
}
