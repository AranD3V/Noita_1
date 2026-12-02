use crate::config::AMBIENT_TEMP;
use crate::element::El;

#[derive(Clone, Copy)]
pub struct Cell {
    pub el: El,
    /// Lifetime for fire/gases; burn timer for wood/oil (0 = not burning);
    /// boiling/melting progress for water and ice.
    pub life: u8,
    /// Per-cell random value for colour variation.
    pub shade: u8,
    /// Frame stamp so a cell that moved this frame isn't updated twice.
    pub clock: u8,
    /// Rigid body this cell belongs to (0 = none). Used from Step 8.
    pub body: u16,
    /// Temperature in °C. Used from Step 10.
    pub temp: f32,
}

pub const EMPTY: Cell =
    Cell { el: El::Empty, life: 0, shade: 0, clock: 0, body: 0, temp: AMBIENT_TEMP };