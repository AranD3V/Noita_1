//! The world grid: storage, low-level helpers, and the per-frame step.
mod powder;

use crate::cell::{Cell, EMPTY};
use crate::config::{H, W};
use crate::element::El;
use crate::rng::Rng;

pub struct World {
    pub cells: Vec<Cell>,
    /// Frame counter (wraps). Used to stamp cells that already moved.
    pub clock: u8,
    rng: Rng,
}

impl World {
    pub fn new() -> Self {
        World { cells: vec![EMPTY; W * H], clock: 0, rng: Rng(0x9E37_79B9) }
    }

    #[inline]
    pub fn in_bounds(x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H
    }

    #[inline]
    pub fn idx(x: i32, y: i32) -> usize {
        y as usize * W + x as usize
    }

    /// Element at (x, y). Out of bounds reads as Stone, so the screen edge is a wall.
    #[inline]
    fn el(&self, x: i32, y: i32) -> El {
        if Self::in_bounds(x, y) { self.cells[Self::idx(x, y)].el } else { El::Stone }
    }

    /// Can something of `density` move into (x, y)?
    #[inline]
    fn can_enter(&self, x: i32, y: i32, density: u8) -> bool {
        self.el(x, y).density() < density
    }

    /// Place an element with an explicit lifetime.
    fn spawn(&mut self, x: i32, y: i32, el: El, life: u8) {
        if !Self::in_bounds(x, y) {
            return;
        }
        let shade = self.rng.next() as u8;
        self.cells[Self::idx(x, y)] =
            Cell { el, life, shade, clock: self.clock, body: 0, temp: el.initial_temp() };
    }

    /// Place an element with its default (randomised) lifetime.
    fn set(&mut self, x: i32, y: i32, el: El) {
        let life = match el {
            El::Fire => self.rng.range(30, 70),
            El::Smoke => self.rng.range(60, 120),
            El::Steam => self.rng.range(80, 160),
            _ => 0,
        } as u8;
        self.spawn(x, y, el, life);
    }

    /// Swap two cells and mark both as updated this frame.
    #[inline]
    fn swap(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        let (a, b) = (Self::idx(x1, y1), Self::idx(x2, y2));
        self.cells.swap(a, b);
        self.cells[a].clock = self.clock;
        self.cells[b].clock = self.clock;
    }

    pub fn clear(&mut self) {
        self.cells.fill(EMPTY);
    }

    /// Advance the simulation by one frame.
    pub fn step(&mut self) {
        self.clock = self.clock.wrapping_add(1);
        // Alternate horizontal scan direction each frame to avoid left/right bias.
        let ltr = self.clock & 1 == 0;
        for y in (0..H as i32).rev() {
            for i in 0..W as i32 {
                let x = if ltr { i } else { W as i32 - 1 - i };
                let c = self.cells[Self::idx(x, y)];
                if c.clock == self.clock {
                    continue;
                }
                match c.el {
                    El::Sand => self.update_powder(x, y, El::Sand),
                    _ => {}
                }
            }
        }
    }
}