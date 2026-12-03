//! Powders (sand): fall down, or slide diagonally to form piles.
use super::World;
use crate::element::El;

impl World {
    pub(super) fn update_powder(&mut self, x: i32, y: i32, el: El) {
        let d = el.density();

        // Fall straight down.
        if self.can_enter(x, y + 1, d) {
            self.swap(x, y, x, y + 1);
            return;
        }

        // Otherwise slide diagonally (random side first).
        let dir = self.rng.dir();
        for dx in [dir, -dir] {
            if self.can_enter(x + dx, y + 1, d) {
                self.swap(x, y, x + dx, y + 1);
                return;
            }
        }
    }
}