use heat_diffusion::simulation::{HEIGHT, HeatSimulation, WIDTH, temp_to_rgb8};
use image::{Rgb, RgbImage};
use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

const CELL_SIZE: u32 = 4;
const FRAME_GAP: u32 = 12;
const TOTAL_STEPS: usize = 900;

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/demo.png".to_string());

    let mut simulation = HeatSimulation::new();
    seed_heat(&mut simulation);

    let checkpoints = [0, TOTAL_STEPS / 4, TOTAL_STEPS / 2, TOTAL_STEPS];
    let mut frames = Vec::with_capacity(checkpoints.len());
    let mut current_step = 0;

    for checkpoint in checkpoints {
        while current_step < checkpoint {
            simulation.step();
            current_step += 1;
        }
        frames.push(render_frame(&simulation));
    }

    write_montage(&frames, &output_path)?;
    println!("wrote {output_path}");

    Ok(())
}

fn seed_heat(simulation: &mut HeatSimulation) {
    let sources = [
        (WIDTH as i32 / 3, HEIGHT as i32 / 2),
        ((WIDTH as i32 * 2) / 3, HEIGHT as i32 / 2),
    ];

    for _ in 0..80 {
        for (x, y) in sources {
            simulation.inject_heat(x, y, 8);
        }
    }
}

fn render_frame(simulation: &HeatSimulation) -> RgbImage {
    let frame_width = WIDTH as u32 * CELL_SIZE;
    let frame_height = HEIGHT as u32 * CELL_SIZE;
    let mut image = RgbImage::new(frame_width, frame_height);

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let color = Rgb(temp_to_rgb8(simulation.temperature(x, y)));
            let px = x as u32 * CELL_SIZE;
            let py = y as u32 * CELL_SIZE;

            for dy in 0..CELL_SIZE {
                for dx in 0..CELL_SIZE {
                    image.put_pixel(px + dx, py + dy, color);
                }
            }
        }
    }

    image
}

fn write_montage(frames: &[RgbImage], output_path: &str) -> Result<(), Box<dyn Error>> {
    let frame_width = WIDTH as u32 * CELL_SIZE;
    let frame_height = HEIGHT as u32 * CELL_SIZE;
    let montage_width = frame_width * frames.len() as u32 + FRAME_GAP * (frames.len() as u32 - 1);
    let mut montage = RgbImage::from_pixel(montage_width, frame_height, Rgb([30, 33, 38]));

    for (index, frame) in frames.iter().enumerate() {
        let x_offset = index as u32 * (frame_width + FRAME_GAP);

        for y in 0..frame_height {
            for x in 0..frame_width {
                montage.put_pixel(x_offset + x, y, *frame.get_pixel(x, y));
            }
        }
    }

    if let Some(parent) = Path::new(output_path).parent() {
        fs::create_dir_all(parent)?;
    }

    montage.save(output_path)?;

    Ok(())
}
