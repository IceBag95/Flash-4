# Shape Flash

A terminal-based reflex game built in Rust. Shapes flash on screen one at a time,
faster and in greater numbers as you progress through the levels — react with the matching arrow key
before the shape disappears.

Built as a learning project to exercise Rust fundamentals: traits, trait objects,
smart pointers (`Box`), ownership/move semantics, and multithreading with channels.

## How it works

1. On launch, you can pick a starting difficulty (**Easy**, **Normal**, **Hard**) using the
   arrow keys. Press `Enter` to select your choice.
2. Each round flashes a sequence of shapes, one at a time. While a shape is on
   screen, press the matching key (controller-style layout):

   | Shape | Key         |
   |-------|-------------|
   | ↑     | Up Arrow    |
   | →     | Right Arrow |
   | ↓     | Down Arrow  |
   | ←     | Left Arrow  |
3. Press the wrong key (or none at all) before the shape disappears, and it's
   game over.
4. Clear a round, and the next one adds one more shape to the sequence and
   speeds up the flash rate — up to a fixed difficulty ceiling.
   Difficulty presets:

| Difficulty | Starting shapes | Starting flash rate |
|------------|------------------|----------------------|
| Easy       | 5                | 1000 ms              |
| Normal     | 8                | 700 ms               |
| Hard       | 10               | 500 ms               |

## Requirements

- **Rust** (stable toolchain) and **Cargo**, installed via `rustup`.
- A terminal that supports ANSI escape codes and raw input mode (any modern
  terminal on macOS/Linux; Windows Terminal or a recent version of `cmd`/PowerShell
  on Windows).
## Setup

### 1. Install Rust

If you don't already have Rust installed:

**macOS / Linux**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the prompts, then restart your terminal (or run `source "$HOME/.cargo/env"`)
so `cargo` is on your `PATH`.

**Windows**

Download and run [`rustup-init.exe`](https://rustup.rs) and follow the installer
prompts. Using **Windows Terminal** or **PowerShell** is recommended over the
legacy `cmd.exe` console for the best rendering of the game's terminal output.

Verify the install on any OS with:

```bash
cargo --version
```

### 2. Get the project

```bash
git clone https://github.com/IceBag95/Flash-4.git
cd shape-flash
```

(Or download/copy the project folder directly if you're not using Git.)

### 3. Build and run

```bash
cargo run
```

The first build will download and compile dependencies (`crossterm`, `dialoguer`,
`rand`), which may take a minute. Subsequent runs will be much faster.

## Platform notes

- **macOS**: Works out of the box in Terminal.app or iTerm2.
- **Linux**: Works out of the box in most terminal emulators (GNOME Terminal,
  Konsole, Alacritty, etc.).
- **Windows**: Use Windows Terminal for the most reliable rendering. Older
  consoles may not fully support the ANSI clear/scrollback sequences the game
  uses to reset the screen between shapes.
## Controls summary

- **Arrow keys** — respond to a flashed shape.
- The difficulty-selection menu uses arrow keys + `Enter` to choose an option.
## Project structure

```
src/
  main.rs           entry point
  app/               game loop / orchestration
  levels/            Difficulty and Level (round state, progression)
  rng/               random shape generator
  shapes/            Circle, Rectangle, Triangle, X
  traits/            Shape trait
```

## Gameplay Rules

- Input is only accepted while a shape is visible; presses during the gap
  between shapes are ignored.
- Difficulty scaling is currently capped by a fixed flash-rate floor rather
  than being configurable at runtime.