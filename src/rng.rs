pub srtuct Rng(pub u32);
impl Rng{
    #[incline]
    pub fn next(&mut self) -> u32{
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    #[inline]
    pub fn chance(&mut self, n: u32) -> bool { self.next() % n == 0 }
    /// Randomly +1 or -1.
    #[inline]
    pub fn dir(&mut self) -> i32 { if self.next() & 1 == 0 { 1 } else { -1 } }
    /// Uniform in [lo, hi).
    #[inline]
    pub fn range(&mut self, lo: u32, hi: u32) -> u32 { lo + self.next() % (hi - lo) }
}