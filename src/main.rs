use heat_diffusion::simulation::{HEIGHT, HeatSimulation, SCALE, WIDTH, temp_to_rgb_components};
use macroquad::prelude::*;

fn temp_to_color(t: f32) -> Color {
    let [r, g, b] = temp_to_rgb_components(t);
    Color::new(r, g, b, 1.0)
}

#[macroquad::main("2D Heat Diffusion — Realistic Steel")]
async fn main() {
    let mut simulation = HeatSimulation::new();

    loop {
        clear_background(Color::new(0.12, 0.13, 0.15, 1.0));

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let gx = (mx / SCALE) as i32;
            let gy = (my / SCALE) as i32;
            simulation.inject_heat(gx, gy, 6);
        }

        simulation.step();

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let color = temp_to_color(simulation.temperature(x, y));
                draw_rectangle(x as f32 * SCALE, y as f32 * SCALE, SCALE, SCALE, color);
            }
        }

        next_frame().await;
    }
}
