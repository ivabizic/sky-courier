# sky-courier 🦫🔮 🐈‍⬛ 🌙
Ein 3D-Liefer- und Flugspiel mit Hexe/ Zauberer als main character in Rust mit Bevy. Aufträge in Form von Paketen werden von zufällig generierten Villagern aufgegeben und die über die Stadt hinweg, auf dem Besen, gebracht. 

## Folien
<img width="656" height="370" alt="Screenshot 2026-11-26 at 12 57 41" src="https://github.com/user-attachments/assets/461864aa-de96-4e2c-a9fc-ba6885780f2d" />
<img width="660" height="372" alt="Screenshot 2026-11-26 at 12 57 47" src="https://github.com/user-attachments/assets/3fbe0556-69c2-4229-b071-acdb58f3209b" />
<img width="655" height="365" alt="Screenshot 2026-11-26 at 12 57 58" src="https://github.com/user-attachments/assets/d0b7eaa3-d47e-442f-9c42-45cbbafd6842" />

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

Press **Esc** during a flight to pause. Press **Esc** again or select **Continue** to resume. **Main Menu** ends the run and resets your orders and balance.

## Reading the code

Start with `src/main.rs` and [the menu](src/ui/menu.rs). The game opens on the main menu. Selecting Start enters `Screen::Playing` and sets up the city, player, camera, and HUD. The `Gameplay` system set runs only while playing.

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

Run these checks locally before committing.

## Dependencies and project files

- `Cargo.toml` declares Bevy 0.20 as a dependency.
- `Cargo.lock` records the resolved dependency versions. Include it in version control so `--locked` builds use the same versions.
- `.editorconfig` defines editor defaults, and `.gitattributes` normalizes line endings. Cargo's `target/` directory and local RustRover settings in `.idea/` are ignored.