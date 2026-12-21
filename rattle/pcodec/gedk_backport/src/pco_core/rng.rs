//! Minimal inlined `Xoroshiro128PlusPlus` matching `rand_xoshiro 0.6.0`.

#[derive(Clone, Debug)]
pub struct Xoroshiro128PlusPlus {
    s0: u64,
    s1: u64,
}

impl Xoroshiro128PlusPlus {
    /// Matches `rand_xoshiro 0.6.0`: `SplitMix64::seed_from_u64(seed)` feeding
    /// two `SplitMix64::next_u64` calls into `[s0, s1]`.
    pub fn seed_from_u64(mut sm_state: u64) -> Self {
        let mut next_sm = || {
            sm_state = sm_state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = sm_state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let s0 = next_sm();
        let s1 = next_sm();
        if s0 == 0 && s1 == 0 {
            Self { s0: 0, s1: 1 }
        } else {
            Self { s0, s1 }
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let s0 = self.s0;
        let mut s1 = self.s1;
        let result = s0.wrapping_add(s1).rotate_left(17).wrapping_add(s0);
        s1 ^= s0;
        self.s0 = s0.rotate_left(49) ^ s1 ^ (s1 << 21);
        self.s1 = s1.rotate_left(28);
        result
    }
}
