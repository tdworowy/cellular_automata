//! Compare the original all-pairs search with the indexed simulation.
use particles::{
    generate_init_particles_with_rng, ParticleInfo, Rules, Simulation, COLOR_COUNT, HEIGHT,
    INTERACTION_DISTANCE_SQUARED, TIME_SCALE, VELOCITY, WIDTH,
};
use rand::{rngs::StdRng, SeedableRng};
use std::{collections::HashMap, hint::black_box, time::Instant};

fn original_step(
    particles: &[ParticleInfo],
    rules: &HashMap<(u16, u16), f32>,
) -> Vec<ParticleInfo> {
    particles
        .iter()
        .map(|p| {
            let (mut fx, mut fy) = (0.0, 0.0);
            for other in particles {
                if p.id == other.id {
                    continue;
                }
                let dx = p.x - other.x;
                let dy = p.y - other.y;
                let d2 = dx * dx + dy * dy;
                if d2 > 0.0 && d2 < INTERACTION_DISTANCE_SQUARED {
                    let strength = rules[&(p.color, other.color)] / d2.sqrt();
                    fx += strength * dx;
                    fy += strength * dy;
                }
            }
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
        })
        .collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let count: u16 = args
        .next()
        .map(|v| v.parse().expect("count must be a u16"))
        .unwrap_or(4400);
    let steps: usize = args
        .next()
        .map(|v| v.parse().expect("steps must be an integer"))
        .unwrap_or(5);
    assert!(steps > 0, "steps must be positive");
    let mut rng = StdRng::seed_from_u64(42);
    let initial =
        generate_init_particles_with_rng(count, COLOR_COUNT as u16, WIDTH, HEIGHT, &mut rng);
    let rules: Rules =
        std::array::from_fn(|i| std::array::from_fn(|j| (i as f32 - j as f32) * 0.5));
    let mut hash_rules = HashMap::new();
    for (i, row) in rules.iter().enumerate() {
        for (j, &strength) in row.iter().enumerate() {
            hash_rules.insert((i as u16 + 1, j as u16 + 1), strength);
        }
    }

    // Warm up both implementations before measuring.
    let mut original = original_step(&initial, &hash_rules);
    #[cfg(feature = "parallel")]
    let mut parallel = Simulation::new(initial.clone(), rules);
    let mut grid = Simulation::new(initial, rules);
    grid.step();
    #[cfg(feature = "parallel")]
    parallel.step_parallel();
    let start = Instant::now();
    for _ in 0..steps {
        original = original_step(black_box(&original), black_box(&hash_rules));
    }
    black_box(&original);
    let original_ms = start.elapsed().as_secs_f64() * 1000.0 / steps as f64;

    let start = Instant::now();
    for _ in 0..steps {
        grid.step();
    }
    black_box(grid.particles());
    let grid_ms = start.elapsed().as_secs_f64() * 1000.0 / steps as f64;
    println!("{count} particles, {steps} measured steps");
    println!("All pairs + HashMap: {original_ms:.3} ms/step");
    println!("Grid + rule table:   {grid_ms:.3} ms/step");
    println!("Speedup:            {:.2}x", original_ms / grid_ms);

    #[cfg(feature = "parallel")]
    {
        // The parallel simulation starts from the same warmed-up state.
        let start = Instant::now();
        for _ in 0..steps {
            parallel.step_parallel();
        }
        black_box(parallel.particles());
        let parallel_ms = start.elapsed().as_secs_f64() * 1000.0 / steps as f64;
        println!("Parallel grid:      {parallel_ms:.3} ms/step");
        println!("Parallel vs serial:  {:.2}x", grid_ms / parallel_ms);
    }
}
