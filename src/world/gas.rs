//! Gases (steam, smoke): rise, drift, fade out. Some steam condenses to water.
use super::World;
use crate::element::El;

impl World {
    pub(super) fn update_gas(&mut self, x: i32, y: i32) {
        let i = Self::idx(x, y);
        let c = self.cells[i];

        // Lifetime over: vanish (steam sometimes condenses into water).
        if c.life == 0 {
            let el = if c.el == El::Steam && self.rng.chance(5) { El::Water } else { El::Empty };
            self.set(x, y, el);
            return;
        }
        self.cells[i].life = c.life - 1;

        // Rise (can bubble up through liquids).
        let dx = self.rng.range(0, 3) as i32 - 1;
        let up = self.el(x + dx, y - 1);
        if matches!(up, El::Empty | El::Water | El::Oil | El::Acid) {
            self.swap(x, y, x + dx, y - 1);
            return;
        }

        // Blocked above: drift sideways.
        let dx = self.rng.dir();
        if self.el(x + dx, y) == El::Empty {
            self.swap(x, y, x + dx, y);
        }
    }
}