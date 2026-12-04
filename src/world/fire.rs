//! Fire: spreads to wood, is put out by water, flickers upward, burns out.
use super::World;
use crate::config::{N4, N8};
use crate::element::El;

impl World {
    pub(super) fn update_fire(&mut self, x: i32, y: i32) {
        // Water extinguishes fire and turns to steam.
        for (dx, dy) in N4 {
            if self.el(x + dx, y + dy) == El::Water {
                self.set(x + dx, y + dy, El::Steam);
                self.set(x, y, El::Empty);
                return;
            }
        }

        // Ignite nearby wood (slowly) and oil (quickly).
        for (dx, dy) in N8 {
            let (nx, ny) = (x + dx, y + dy);
            match self.el(nx, ny) {
                El::Wood if self.rng.chance(15) => self.ignite(nx, ny),
                El::Oil if self.rng.chance(3) => self.ignite(nx, ny),
                _ => {}
            }
        }

        // Age; when lifetime runs out, leave smoke (sometimes) or nothing.
        let i = Self::idx(x, y);
        let life = self.cells[i].life;
        if life == 0 {
            let el = if self.rng.chance(4) { El::Smoke } else { El::Empty };
            self.set(x, y, el);
            return;
        }
        self.cells[i].life = life - 1;

        // Flicker upward (through air, smoke or steam), or drift sideways if blocked.
        let dx = self.rng.range(0, 3) as i32 - 1;
        if matches!(self.el(x + dx, y - 1), El::Empty | El::Smoke | El::Steam) {
            self.swap(x, y, x + dx, y - 1);
        } else {
            let dx = self.rng.dir();
            if self.el(x + dx, y) == El::Empty && self.rng.chance(2) {
                self.swap(x, y, x + dx, y);
            }
        }
    }
}