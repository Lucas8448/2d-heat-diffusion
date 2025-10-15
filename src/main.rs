use macroquad::prelude::*;

const KAPPA: f32 = 1.18e-5;
const DX: f32 = 0.01;
const DT: f32 = 0.5;
const ALPHA: f32 = KAPPA * DT / (DX * DX);

const WIDTH: usize = 200;
const HEIGHT: usize = 100;
const SCALE: f32 = 5.0;
const BETA: f32 = 0.001;
const AMBIENT: f32 = 0.0;

fn temp_to_color(t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    if t < 0.2 {
        Color::new(0.1 + 0.3 * t, 0.1 + 0.3 * t, 0.15 + 0.4 * t, 1.0)
    } else if t < 0.4 {
        Color::new(0.6 * t, 0.0, 0.0, 1.0)
    } else if t < 0.7 {
        Color::new(1.2 * (t - 0.2), 0.4 * (t - 0.2), 0.0, 1.0)
    } else {
        Color::new(1.0, 0.8 + 0.2 * (t - 0.7), 0.4 + 0.6 * (t - 0.7), 1.0)
    }
}

#[macroquad::main("2D Heat Diffusion — Realistic Steel")]
async fn main() {
    let mut grid = vec![vec![0.0f32; WIDTH]; HEIGHT];
    let mut new_grid = grid.clone();

    loop {
        clear_background(Color::new(0.12, 0.13, 0.15, 1.0));

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let gx = (mx / SCALE) as i32;
            let gy = (my / SCALE) as i32;
            let radius = 6;
            for y in (gy - radius)..=(gy + radius) {
                for x in (gx - radius)..=(gx + radius) {
                    if x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 {
                        let dx = x - gx;
                        let dy = y - gy;
                        let dist2 = (dx * dx + dy * dy) as f32;
                        if dist2 < (radius * radius) as f32 {
                            grid[y as usize][x as usize] +=
                                0.02 * (1.0 - dist2 / (radius * radius) as f32);
                        }
                    }
                }
            }
        }

        for y in 1..HEIGHT - 1 {
            for x in 1..WIDTH - 1 {
                let center = grid[y][x];
                let up = grid[y - 1][x];
                let down = grid[y + 1][x];
                let left = grid[y][x - 1];
                let right = grid[y][x + 1];
                new_grid[y][x] =
                    center + ALPHA * (up + down + left + right - 4.0 * center);
            }
        }

        std::mem::swap(&mut grid, &mut new_grid);

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                grid[y][x] -= BETA * (grid[y][x] - AMBIENT);
            }
        }

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let color = temp_to_color(grid[y][x]);
                draw_rectangle(
                    x as f32 * SCALE,
                    y as f32 * SCALE,
                    SCALE,
                    SCALE,
                    color,
                );
            }
        }

        next_frame().await;
    }
}