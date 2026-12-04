//! Liquids: fall like powder, then flow sideways to level out.
//! `spread` = how many cells sideways it may travel in one step.
use super::World;
use crate::element::El;

impl World {
    pub(super) fn update_liquid(&mut self, x: i32, y: i32, el: El, spread: i32) {
        let d = el.density();

        // Fall straight down.
        if self.can_enter(x, y + 1, d) {
            self.swap(x, y, x, y + 1);
            return;
        }

        // Fall diagonally.
        let dir = self.rng.dir();
        for dx in [dir, -dir] {
            if self.can_enter(x + dx, y + 1, d) {
                self.swap(x, y, x + dx, y + 1);
                return;
            }
        }

        // Flow sideways up to `spread` cells in one step.
        for dx in [dir, -dir] {
            let mut tx = x;
            for _ in 0..spread {
                if self.can_enter(tx + dx, y, d) {
                    tx += dx;
                } else {
                    break;
                }
            }
            if tx != x {
                self.swap(x, y, tx, y);
                return;
            }
        }
    }
}