//! Drawing: element colours, world -> pixel buffer, brush cursor.
use crate::cell::{Cell, EMPTY};
use crate::element::El;
use crate::world::World;

const BG: (i32, i32, i32) = (12, 12, 18); // empty cells
const CURSOR: u32 = 0x00A0A0A0;

pub fn draw_world(world: &World, buf: &mut [u32]) {
    for (px, c) in buf.iter_mut().zip(world.cells.iter()) {
        *px = color(c, world.clock);
    }
}

/// Circle outline showing the brush size at (cx, cy).
pub fn draw_cursor(buf: &mut [u32], cx: i32, cy: i32, r: i32) {
    let r = r.max(1);
    for dy in -r - 1..=r + 1 {
        for dx in -r - 1..=r + 1 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if (d - r as f32).abs() < 0.5 {
                let (x, y) = (cx + dx, cy + dy);
                if World::in_bounds(x, y) {
                    buf[World::idx(x, y)] = CURSOR;
                }
            }
        }
    }
}

/// The colour of an element (used by the element bar in Step 11).
pub fn element_color(el: El, shade: u8, life: u8) -> u32 {
    color(&Cell { el, life, shade, ..EMPTY }, 0)
}

/// The colour of one cell. Edit here to restyle elements.
fn color(c: &Cell, clock: u8) -> u32 {
    let s = c.shade as i32;
    let l = c.life as i32;
    let col = match c.el {
        El::Empty => BG,
        El::Sand => vary((220, 190, 110), s, 18),
        El::Water => vary((40, 95, 210), s, 10),
        El::Lava => {
            // Shimmer: a triangle wave over time, offset per cell.
            let t = (s + clock as i32 * 2) & 127;
            let t = if t > 63 { 127 - t } else { t };
            (255, 70 + t * 2, 20)
        }
        // Bright yellow-white when fresh, red as it dies.
        El::Fire => (255, (70 + l * 3).min(235), (l * 3 - 90).clamp(0, 140)),
        El::Stone => vary((95, 95, 102), s, 14),
        El::Wood | El::Oil if c.life > 0 => {
            // Burning wood/oil flickers orange.
            let f = ((c.shade ^ clock.wrapping_mul(37)) & 63) as i32;
            (220 + f / 2, 80 + f, 20)
        }
        El::Wood => vary((110, 70, 38), s, 10),
        El::Steam => fade(vary((205, 205, 220), s, 8), l),
        El::Smoke => fade(vary((70, 70, 75), s, 8), l),
        El::Oil => vary((80, 52, 28), s, 6),
        El::Acid => vary((110, 235, 70), s, 18),
        El::Ice => vary((175, 220, 245), s, 10),
        El::Glass => vary((140, 178, 190), s, 5),
        El::Metal => vary((150, 156, 168), s, 7),
    };
    rgb(col)
}

/// Pack (r, g, b) into 0x00RRGGBB, clamping each channel.
#[inline]
fn rgb((r, g, b): (i32, i32, i32)) -> u32 {
    let c = |v: i32| v.clamp(0, 255) as u32;
    (c(r) << 16) | (c(g) << 8) | c(b)
}

/// Brighten/darken by up to `amt` based on the cell's random shade.
#[inline]
fn vary((r, g, b): (i32, i32, i32), shade: i32, amt: i32) -> (i32, i32, i32) {
    let d = shade % (2 * amt + 1) - amt;
    (r + d, g + d, b + d)
}

/// Blend towards the background; alpha 100 = full colour, 0 = invisible.
#[inline]
fn fade((r, g, b): (i32, i32, i32), alpha: i32) -> (i32, i32, i32) {
    let a = alpha.clamp(0, 100);
    (BG.0 + (r - BG.0) * a / 100, BG.1 + (g - BG.1) * a / 100, BG.2 + (b - BG.2) * a / 100)
}