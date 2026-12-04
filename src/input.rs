use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window};
use crate::config::{BRUSH_DEFAULT, BRUSH_MAX, BRUSH_MIN, SCALE_F};
use crate::element::El;
use crate::hud;
use crate::world::World;

/// Mouse position in world cells, or None if outside the window.
pub fn mouse_cell(window: &Window) -> Option<(i32, i32)> {
    window
        .get_unscaled_mouse_pos(MouseMode::Discard)
        .map(|(mx, my)| ((mx / SCALE_F) as i32, (my / SCALE_F) as i32))
}

pub struct Input {
    pub selected: El,
    pub radius: i32,
    pub paused: bool,
    pub mouse: Option<(i32, i32)>,
    /// Mouse position last frame while painting, for gap-free strokes.
    last_mouse: Option<(i32, i32)>,
}

impl Input {
    pub fn new() -> Self {
        Input { selected: El::Sand, radius: BRUSH_DEFAULT, paused: false, mouse: None, last_mouse: None }
    }

    pub fn update(&mut self, window: &Window, world: &mut World) {
        // Q / E: previous / next element. Space: pause. C: clear.
        if window.is_key_pressed(Key::Q, KeyRepeat::Yes) {
            self.selected = hud::cycle(self.selected, -1);
        }
        if window.is_key_pressed(Key::E, KeyRepeat::Yes) {
            self.selected = hud::cycle(self.selected, 1);
        }
        if window.is_key_pressed(Key::Space, KeyRepeat::No) {
            self.paused = !self.paused;
        }
        if window.is_key_pressed(Key::C, KeyRepeat::No) {
            world.clear();
        }

        // [ ] and the wheel change the brush size.
        if window.is_key_pressed(Key::LeftBracket, KeyRepeat::Yes) { self.radius -= 1; }
        if window.is_key_pressed(Key::RightBracket, KeyRepeat::Yes) { self.radius += 1; }
        if let Some((_, sy)) = window.get_scroll_wheel() {
            if sy > 0.0 { self.radius += 1 } else if sy < 0.0 { self.radius -= 1 }
        }
        self.radius = self.radius.clamp(BRUSH_MIN, BRUSH_MAX);

        // LMB paints the selected element, RMB erases.
        self.mouse = mouse_cell(window);
        let lmb = window.get_mouse_down(MouseButton::Left);
        let rmb = window.get_mouse_down(MouseButton::Right);
        match self.mouse {
            Some(m) if lmb || rmb => {
                let el = if rmb { El::Empty } else { self.selected };
                world.paint_line(self.last_mouse.unwrap_or(m), m, self.radius, el);
                self.last_mouse = Some(m);
            }
            _ => self.last_mouse = None,
        }
    }
}