# Sky Courier

Sky Courier is a game project using Rust 2024 and Bevy.

## Setup

Install Rust with rustup. The project selects the stable channel through `rust-toolchain.toml` and requires Rust 1.97.1 or newer. The toolchain file also declares rustfmt, Clippy, and the Rust standard library sources for IDE navigation.

Open the repository root in RustRover so it can load `Cargo.toml`. From that
directory, confirm the toolchain and run the game

```sh
rustup show active-toolchain
rustc --version
cargo run --locked
```

If the installed stable compiler is older than 1.97.1, run `rustup update stable`. If RustRover reports an invalid toolchain, check that `cargo --version` and `rustc --version` work in a terminal. For a standard rustup installation, the RustRover toolchain directory is `~/.cargo/bin`.

## Reading the code

Start with `src/main.rs`. It starts the Bevy app and registers the player,
camera, and city plugins. The plugins set up the game world in Bevy's `Startup`
schedule and run movement, camera controls, and order generation in `Update`.

## Defining a wind zone

Add an entry to the list in `spawn_wind_zones` in [src/flight/wind.rs](src/flight/wind.rs).

```rust
("North Wind Zone", Vec3::new(0.0, 4.0, -35.0), 10.0, Dir3::X, 7.0),
```

The values are the name, center `(x, y, z)`, spherical radius, wind direction, and acceleration in world units per second squared. `Dir3::X` pushes toward positive X. Use a radius comfortably larger than the center's height so the zone reaches the ground and can be marked there.

## Local checks

```sh
cargo check --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Run these checks locally before committing. There are currently zero tests, so `cargo test` verifies that the test target builds.

## Dependencies and project files

- `Cargo.toml` declares Bevy 0.20 as a dependency.
- `Cargo.lock` records the resolved dependency versions. Include it in version control so `--locked` builds use the same versions.
- `.editorconfig` defines editor defaults, and `.gitattributes` normalizes line endings. Cargo's `target/` directory and local RustRover settings in `.idea/` are ignored.
