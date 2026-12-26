# Particles

A 2D particle simulation written in Rust. Four particle colors interact through randomly generated, directional rules and are drawn in a desktop window using `flo_draw`.

## Requirements

- A current stable Rust toolchain with Cargo
- A desktop environment supported by `flo_draw` and its platform graphics dependencies

## Run

```sh
cargo run --release --locked
```

The simulation runs in a window titled **Particles**. Release mode is recommended because each update checks every particle against every other particle.

## Tests

```sh
cargo test --locked
```

The unit tests cover rule generation, particle initialization, attraction and repulsion, interaction distance, and boundary collisions. They run without opening a graphics window.

## Configuration

Edit the constants at the top of `src/main.rs` to change the simulation dimensions, particle count, color count, velocity mixing, or interaction distance. The palette in `get_colors` must contain an entry for each color ID from 1 through `COLOR_COUNT`.

Each ordered pair of colors receives its own random interaction strength. Positive values repel and negative values attract. Particles outside the squared interaction distance do not affect each other. Particles bounce off the window boundaries.

## Formatting

```sh
cargo fmt --check
```
