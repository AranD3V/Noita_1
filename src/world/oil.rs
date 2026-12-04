use super::World;
use crate::config::N8;
use crate::element::El;

impl World {
    pub(super) fn update_oil(&mut self, x: i32, y: i32) {
        if self.cells[Self::idx(x, y)].life > 0 && self.burn_oil(x, y) {
            return; // burnt away
        }
        self.update_liquid(x, y, El::Oil, 4);
    }

    /// One frame of burning. Returns true if the oil burnt away.
    fn burn_oil(&mut self, x: i32, y: i32) -> bool {
        let i = Self::idx(x, y);
        let life = self.cells[i].life;
        if life <= 1 {
            let el = if self.rng.chance(2) { El::Smoke } else { El::Empty };
            self.set(x, y, el);
            return true;
        }
        self.cells[i].life = life - 1;

        // Flames and thick smoke above.
        let dx = self.rng.range(0, 3) as i32 - 1;
        if self.el(x + dx, y - 1) == El::Empty {
            if self.rng.chance(6) {
                self.set(x + dx, y - 1, El::Smoke);
            } else if self.rng.chance(2) {
                let life = self.rng.range(10, 30) as u8;
                self.spawn(x + dx, y - 1, El::Fire, life);
            }
        }

        // Spread: very fast through oil, slower to wood.
        for (dx, dy) in N8 {
            let (nx, ny) = (x + dx, y + dy);
            match self.el(nx, ny) {
                El::Oil if self.rng.chance(4) => self.ignite(nx, ny),
                El::Wood if self.rng.chance(30) => self.ignite(nx, ny),
                _ => {}
            }
        }
        false
    }
}