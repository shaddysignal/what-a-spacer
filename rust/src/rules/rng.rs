//! One seeded random source for the server, plus the two containers the rules draw from.

/// Small deterministic generator (xorshift64*). Not for security; the point is that a logged seed
/// replays a session.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        // splitmix64 step so that small or zero seeds still give a well-mixed, non-zero state
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        Rng { state: if z == 0 { 0x2545_F491_4F6C_DD1D } else { z } }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in `[0, n)`; 0 when `n` is 0.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    /// Uniform in `[lo, hi)`.
    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            items.get(self.below(items.len()))
        }
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// Ordered pile: draw from the top, discard aside, reshuffle the discards when it runs out.
#[derive(Debug, Clone)]
pub struct Deck<T> {
    draw: Vec<T>,
    discard: Vec<T>,
}

impl<T> Deck<T> {
    pub fn new(mut cards: Vec<T>, rng: &mut Rng) -> Self {
        rng.shuffle(&mut cards);
        Deck { draw: cards, discard: Vec::new() }
    }

    pub fn draw(&mut self, rng: &mut Rng) -> Option<T> {
        if self.draw.is_empty() {
            std::mem::swap(&mut self.draw, &mut self.discard);
            rng.shuffle(&mut self.draw);
        }
        self.draw.pop()
    }

    pub fn discard(&mut self, card: T) {
        self.discard.push(card);
    }

    pub fn remaining(&self) -> usize {
        self.draw.len()
    }
}

/// Unordered pool: draw one at random; what is drawn stays out until put back.
#[derive(Debug, Clone)]
pub struct Pool<T> {
    items: Vec<T>,
}

impl<T> Pool<T> {
    pub fn new(items: Vec<T>) -> Self {
        Pool { items }
    }

    pub fn draw(&mut self, rng: &mut Rng) -> Option<T> {
        if self.items.is_empty() {
            None
        } else {
            let i = rng.below(self.items.len());
            Some(self.items.swap_remove(i))
        }
    }

    pub fn put(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        assert_ne!(Rng::new(1).next_u64(), Rng::new(2).next_u64());
    }

    #[test]
    fn unit_stays_in_range_and_spreads() {
        let mut rng = Rng::new(0);
        let mut sum = 0.0;
        for _ in 0..10_000 {
            let v = rng.unit();
            assert!((0.0..1.0).contains(&v));
            sum += v;
        }
        let mean = sum / 10_000.0;
        assert!((0.45..0.55).contains(&mean), "mean {mean}");
    }

    #[test]
    fn below_handles_zero_and_bounds() {
        let mut rng = Rng::new(7);
        assert_eq!(rng.below(0), 0);
        for _ in 0..1000 {
            assert!(rng.below(5) < 5);
        }
    }

    #[test]
    fn deck_reshuffles_discards() {
        let mut rng = Rng::new(3);
        let mut deck = Deck::new(vec![1, 2, 3], &mut rng);
        let mut seen = Vec::new();
        for _ in 0..3 {
            let c = deck.draw(&mut rng).unwrap();
            seen.push(c);
            deck.discard(c);
        }
        seen.sort();
        assert_eq!(seen, vec![1, 2, 3]);
        assert_eq!(deck.remaining(), 0);
        assert!(deck.draw(&mut rng).is_some());
    }

    #[test]
    fn pool_draws_each_item_once() {
        let mut rng = Rng::new(9);
        let mut pool = Pool::new(vec!['a', 'b', 'c']);
        let mut seen = vec![pool.draw(&mut rng).unwrap(), pool.draw(&mut rng).unwrap(), pool.draw(&mut rng).unwrap()];
        seen.sort();
        assert_eq!(seen, vec!['a', 'b', 'c']);
        assert!(pool.draw(&mut rng).is_none());
        pool.put('z');
        assert_eq!(pool.len(), 1);
    }
}
