use flo_canvas::{Color, GraphicsContext};
use flo_draw::{create_drawing_window_with_events, with_2d_graphics, DrawEvent};
use futures::{executor::block_on, StreamExt};
use particles::{
    generate_init_particles, generate_random_rules, Simulation, COLOR_COUNT, HEIGHT, WIDTH,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

const PARTICLE_COUNT: u16 = 4400;
const FRAME_TIME: Duration = Duration::from_nanos(16_666_667);
const MAX_FRAME_TIME: Duration = Duration::from_millis(250);
const PALETTE: [(f32, f32, f32); COLOR_COUNT] = [
    (0.0, 0.0, 1.0),
    (1.0, 0.0, 0.0),
    (0.0, 1.0, 0.0),
    (1.0, 0.7, 0.0),
];

// Append a closed circle to the current path using four cubic Bézier curves.
fn append_circle(gc: &mut impl GraphicsContext, x: f32, y: f32, r: f32) {
    let k = r * 0.552_284_8;
    gc.move_to(x + r, y);
    gc.bezier_curve_to(x, y + r, x + r, y + k, x + k, y + r);
    gc.bezier_curve_to(x - r, y, x - k, y + r, x - r, y + k);
    gc.bezier_curve_to(x, y - r, x - r, y - k, x - k, y - r);
    gc.bezier_curve_to(x + r, y, x + k, y - r, x + r, y - k);
    gc.close_path();
}

fn main() {
    with_2d_graphics(|| {
        let (canvas, mut events) = create_drawing_window_with_events("Particles");
        let running = Arc::new(AtomicBool::new(true));
        let event_running = Arc::clone(&running);
        std::thread::spawn(move || {
            block_on(async move {
                while let Some(event) = events.next().await {
                    if matches!(event, DrawEvent::Closed) {
                        break;
                    }
                }
                event_running.store(false, Ordering::Relaxed);
            });
        });

        let particles = generate_init_particles(PARTICLE_COUNT, COLOR_COUNT as u16, WIDTH, HEIGHT);
        let mut simulation = Simulation::new(particles, generate_random_rules());
        let mut previous = Instant::now();
        let mut accumulator = Duration::ZERO;

        while running.load(Ordering::Relaxed) {
            let frame_start = Instant::now();
            accumulator += (frame_start - previous).min(MAX_FRAME_TIME);
            previous = frame_start;
            while accumulator >= FRAME_TIME {
                #[cfg(feature = "parallel")]
                simulation.step_parallel();
                #[cfg(not(feature = "parallel"))]
                simulation.step();
                accumulator -= FRAME_TIME;
            }

            canvas.draw(|gc| {
                gc.clear_canvas(Color::Rgba(0.0, 0.0, 0.0, 1.0));
                gc.canvas_height(HEIGHT as f32);
                gc.center_region(0.0, 0.0, WIDTH as f32, HEIGHT as f32);

                for (color_index, &(r, g, b)) in PALETTE.iter().enumerate() {
                    gc.new_path();
                    for p in simulation
                        .particles()
                        .iter()
                        .filter(|p| usize::from(p.color - 1) == color_index)
                    {
                        append_circle(gc, p.x, p.y, 1.5);
                    }
                    gc.fill_color(Color::Rgba(r, g, b, 1.0));
                    gc.fill();
                }
            });

            if let Some(remaining) = FRAME_TIME.checked_sub(frame_start.elapsed()) {
                std::thread::sleep(remaining);
            }
        }
    });
}
