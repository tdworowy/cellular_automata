# Particles

A 2D Rust particle simulation rendered in a desktop window with `flo_draw`. Four colors interact through directional attraction and repulsion rules.

## Run

Install a current stable Rust toolchain and use a desktop environment supported by `flo_draw`.

```sh
cargo run --release --locked
```

The window is titled **Particles**. Close it to stop the simulation. Release mode is recommended.

An optional Rayon implementation runs force calculations in parallel.

```sh
cargo run --release --locked --features parallel
```

The default is sequential. Parallel performance depends on particle density, CPU and thread count. Set `RAYON_NUM_THREADS` to control the pool size if needed.

## Configuration

Simulation dimensions, color count, velocity mixing and interaction distance are in `src/lib.rs`. The particle count and frame pacing are in `src/main.rs`. The palette in `src/main.rs` must match `COLOR_COUNT`.

Each ordered color pair has its own strength. Positive strengths repel and negative strengths attract. The interaction cutoff is a squared distance of 3500, corresponding to a radius of about 59.16 pixels.

## Performance changes

- **Spatial grid** — A 60-pixel cell is at least as wide as the interaction radius. Each update checks the particle's cell and adjacent cells, then applies the exact distance cutoff. A compact index stores cell contents in contiguous slices and reuses its allocations. Dense clusters can still approach all-pairs cost.
- **Rule table** — A fixed-size array replaces hash lookups in the force loop. The two color indices preserve directional rules.
- **Batched drawing** — Circles are appended to a path per color and filled together. The renderer uses cubic Bézier curves and omits the individual strokes. Overlapping colors can appear in a different order because drawing is grouped by color.
- **Reusable buffers** — Two particle arrays are swapped after each step. Every force calculation reads the previous state.
- **Fixed timestep** — Simulation advances at 60 steps per second independently of drawing. The loop sleeps when there is time left in the frame and caps elapsed time at 250 ms to limit catch-up after a pause.
- **Optional parallelism** — Rayon computes independent output particles in parallel. Grid construction remains sequential. Thread scheduling can outweigh the benefit for small workloads.

The particle array retains its array-of-structures layout. A structure-of-arrays layout may help some workloads, but it adds complexity and should be justified by profiling the remaining bottleneck.

## Tests

```sh
cargo test --locked
cargo test --locked --all-features
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo fmt --check
```

Tests cover initialization, directional forces, boundaries, and agreement between the grid and an independent all-pairs search. The parallel feature also checks agreement with the sequential implementation. Tests do not open a window.

## Benchmark

```sh
cargo run --release --locked --features parallel --example benchmark -- 4400 20
```

The arguments are particle count and measured steps. The example uses a seeded initial state and compares the original all-pairs/hash-map approach with the grid and rule table. With `parallel` enabled, it also measures the parallel grid. Timing includes simulation steps and excludes rendering.

One local release run at 4,400 particles and 20 steps measured 20.74 ms per step for all pairs, 1.41 ms for the sequential grid, and 0.91 ms for the parallel grid. Results vary with hardware, load, thread count and particle distribution. Measure on your own system before choosing a parallel configuration.
