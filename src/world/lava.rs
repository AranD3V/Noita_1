use super::World;
use crate::config::N4;
use crate::element::El;

/// Stone formed when lava meets water starts this hot (°C): it glows, then cools.
const FRESH_ROCK_TEMP: f32 = 600.0;

impl World {
    pub(super) fn update_lava(&mut self, x: i32, y: i32) {
        for (dx, dy) in N4 {
            let (nx, ny) = (x + dx, y + dy);
            match self.el(nx, ny) {
                El::Water => {
                    // Quench: lava hardens (still hot), water flashes to steam.
                    self.set(x, y, El::Stone);
                    self.cells[Self::idx(x, y)].temp = FRESH_ROCK_TEMP;
                    self.set(nx, ny, El::Steam);
                    return;
                }
                El::Wood if self.rng.chance(6) => self.ignite(nx, ny),
                El::Oil => self.ignite(nx, ny),
                El::Sand if self.rng.chance(40) => self.set(nx, ny, El::Glass),
                _ => {}
            }
        }

        // Occasional spark above the surface.
        if self.el(x, y - 1) == El::Empty && self.rng.chance(400) {
            let life = self.rng.range(5, 15) as u8;
            self.spawn(x, y - 1, El::Fire, life);
        }

        // Viscous: only moves every other frame on average, spreads slowly.
        if self.rng.chance(2) {
            self.update_liquid(x, y, El::Lava, 2);
        }
    }
}