pub const KAPPA: f32 = 1.18e-5;
pub const DX: f32 = 0.01;
pub const DT: f32 = 0.5;
pub const ALPHA: f32 = KAPPA * DT / (DX * DX);

pub const WIDTH: usize = 200;
pub const HEIGHT: usize = 100;
pub const SCALE: f32 = 5.0;
pub const BETA: f32 = 0.001;
pub const AMBIENT: f32 = 0.0;

pub struct HeatSimulation {
    grid: Vec<Vec<f32>>,
    new_grid: Vec<Vec<f32>>,
}

impl HeatSimulation {
    pub fn new() -> Self {
        let grid = vec![vec![0.0; WIDTH]; HEIGHT];
        let new_grid = grid.clone();

        Self { grid, new_grid }
    }

    pub fn inject_heat(&mut self, gx: i32, gy: i32, radius: i32) {
        for y in (gy - radius)..=(gy + radius) {
            for x in (gx - radius)..=(gx + radius) {
                if x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 {
                    let dx = x - gx;
                    let dy = y - gy;
                    let dist2 = (dx * dx + dy * dy) as f32;
                    if dist2 < (radius * radius) as f32 {
                        self.grid[y as usize][x as usize] +=
                            0.02 * (1.0 - dist2 / (radius * radius) as f32);
                    }
                }
            }
        }
    }

    pub fn step(&mut self) {
        for y in 1..HEIGHT - 1 {
            for x in 1..WIDTH - 1 {
                let center = self.grid[y][x];
                let up = self.grid[y - 1][x];
                let down = self.grid[y + 1][x];
                let left = self.grid[y][x - 1];
                let right = self.grid[y][x + 1];
                self.new_grid[y][x] = center + ALPHA * (up + down + left + right - 4.0 * center);
            }
        }

        std::mem::swap(&mut self.grid, &mut self.new_grid);

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                self.grid[y][x] -= BETA * (self.grid[y][x] - AMBIENT);
            }
        }
    }

    pub fn temperature(&self, x: usize, y: usize) -> f32 {
        self.grid[y][x]
    }
}

impl Default for HeatSimulation {
    fn default() -> Self {
        Self::new()
    }
}

pub fn temp_to_rgb_components(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    if t < 0.2 {
        [0.1 + 0.3 * t, 0.1 + 0.3 * t, 0.15 + 0.4 * t]
    } else if t < 0.4 {
        [0.6 * t, 0.0, 0.0]
    } else if t < 0.7 {
        [1.2 * (t - 0.2), 0.4 * (t - 0.2), 0.0]
    } else {
        [1.0, 0.8 + 0.2 * (t - 0.7), 0.4 + 0.6 * (t - 0.7)]
    }
}

pub fn temp_to_rgb8(t: f32) -> [u8; 3] {
    temp_to_rgb_components(t).map(|component| (component * 255.0).round() as u8)
}
