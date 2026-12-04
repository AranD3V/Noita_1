mod cell;
mod config;
mod element;
mod hud;
mod input;
mod render;
mod rng;
mod world;

use minifb::{Key, Window, WindowOptions};
use config::{H, SCALE, TARGET_FPS, W};
use input::Input;
use world::World;

fn main() {
    let mut window = Window::new("Sand Sim", W, H, WindowOptions { scale: SCALE, ..WindowOptions::default() })
        .expect("failed to open window");
    window.set_target_fps(TARGET_FPS);

    let mut buf = vec![0u32; W * H];
    let mut world = World::new();
    let mut input = Input::new();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        input.update(&window, &mut world);
        if !input.paused {
            world.step();
        }
        render::draw_world(&world, &mut buf);
        if let Some((mx, my)) = input.mouse {
            render::draw_cursor(&mut buf, mx, my, input.radius);
        }
        window.update_with_buffer(&buf, W, H).expect("failed to present frame");
    }
}