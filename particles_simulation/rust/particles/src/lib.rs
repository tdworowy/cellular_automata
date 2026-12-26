//! Particle simulation and spatial indexing.

use rand::{seq::index, Rng, RngExt};

pub const WIDTH: u16 = 2560;
pub const HEIGHT: u16 = 1440;
pub const COLOR_COUNT: usize = 4;
pub const INTERACTION_DISTANCE_SQUARED: f32 = 3500.0;
pub const TIME_SCALE: f32 = 1.0;
pub const VELOCITY: f32 = 0.7;

// A cell is at least as wide as the interaction radius.
const CELL_SIZE: usize = 60;
const COLUMNS: usize = (WIDTH as usize).div_ceil(CELL_SIZE);
const ROWS: usize = (HEIGHT as usize).div_ceil(CELL_SIZE);
const CELL_COUNT: usize = COLUMNS * ROWS;
const _: () = assert!((CELL_SIZE * CELL_SIZE) as f32 >= INTERACTION_DISTANCE_SQUARED);

/// Directional strengths indexed by [affected color][other color], using zero-based indices.
pub type Rules = [[f32; COLOR_COUNT]; COLOR_COUNT];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleInfo {
    pub id: u16,
    /// Color IDs range from 1 through COLOR_COUNT.
    pub color: u16,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

pub fn generate_random_rules() -> Rules {
    let mut rng = rand::rng();
    std::array::from_fn(|_| std::array::from_fn(|_| rng.random_range(-2.0..2.0)))
}

pub fn generate_init_particles(
    count: u16,
    color_count: u16,
    width: u16,
    height: u16,
) -> Vec<ParticleInfo> {
    generate_init_particles_with_rng(count, color_count, width, height, &mut rand::rng())
}

pub fn generate_init_particles_with_rng<R: Rng + ?Sized>(
    count: u16,
    color_count: u16,
    width: u16,
    height: u16,
    rng: &mut R,
) -> Vec<ParticleInfo> {
    assert!(
        (1..=COLOR_COUNT as u16).contains(&color_count),
        "invalid color count"
    );
    let area = usize::from(width) * usize::from(height);
    assert!(usize::from(count) <= area, "not enough distinct positions");
    if count == 0 {
        return Vec::new();
    }

    index::sample(rng, area, usize::from(count))
        .into_iter()
        .enumerate()
        .map(|(id, position)| ParticleInfo {
            id: id as u16,
            color: (id % usize::from(color_count)) as u16 + 1,
            x: (position % usize::from(width)) as f32,
            y: (position / usize::from(width)) as f32,
            vx: 0.0,
            vy: 0.0,
        })
        .collect()
}

/// Compact cell lists. The offsets delimit each cell's slice of particle indices.
struct SpatialGrid {
    counts: Vec<usize>,
    offsets: Vec<usize>,
    cursors: Vec<usize>,
    indices: Vec<usize>,
}

impl SpatialGrid {
    fn new() -> Self {
        Self {
            counts: vec![0; CELL_COUNT],
            offsets: vec![0; CELL_COUNT + 1],
            cursors: vec![0; CELL_COUNT],
            indices: Vec::new(),
        }
    }

    fn cell(x: f32, y: f32) -> (usize, usize) {
        (
            ((x / CELL_SIZE as f32) as usize).min(COLUMNS - 1),
            ((y / CELL_SIZE as f32) as usize).min(ROWS - 1),
        )
    }

    fn cell_index(p: &ParticleInfo) -> usize {
        let (x, y) = Self::cell(p.x, p.y);
        y * COLUMNS + x
    }

    fn rebuild(&mut self, particles: &[ParticleInfo]) {
        self.counts.fill(0);
        for p in particles {
            self.counts[Self::cell_index(p)] += 1;
        }
        self.offsets[0] = 0;
        for cell in 0..CELL_COUNT {
            self.offsets[cell + 1] = self.offsets[cell] + self.counts[cell];
            self.cursors[cell] = self.offsets[cell];
        }
        self.indices.resize(particles.len(), 0);
        for (index, p) in particles.iter().enumerate() {
            let cell = Self::cell_index(p);
            self.indices[self.cursors[cell]] = index;
            self.cursors[cell] += 1;
        }
    }

    fn update(&self, p: &ParticleInfo, particles: &[ParticleInfo], rules: &Rules) -> ParticleInfo {
        let (cell_x, cell_y) = Self::cell(p.x, p.y);
        let mut fx = 0.0;
        let mut fy = 0.0;
        let rule_row = &rules[usize::from(p.color - 1)];

        for y in cell_y.saturating_sub(1)..=(cell_y + 1).min(ROWS - 1) {
            for x in cell_x.saturating_sub(1)..=(cell_x + 1).min(COLUMNS - 1) {
                let cell = y * COLUMNS + x;
                for &index in &self.indices[self.offsets[cell]..self.offsets[cell + 1]] {
                    let other = &particles[index];
                    if p.id == other.id {
                        continue;
                    }
                    let dx = p.x - other.x;
                    let dy = p.y - other.y;
                    let distance_squared = dx * dx + dy * dy;
                    if distance_squared > 0.0 && distance_squared < INTERACTION_DISTANCE_SQUARED {
                        let strength =
                            rule_row[usize::from(other.color - 1)] / distance_squared.sqrt();
                        fx += strength * dx;
                        fy += strength * dy;
                    }
                }
            }
        }
        integrate(p, fx, fy)
    }
}

fn integrate(p: &ParticleInfo, fx: f32, fy: f32) -> ParticleInfo {
    let mut vx = p.vx * (1.0 - VELOCITY) + fx * TIME_SCALE;
    let mut vy = p.vy * (1.0 - VELOCITY) + fy * TIME_SCALE;
    let mut x = p.x + p.vx;
    let mut y = p.y + p.vy;
    if x < 0.0 || x >= WIDTH as f32 {
        vx = -vx;
        x = x.clamp(0.0, WIDTH as f32 - 1.0);
    }
    if y < 0.0 || y >= HEIGHT as f32 {
        vy = -vy;
        y = y.clamp(0.0, HEIGHT as f32 - 1.0);
    }
    ParticleInfo { x, y, vx, vy, ..*p }
}

/// Keeps two particle buffers and a reusable spatial index.
pub struct Simulation {
    particles: Vec<ParticleInfo>,
    next: Vec<ParticleInfo>,
    rules: Rules,
    grid: SpatialGrid,
}

impl Simulation {
    /// Particle IDs must be unique, colors valid, and positions inside the world.
    pub fn new(particles: Vec<ParticleInfo>, rules: Rules) -> Self {
        assert!(
            particles.iter().all(|p| {
                (1..=COLOR_COUNT as u16).contains(&p.color)
                    && (0.0..WIDTH as f32).contains(&p.x)
                    && (0.0..HEIGHT as f32).contains(&p.y)
            }),
            "invalid particle color or position"
        );
        let next = particles.clone();
        Self {
            particles,
            next,
            rules,
            grid: SpatialGrid::new(),
        }
    }

    pub fn particles(&self) -> &[ParticleInfo] {
        &self.particles
    }

    pub fn step(&mut self) {
        self.grid.rebuild(&self.particles);
        for (out, particle) in self.next.iter_mut().zip(&self.particles) {
            *out = self.grid.update(particle, &self.particles, &self.rules);
        }
        std::mem::swap(&mut self.particles, &mut self.next);
    }

    /// Uses the Rayon thread pool to compute independent output particles.
    #[cfg(feature = "parallel")]
    pub fn step_parallel(&mut self) {
        use rayon::prelude::*;
        self.grid.rebuild(&self.particles);
        let grid = &self.grid;
        let particles = &self.particles;
        let rules = &self.rules;
        self.next
            .par_iter_mut()
            .zip(particles.par_iter())
            .for_each(|(out, p)| {
                *out = grid.update(p, particles, rules);
            });
        std::mem::swap(&mut self.particles, &mut self.next);
    }
}

#[cfg(test)]
mod tests;
