use flo_canvas::{Color, GraphicsContext, GraphicsPrimitives};
use flo_draw::{create_drawing_window, with_2d_graphics};
use itertools::iproduct;
use rand::{seq::index, RngExt};
use std::collections::HashMap;

const WIDTH: u16 = 2560;
const HEIGHT: u16 = 1440;
const TIME_SCALE: f32 = 1.0;
const VELOCITY: f32 = 0.7;
// Interactions are compared using squared distances.
const INTERACTION_DISTANCE_SQUARED: f32 = 3500.0;
const PARTICLE_COUNT: u16 = 4400;
const COLOR_COUNT: u16 = 4;

#[derive(Debug, Clone, PartialEq)]
struct ParticleInfo {
    id: u16,
    color: u16,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

fn get_colors() -> HashMap<u16, (f32, f32, f32)> {
    HashMap::from([
        (1, (0.0, 0.0, 1.0)),
        (2, (1.0, 0.0, 0.0)),
        (3, (0.0, 1.0, 0.0)),
        (4, (1.0, 0.7, 0.0)),
    ])
}

fn generate_random_rule(color_count: u16, rule_range: (f32, f32)) -> HashMap<(u16, u16), f32> {
    assert!(rule_range.0 < rule_range.1, "rule range must be increasing");
    let mut rng = rand::rng();
    iproduct!(1..=color_count, 1..=color_count)
        .map(|pair| (pair, rng.random_range(rule_range.0..rule_range.1)))
        .collect()
}

fn apply_rules(rules: &HashMap<(u16, u16), f32>, particles: &[ParticleInfo]) -> Vec<ParticleInfo> {
    particles
        .iter()
        .map(|particle| {
            let mut fx = 0.0;
            let mut fy = 0.0;

            for other in particles {
                if particle.id == other.id {
                    continue;
                }
                let dx = particle.x - other.x;
                let dy = particle.y - other.y;
                let distance_squared = dx * dx + dy * dy;
                if distance_squared > 0.0 && distance_squared < INTERACTION_DISTANCE_SQUARED {
                    let strength = rules[&(particle.color, other.color)] / distance_squared.sqrt();
                    fx += strength * dx;
                    fy += strength * dy;
                }
            }

            let velocity_mix = 1.0 - VELOCITY;
            let mut vx = particle.vx * velocity_mix + fx * TIME_SCALE;
            let mut vy = particle.vy * velocity_mix + fy * TIME_SCALE;
            let mut x = particle.x + particle.vx;
            let mut y = particle.y + particle.vy;

            if x < 0.0 || x >= WIDTH as f32 {
                vx = -vx;
                x = x.clamp(0.0, WIDTH as f32 - 1.0);
            }
            if y < 0.0 || y >= HEIGHT as f32 {
                vy = -vy;
                y = y.clamp(0.0, HEIGHT as f32 - 1.0);
            }

            ParticleInfo {
                id: particle.id,
                color: particle.color,
                x,
                y,
                vx,
                vy,
            }
        })
        .collect()
}

fn generate_init_particles(
    count: u16,
    color_count: u16,
    width: u16,
    height: u16,
) -> Vec<ParticleInfo> {
    assert!(color_count > 0, "at least one color is required");
    let area = usize::from(width) * usize::from(height);
    assert!(usize::from(count) <= area, "not enough distinct positions");

    // Sample grid indices without allocating the entire grid.
    let positions = index::sample(&mut rand::rng(), area, usize::from(count));
    positions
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

fn main() {
    with_2d_graphics(|| {
        let background_color = Color::Rgba(0.0, 0.0, 0.0, 1.0);
        let canvas = create_drawing_window("Particles");
        let colors = get_colors();
        let mut particles = generate_init_particles(PARTICLE_COUNT, COLOR_COUNT, WIDTH, HEIGHT);
        let rules = generate_random_rule(COLOR_COUNT, (-2.0, 2.0));

        loop {
            canvas.draw(|gc| {
                gc.clear_canvas(background_color);
                gc.canvas_height(HEIGHT as f32);
                gc.center_region(0.0, 0.0, WIDTH as f32, HEIGHT as f32);

                particles = apply_rules(&rules, &particles);
                for particle in &particles {
                    gc.new_path();
                    gc.circle(particle.x, particle.y, 1.5);
                    let color = colors[&particle.color];
                    gc.fill_color(Color::Rgba(color.0, color.1, color.2, 1.0));
                    gc.fill();
                    gc.stroke();
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn random_rules_cover_every_ordered_color_pair_within_range() {
        let rules = generate_random_rule(3, (-2.0, 2.0));
        assert_eq!(rules.len(), 9);
        for pair in iproduct!(1..=3, 1..=3) {
            assert!((-2.0..2.0).contains(&rules[&pair]));
        }
    }

    #[test]
    fn initialization_uses_unique_positions_and_balanced_colors() {
        let particles = generate_init_particles(10, 3, 5, 4);
        let ids: HashSet<_> = particles.iter().map(|p| p.id).collect();
        let positions: HashSet<_> = particles.iter().map(|p| (p.x as u16, p.y as u16)).collect();
        assert_eq!(ids.len(), 10);
        assert_eq!(positions.len(), 10);
        assert!(particles
            .iter()
            .all(|p| p.x >= 0.0 && p.x < 5.0 && p.y >= 0.0 && p.y < 4.0));
        assert!(particles.iter().all(|p| p.vx == 0.0 && p.vy == 0.0));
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
    #[should_panic(expected = "at least one color")]
    fn initialization_requires_a_color() {
        generate_init_particles(1, 0, 2, 2);
    }

    #[test]
    fn positive_and_negative_rules_repel_and_attract() {
        let particles = vec![particle(0, 1, 10.0, 10.0), particle(1, 2, 20.0, 10.0)];
        let rules = HashMap::from([((1, 2), 2.0), ((2, 1), -3.0)]);
        let next = apply_rules(&rules, &particles);
        assert_eq!(next[0].vx, -2.0);
        assert_eq!(next[1].vx, -3.0);
        assert_eq!(next[0].vy, 0.0);
        assert_eq!(next[1].vy, 0.0);
    }

    #[test]
    fn overlapping_and_distant_particles_do_not_interact() {
        let particles = vec![
            particle(0, 1, 0.0, 0.0),
            particle(1, 1, 0.0, 0.0),
            particle(2, 1, 100.0, 0.0),
        ];
        let rules = HashMap::from([((1, 1), 2.0)]);
        let next = apply_rules(&rules, &particles);
        assert!(next.iter().all(|p| p.vx == 0.0 && p.vy == 0.0));
    }

    #[test]
    fn particles_bounce_at_both_boundaries() {
        let mut p = particle(0, 1, 0.5, HEIGHT as f32 - 0.5);
        p.vx = -2.0;
        p.vy = 2.0;
        let next = apply_rules(&HashMap::new(), &[p]);
        assert_eq!(next[0].x, 0.0);
        assert_eq!(next[0].y, HEIGHT as f32 - 1.0);
        assert!(next[0].vx > 0.0 && next[0].vy < 0.0);
    }
}
