use super::World;
use crate::config::N4;
use crate::element::El;

/// How quickly acid eats each material: 1 in N chance per frame of contact.
fn dissolve_chance(el: El) -> Option<u32> {
    match el {
        El::Sand | El::Stone | El::Wood | El::Ice | El::Oil => Some(8),
        El::Metal => Some(40), // corrodes, but slowly
        _ => None,
    }
}

impl World {
    pub(super) fn update_acid(&mut self, x: i32, y: i32) {
        let (dx, dy) = N4[self.rng.range(0, 4) as usize];
        let (nx, ny) = (x + dx, y + dy);

        if Self::in_bounds(nx, ny) {
            match self.el(nx, ny) {
                El::Lava => {
                    self.set(x, y, El::Smoke); // boiled away
                    return;
                }
                El::Water if self.rng.chance(400) => {
                    self.set(x, y, El::Water); // diluted
                    return;
                }
                el => {
                    if let Some(n) = dissolve_chance(el) {
                        if self.rng.chance(n) {
                            let fume = if self.rng.chance(3) { El::Smoke } else { El::Empty };
                            self.set(nx, ny, fume);
                            // Acid is consumed by the reaction now and then.
                            if self.rng.chance(3) {
                                self.set(x, y, El::Empty);
                                return;
                            }
                        }
                    }
                }
            }
        }
        self.update_liquid(x, y, El::Acid, 3);
    }
}