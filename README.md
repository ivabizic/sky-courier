# Sky Courier

Sky Courier is a game project using Rust 2024. The executable demonstrates a
fixed-step simulation using the Rust standard library.

## Setup

Install Rust with rustup. The project selects the stable channel through `rust-toolchain.toml` and requires Rust 1.97.1 or newer. The toolchain file also declares rustfmt, Clippy, and the Rust standard library sources for IDE navigation.

Open the repository root in RustRover so it can load `Cargo.toml`. From that
directory, confirm the toolchain and run the demo.

```sh
rustup show active-toolchain
rustc --version
cargo run --locked
```

If the installed stable compiler is older than 1.97.1, run `rustup update stable`. If RustRover reports an invalid toolchain, check that `cargo --version` and `rustc --version` work in a terminal. For a standard rustup installation, the RustRover toolchain directory is `~/.cargo/bin`.

## Reading the code

Start with `src/main.rs`. It creates the engine and registers the two
example modules. `Box::new` lets the engine store different module types in
the same list as long as they implement the same trait.

A tick updates the simulation. For example, the game logic module takes
`&mut GameState` so it can increase the counter.

The engine initializes tick modules in registration order.
It shuts them down in reverse order. A tick module
registered with interval `n` runs on ticks `n`, `2n`, and so on.

In `timing.rs`, the simulation adds elapsed
time to an accumulator and subtracts one fixed step for each tick. By default
it does this up to five times per pass through the main loop. After a stall,
it drops any extra whole steps and keeps the remaining fraction of a step.

The main loop sleeps until the next tick is due, accounting for the time
spent running the tick modules.

## Local checks

```sh
cargo check --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Run these checks locally before committing. There are currently zero tests, so `cargo test` verifies that the test target builds.

## Dependencies and project files

- `Cargo.toml` declares Bevy 0.20 as an optional dependency. Use `--features bevy` on Cargo commands when working on code that uses it. The default checks skip compiling the engine.
- `Cargo.lock` records the resolved dependency versions. Include it in version control so `--locked` builds use the same versions.
- `.editorconfig` defines editor defaults, and `.gitattributes` normalizes line endings. Cargo's `target/` directory and local RustRover settings in `.idea/` are ignored.
