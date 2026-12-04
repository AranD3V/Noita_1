use crate::element::El;

/// The paintable elements, in order. Add new elements here.
pub const PALETTE: [El; 13] = [
    El::Sand, El::Water, El::Oil, El::Acid, El::Lava, El::Fire, El::Steam,
    El::Smoke, El::Stone, El::Metal, El::Wood, El::Glass, El::Ice,
];

/// Step along PALETTE from `el`, wrapping around the ends.
pub fn cycle(el: El, step: i32) -> El {
    let n = PALETTE.len() as i32;
    let i = PALETTE.iter().position(|&e| e == el).unwrap_or(0) as i32;
    PALETTE[(i + step).rem_euclid(n) as usize]
}