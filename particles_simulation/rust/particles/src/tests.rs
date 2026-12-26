use super::*;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::HashSet;

fn particle(id: u16, color: u16, x: f32, y: f32) -> ParticleInfo {
    ParticleInfo {
        id,
        color,
        x,
        y,
        vx: 0.0,
        vy: 0.0,
    }
}

// Independent all-pairs neighbor search used to verify the grid.
fn reference_step(particles: &[ParticleInfo], rules: &Rules) -> Vec<ParticleInfo> {
    particles
        .iter()
        .map(|p| {
            let (mut fx, mut fy) = (0.0, 0.0);
            for other in particles {
                let dx = p.x - other.x;
                let dy = p.y - other.y;
                let d2 = dx * dx + dy * dy;
                if p.id != other.id && d2 > 0.0 && d2 < INTERACTION_DISTANCE_SQUARED {
                    let strength =
                        rules[usize::from(p.color - 1)][usize::from(other.color - 1)] / d2.sqrt();
                    fx += strength * dx;
                    fy += strength * dy;
                }
            }
            integrate(p, fx, fy)
        })
        .collect()
}

fn assert_close(actual: &[ParticleInfo], expected: &[ParticleInfo]) {
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert_eq!((a.id, a.color), (b.id, b.color));
        for (x, y) in [(a.x, b.x), (a.y, b.y), (a.vx, b.vx), (a.vy, b.vy)] {
            assert!((x - y).abs() < 0.002, "particle {}: {x} != {y}", a.id);
        }
    }
}

#[test]
fn random_rules_are_in_range() {
    for row in generate_random_rules() {
        assert!(row.iter().all(|v| (-2.0..2.0).contains(v)));
    }
}

#[test]
fn initialization_has_unique_positions_and_balanced_colors() {
    let particles = generate_init_particles(10, 3, 5, 4);
    let ids: HashSet<_> = particles.iter().map(|p| p.id).collect();
    let positions: HashSet<_> = particles.iter().map(|p| (p.x as u16, p.y as u16)).collect();
    assert_eq!(ids.len(), 10);
    assert_eq!(positions.len(), 10);
    assert!(particles
        .iter()
        .all(|p| p.x < 5.0 && p.y < 4.0 && p.vx == 0.0 && p.vy == 0.0));
    let counts: Vec<_> = (1..=3)
        .map(|color| particles.iter().filter(|p| p.color == color).count())
        .collect();
    assert_eq!(counts, vec![4, 3, 3]);
}

#[test]
fn empty_initialization_accepts_an_empty_grid() {
    assert!(generate_init_particles(0, 1, 0, 0).is_empty());
}

#[test]
#[should_panic(expected = "not enough distinct positions")]
fn initialization_rejects_an_overfull_grid() {
    generate_init_particles(5, 1, 2, 2);
}

#[test]
#[should_panic(expected = "invalid color count")]
fn initialization_requires_a_valid_color_count() {
    generate_init_particles(1, 0, 2, 2);
}

#[test]
fn directional_rules_repel_and_attract_across_cell_boundaries() {
    let mut rules = [[0.0; COLOR_COUNT]; COLOR_COUNT];
    rules[0][1] = 2.0;
    rules[1][0] = -3.0;
    let mut sim = Simulation::new(
        vec![particle(0, 1, 59.0, 10.0), particle(1, 2, 69.0, 10.0)],
        rules,
    );
    sim.step();
    assert_eq!(sim.particles()[0].vx, -2.0);
    assert_eq!(sim.particles()[1].vx, -3.0);
}

#[test]
fn overlapping_and_distant_particles_do_not_interact() {
    let particles = vec![
        particle(0, 1, 0.0, 0.0),
        particle(1, 1, 0.0, 0.0),
        particle(2, 1, 100.0, 0.0),
    ];
    let mut sim = Simulation::new(particles, [[2.0; COLOR_COUNT]; COLOR_COUNT]);
    sim.step();
    assert!(sim.particles().iter().all(|p| p.vx == 0.0 && p.vy == 0.0));
}

#[test]
fn particles_bounce_at_boundaries() {
    let mut p = particle(0, 1, 0.5, HEIGHT as f32 - 0.5);
    p.vx = -2.0;
    p.vy = 2.0;
    let mut sim = Simulation::new(vec![p], [[0.0; COLOR_COUNT]; COLOR_COUNT]);
    sim.step();
    let p = sim.particles()[0];
    assert_eq!((p.x, p.y), (0.0, HEIGHT as f32 - 1.0));
    assert!(p.vx > 0.0 && p.vy < 0.0);
}

#[test]
fn grid_matches_all_pairs_over_multiple_steps() {
    let mut rng = StdRng::seed_from_u64(42);
    let mut expected = generate_init_particles_with_rng(200, 4, 180, 180, &mut rng);
    expected.extend([
        particle(200, 1, 0.0, 0.0),
        particle(201, 2, WIDTH as f32 - 0.5, HEIGHT as f32 - 0.5),
        particle(202, 3, WIDTH as f32 - 59.0, HEIGHT as f32 - 0.5),
    ]);
    let rules = std::array::from_fn(|i| std::array::from_fn(|j| (i as f32 - j as f32) * 0.5));
    let mut sim = Simulation::new(expected.clone(), rules);
    for _ in 0..4 {
        expected = reference_step(&expected, &rules);
        sim.step();
        assert_close(sim.particles(), &expected);
    }
}

#[cfg(feature = "parallel")]
#[test]
fn parallel_matches_sequential() {
    let mut rng = StdRng::seed_from_u64(7);
    let particles = generate_init_particles_with_rng(300, 4, 300, 300, &mut rng);
    let rules = generate_random_rules();
    let mut sequential = Simulation::new(particles.clone(), rules);
    let mut parallel = Simulation::new(particles, rules);
    for _ in 0..3 {
        sequential.step();
        parallel.step_parallel();
        assert_eq!(sequential.particles(), parallel.particles());
    }
}
