//! Brush painting: how each element is placed by the mouse.
use super::World;
use crate::element::El;

impl World {
    /// Paint a filled circle of radius `r` centred at (cx, cy).
    pub fn paint(&mut self, cx: i32, cy: i32, r: i32, el: El) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                if Self::in_bounds(x, y) {
                    self.paint_cell(x, y, el);
                }
            }
        }
    }

    /// Paint along the segment so fast mouse moves don't leave gaps.
    pub fn paint_line(&mut self, from: (i32, i32), to: (i32, i32), r: i32, el: El) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs()).max(1);
        for s in 0..=steps {
            self.paint(from.0 + dx * s / steps, from.1 + dy * s / steps, r, el);
        }
    }

    fn paint_cell(&mut self, x: i32, y: i32, el: El) {
        let cur = self.el(x, y);
        match el {
            El::Empty => self.set(x, y, El::Empty), // eraser
            // Solids fill solidly (Step 8 turns them into rigid bodies).
            _ if el.is_solid() => {
                if cur == El::Empty {
                    self.set(x, y, el);
                }
            }
            // Fire half-fills empty or smoky space.
            El::Fire => {
                if matches!(cur, El::Empty | El::Smoke | El::Steam) && self.rng.chance(2) {
                    self.set(x, y, el);
                }
            }
            // Sprinkle loose materials so they look granular.
            _ => {
                if cur == El::Empty && self.rng.chance(4) {
                    self.set(x, y, el);
                }
            }
        }
    }
}