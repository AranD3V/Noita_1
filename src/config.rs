//! Global constants: world size, window scale, neighbour offsets.
use minifb::Scale;

pub const W: usize = 320;              // world width in cells
pub const H: usize = 180;              // world height in cells
pub const SCALE: Scale = Scale::X4;    // each cell = 4x4 screen pixels
pub const SCALE_F: f32 = 4.0;          // same, for mouse -> cell maths
pub const AMBIENT_TEMP: f32 = 20.0;    // room temperature, °C
pub const TARGET_FPS: usize = 60;

pub const BRUSH_MIN: i32 = 1;
pub const BRUSH_MAX: i32 = 30;
pub const BRUSH_DEFAULT: i32 = 4;

/// 4-way neighbours: up, right, down, left.
pub const N4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// 8-way neighbours (includes diagonals).
pub const N8: [(i32, i32); 8] = [
    (-1, -1), (0, -1), (1, -1),
    (-1, 0),           (1, 0),
    (-1, 1),  (0, 1),  (1, 1),
];