# Sandbox

A falling sand simulation written in Rust with [macroquad](https://github.com/not-fl3/macroquad).

Click and drag to place sand and water. Watch them fall, pile up, and interact.

## Controls

| Input | Action |
|-------|--------|
| `1` | Select Sand |
| `2` | Select Water |
| `3` | Select Wall |
| `0` | Clear everything |
| Left-click + drag | Place selected material |
| Right-click + drag | Erase cells |

## Installation

### 1. Install Rust

If you don't have Rust installed, install it via [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the on-screen instructions, then restart your terminal or run:

```bash
source "$HOME/.cargo/env"
```

Verify the installation:

```bash
rustc --version
cargo --version
```

### 2. Clone and run

```bash
git clone https://github.com/YOUR_USER/Sandbox.git
cd Sandbox
cargo run --release
```

The first build may take a few minutes to download and compile dependencies. Subsequent builds will be much faster.

## Dependencies

- [macroquad](https://github.com/not-fl3/macroquad) — cross-platform 2D game library
- Requires OpenGL 3.2+ or Vulkan 1.1+ (should work on most systems out of the box)
