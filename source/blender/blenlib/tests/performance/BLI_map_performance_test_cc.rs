//! Rust port of upstream Blender file `source/blender/blenlib/tests/performance/BLI_map_performance_test.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Benchmark-style tests: every gtest case is a `#[test]` marked
//! `#[ignore = "benchmark"]` with `Instant` timing loops (SCOPED_TIMER
//! equivalent), so they are not run by a normal test pass.
//! Omissions/substitutions (marked): the `words10k` corpus from
//! BLI_resource_strings.h is not embedded; a deterministic synthetic
//! corpus with the same word/sentence structure is generated instead.
//! GHash/Map subjects are minimal local `HashMap`s with local hashers
//! (default / murmur-style finalizer / identity no-hash); bucket-quality
//! statistics printing is reduced to entry count. The upstream RNG is
//! replaced by a full-period LCG (assertions only check that inserted
//! keys look up to themselves; distinctness is preserved).
//! `USE_BIG_TESTS` cases are ported and likewise ignored.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/performance/BLI_map_performance_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 758;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::hash::{BuildHasherDefault, Hasher};
    use std::time::Instant;

    pub const USE_RESERVE_COUNT: bool = false;
    pub const TESTCASE_SIZE_SMALL: usize = 17;

    // ---- minimal local subject: hashers (marked) ----
    #[derive(Clone, Copy, PartialEq)]
    enum HashKind { Default, Murmur, NoHash }
    #[derive(Default)]
    struct LocalHasher { state: u64, kind: u8 }
    impl Hasher for LocalHasher {
        fn finish(&self) -> u64 {
            match self.kind {
                2 => self.state, // identity / no-hash
                1 => { // murmur-style finalizer
                    let mut h = self.state;
                    h ^= h >> 33; h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
                    h ^= h >> 33; h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
                    h ^ (h >> 33)
                }
                _ => { // FNV-1a-ish default stand-in
                    let mut h = self.state ^ 0xcbf2_9ce4_8422_2325;
                    h = h.wrapping_mul(0x0000_0100_0000_01b3);
                    h ^ (h >> 29)
                }
            }
        }
        fn write(&mut self, bytes: &[u8]) {
            for &b in bytes {
                self.state = (self.state ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        fn write_u32(&mut self, n: u32) { self.state ^= n as u64; if self.kind != 2 { self.write(&n.to_le_bytes()); } }
        fn write_usize(&mut self, n: usize) { self.write_u64(n as u64); }
        fn write_u64(&mut self, n: u64) { self.state ^= n; if self.kind != 2 { self.write(&n.to_le_bytes()); } }
    }
    #[derive(Clone, Copy, Default)]
    struct BuildLocal<const KIND: u8>;
    impl<const KIND: u8> std::hash::BuildHasher for BuildLocal<KIND> {
        type Hasher = LocalHasher;
        fn build_hasher(&self) -> LocalHasher { LocalHasher { state: 0, kind: KIND } }
    }
    type LocalMap<K, V, const KIND: u8> = HashMap<K, V, BuildLocal<KIND>>;
    const DEFAULT: u8 = 0;
    const MURMUR: u8 = 1;
    const NOHASH: u8 = 2;
    // Silence unused-kind warnings for the enum mirror of upstream choices.
    #[allow(dead_code)]
    fn kinds() -> [HashKind; 3] { [HashKind::Default, HashKind::Murmur, HashKind::NoHash] }
    type _Unused = BuildHasherDefault<LocalHasher>;

    // Full-period LCG standing in for BLI_rng (seeded with 1 upstream).
    struct Rng(u32);
    impl Rng {
        fn new(seed: u32) -> Self { Self(seed) }
        fn get_uint(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0
        }
        fn get_int(&mut self) -> i32 { (self.get_uint() >> 1) as i32 }
    }

    fn timed<T>(name: &str, f: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let out = f();
        println!("{name}: {:?}", start.elapsed());
        out
    }
    fn print_ghash_stats<K, V, const KIND: u8>(map: &LocalMap<K, V, KIND>) {
        // Upstream prints bucket quality/load; local subject has no
        // bucket introspection, so only the entry count is reported.
        println!("GHash stats ({} entries)", map.len());
    }

    /// Deterministic synthetic corpus (substitute for words10k, marked):
    /// sentences of words separated by spaces, ended by '.', like upstream.
    fn read_text_corpus() -> String {
        const WORDS: &[&str] = &["lorem","ipsum","dolor","sit","amet","consectetur",
            "adipiscing","elit","nullam","auctor","ultrices","purus","tincidunt",
            "mollis","vestibulum","imperdiet","molestie","vivamus","posuere","risus"];
        let mut rng = Rng::new(1);
        let mut s = String::new();
        for _ in 0..1000 {
            let n = 5 + (rng.get_uint() % 10) as usize;
            for i in 0..n {
                if i > 0 { s.push(' '); }
                s.push_str(WORDS[(rng.get_uint() as usize) % WORDS.len()]);
            }
            s.push_str(". ");
        }
        s
    }

    /// Start offsets of every word/sentence suffix upstream inserts:
    /// whole text, plus suffix after each '.' (sentence) and ' ' (word)
    /// that is followed by more text, mirroring the pointer walk.
    fn suffix_starts(data: &str) -> Vec<usize> {
        let bytes = data.as_bytes();
        let mut starts = vec![0usize];
        let (mut p, mut w) = (0usize, 0usize);
        for c in 0..bytes.len() {
            if bytes[c] == b'.' {
                starts.push(p); starts.push(w);
                p = c + 1; w = c + 1;
            } else if bytes[c] == b' ' {
                starts.push(w);
                w = c + 1;
            }
        }
        starts
    }

    fn str_ghash_tests<const KIND: u8>(id: &str) {
        println!("\n========== STARTING {id} ==========");
        let data = read_text_corpus();
        let mut ghash: LocalMap<String, u8, KIND> = LocalMap::default();
        timed("string_insert", || {
            if USE_RESERVE_COUNT { ghash.reserve(data.len() / 32); }
            for start in suffix_starts(&data) {
                let key = &data[start..];
                if !key.is_empty() && !ghash.contains_key(key) {
                    ghash.insert(key.to_string(), key.as_bytes()[0]);
                }
            }
        });
        print_ghash_stats(&ghash);
        timed("string_lookup", || {
            for start in suffix_starts(&data) {
                let key = &data[start..];
                if !key.is_empty() {
                    assert_eq!(ghash[key], key.as_bytes()[0]);
                }
            }
        });
        println!("========== ENDED {id} ==========\n");
    }

    fn str_map_tests<const KIND: u8>(id: &str) {
        println!("\n========== STARTING {id} ==========");
        let data = read_text_corpus();
        let mut map: LocalMap<String, i64, KIND> = LocalMap::default();
        timed("string_insert", || {
            if USE_RESERVE_COUNT { map.reserve(data.len() / 32); }
            // add_new for the whole text, add (overwrite) afterwards.
            map.insert(data.clone(), data.as_bytes()[0] as i64);
            for start in suffix_starts(&data).into_iter().skip(1) {
                let key = &data[start..];
                if !key.is_empty() {
                    map.insert(key.to_string(), key.as_bytes()[0] as i64);
                }
            }
        });
        print_ghash_stats(&map);
        timed("string_lookup", || {
            for start in suffix_starts(&data) {
                let key = &data[start..];
                if !key.is_empty() {
                    assert_eq!(map[key], key.as_bytes()[0] as i64);
                }
            }
        });
        println!("========== ENDED {id} ==========\n");
    }

    fn int_ghash_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut ghash: LocalMap<u32, u32, KIND> = LocalMap::default();
        timed("int_insert", || {
            if USE_RESERVE_COUNT { ghash.reserve(count as usize); }
            let mut i = count;
            while i > 0 { i -= 1; ghash.insert(i, i); }
        });
        print_ghash_stats(&ghash);
        timed("int_lookup", || {
            let mut i = count;
            while i > 0 { i -= 1; assert_eq!(ghash[&i], i); }
        });
        timed("int_pop", || {
            // Upstream pops arbitrary entries checking key == value.
            let keys: Vec<u32> = ghash.keys().copied().collect();
            for k in keys { assert_eq!(ghash.remove(&k), Some(k)); }
        });
        assert_eq!(ghash.len(), 0);
        println!("========== ENDED {id} ==========\n");
    }

    fn int_map_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut map: LocalMap<u32, u32, KIND> = LocalMap::default();
        timed("int_insert", || {
            if USE_RESERVE_COUNT { map.reserve(count as usize); }
            let mut i = count;
            while i > 0 { i -= 1; map.insert(i, i); }
        });
        print_ghash_stats(&map);
        timed("int_lookup", || {
            let mut i = count;
            while i > 0 { i -= 1; assert_eq!(map[&i], i); }
        });
        timed("int_pop", || {
            let mut i = count;
            while i > 0 { i -= 1; assert_eq!(map.remove(&i), Some(i)); }
        });
        assert_eq!(map.len(), 0);
        println!("========== ENDED {id} ==========\n");
    }

    fn randint_ghash_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut rng = Rng::new(1);
        let data: Vec<u32> = (0..count).map(|_| rng.get_uint()).collect();
        let mut ghash: LocalMap<u32, u32, KIND> = LocalMap::default();
        timed("int_insert", || {
            if USE_RESERVE_COUNT { ghash.reserve(count as usize); }
            for &dt in &data { ghash.insert(dt, dt); }
        });
        print_ghash_stats(&ghash);
        timed("int_lookup", || {
            for &dt in &data { assert_eq!(ghash[&dt], dt); }
        });
        println!("========== ENDED {id} ==========\n");
    }

    fn randint_map_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut rng = Rng::new(1);
        let data: Vec<u32> = (0..count).map(|_| rng.get_uint()).collect();
        let mut map: LocalMap<u32, u32, KIND> = LocalMap::default();
        timed("int_insert", || {
            if USE_RESERVE_COUNT { map.reserve(count as usize); }
            for &dt in &data { map.insert(dt, dt); }
        });
        print_ghash_stats(&map);
        timed("int_lookup", || {
            for &dt in &data { assert_eq!(map[&dt], dt); }
        });
        println!("========== ENDED {id} ==========\n");
    }

    fn int4_ghash_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut rng = Rng::new(1);
        let data: Vec<[u32; 4]> = (0..count)
            .map(|_| [rng.get_uint(), rng.get_uint(), rng.get_uint(), rng.get_uint()])
            .collect();
        let mut ghash: LocalMap<[u32; 4], u32, KIND> = LocalMap::default();
        timed("int_v4_insert", || {
            if USE_RESERVE_COUNT { ghash.reserve(count as usize); }
            for (i, v) in data.iter().enumerate() { ghash.insert(*v, i as u32); }
        });
        print_ghash_stats(&ghash);
        timed("int_v4_lookup", || {
            for (i, v) in data.iter().enumerate() { assert_eq!(ghash[v], i as u32); }
        });
        println!("========== ENDED {id} ==========\n");
    }

    fn int4_map_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut rng = Rng::new(1);
        let data: Vec<[u32; 4]> = (0..count)
            .map(|_| [rng.get_uint(), rng.get_uint(), rng.get_uint(), rng.get_uint()])
            .collect();
        let mut map: LocalMap<[u32; 4], u32, KIND> = LocalMap::default();
        timed("int_v4_insert", || {
            if USE_RESERVE_COUNT { map.reserve(count as usize); }
            for (i, v) in data.iter().enumerate() { map.insert(*v, i as u32); }
        });
        print_ghash_stats(&map);
        timed("int_v4_lookup", || {
            for (i, v) in data.iter().enumerate() { assert_eq!(map[v], i as u32); }
        });
        println!("========== ENDED {id} ==========\n");
    }

    fn multi_small_ghash_tests_one<const KIND: u8>(
        ghash: &mut LocalMap<u32, u32, KIND>, rng: &mut Rng, count: usize,
    ) {
        let data: Vec<u32> = (0..count).map(|_| rng.get_uint()).collect();
        if USE_RESERVE_COUNT { ghash.reserve(count); }
        for &dt in &data { ghash.insert(dt, dt); }
        for &dt in &data { assert_eq!(ghash[&dt], dt); }
        ghash.clear();
    }

    fn multi_small_ghash_tests<const KIND: u8>(id: &str, count: u32) {
        println!("\n========== STARTING {id} ==========");
        let mut ghash: LocalMap<u32, u32, KIND> = LocalMap::default();
        let mut rng = Rng::new(1);
        timed("multi_small_ghash", || {
            let mut i = count;
            while i > 0 {
                i -= 1;
                let n = (1 + (rng.get_int() % TESTCASE_SIZE_SMALL as i32)
                    * if i % 100 == 0 { 100 } else if i % 10 == 0 { 10 } else { 1 })
                    as usize;
                multi_small_ghash_tests_one(&mut ghash, &mut rng, n);
            }
        });
        timed("multi_small2_ghash", || {
            let mut i = count;
            while i > 0 {
                i -= 1;
                let n = (1 + (rng.get_int() % TESTCASE_SIZE_SMALL as i32) / 2
                    * if i % 100 == 0 { 100 } else if i % 10 == 0 { 10 } else { 1 })
                    as usize;
                multi_small_ghash_tests_one(&mut ghash, &mut rng, n);
            }
        });
        println!("========== ENDED {id} ==========\n");
    }

    #[test]
    #[ignore = "benchmark"]
    fn ghash_text_ghash() { str_ghash_tests::<DEFAULT>("StrGHash - GHash"); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_text_murmur2a() { str_ghash_tests::<MURMUR>("StrGHash - Murmur"); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_text_map() { str_map_tests::<DEFAULT>("StrMap - DefaultHash"); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_ghash_12000() { int_ghash_tests::<DEFAULT>("IntGHash - GHash - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_ghash_100000000() { int_ghash_tests::<DEFAULT>("IntGHash - GHash - 100000000", 100_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_murmur2a_12000() { int_ghash_tests::<MURMUR>("IntGHash - Murmur - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_murmur2a_100000000() { int_ghash_tests::<MURMUR>("IntGHash - Murmur - 100000000", 100_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_map_12000() { int_map_tests::<DEFAULT>("IntMap - DefaultHash - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_map_100000000() { int_map_tests::<DEFAULT>("IntMap - DefaultHash - 100000000", 100_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_ghash_12000() { randint_ghash_tests::<DEFAULT>("RandIntGHash - GHash - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_ghash_50000000() { randint_ghash_tests::<DEFAULT>("RandIntGHash - GHash - 50000000", 50_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_murmur2a_12000() { randint_ghash_tests::<MURMUR>("RandIntGHash - Murmur - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_murmur2a_50000000() { randint_ghash_tests::<MURMUR>("RandIntGHash - Murmur - 50000000", 50_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_map_12000() { randint_map_tests::<DEFAULT>("RandIntMap - DefaultHash - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_map_50000000() { randint_map_tests::<DEFAULT>("RandIntMap - DefaultHash - 50000000", 50_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_no_hash_12000() { randint_ghash_tests::<NOHASH>("RandIntGHash - No Hash - 12000", 12000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int_rand_no_hash_50000000() { randint_ghash_tests::<NOHASH>("RandIntGHash - No Hash - 50000000", 50_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int4_ghash_2000() { int4_ghash_tests::<DEFAULT>("Int4GHash - GHash - 2000", 2000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int4_ghash_20000000() { int4_ghash_tests::<DEFAULT>("Int4GHash - GHash - 20000000", 20_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int4_murmur2a_2000() { int4_ghash_tests::<MURMUR>("Int4GHash - Murmur - 2000", 2000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int4_murmur2a_20000000() { int4_ghash_tests::<MURMUR>("Int4GHash - Murmur - 20000000", 20_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int4_map_2000() { int4_map_tests::<DEFAULT>("Int4Map - DefaultHash - 2000", 2000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_int4_map_20000000() { int4_map_tests::<DEFAULT>("Int4Map - DefaultHash - 20000000", 20_000_000); // USE_BIG_TESTS upstream }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_multi_rand_int_ghash_2000() { multi_small_ghash_tests::<DEFAULT>("MultiSmall RandIntGHash - GHash - 2000", 2000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_multi_rand_int_ghash_200000() { multi_small_ghash_tests::<DEFAULT>("MultiSmall RandIntGHash - GHash - 200000", 200000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_multi_rand_int_murmur2a_2000() { multi_small_ghash_tests::<MURMUR>("MultiSmall RandIntGHash - Murmur2a - 2000", 2000); }
    #[test]
    #[ignore = "benchmark"]
    fn ghash_multi_rand_int_murmur2a_200000() { multi_small_ghash_tests::<MURMUR>("MultiSmall RandIntGHash - Murmur2a - 200000", 200000); }
}
