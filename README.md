# 🕹️ EmojiHouse - Cyberpunk Raycaster (Rust + WASM)

EmojiHouse is a high-performance, retro-arcade style first-person shooter built entirely in **Rust** and compiled to **WebAssembly (WASM)**. It utilizes a custom raycasting engine to render a 3D world from 2D map data, featuring a "Radius Raid" inspired neon aesthetic.

![Game Intro Screen](assets/intro_preview.png)

## 🚀 Features

- **Custom Raycasting Engine**: A pure Rust implementation of the classic raycasting algorithm (similar to Wolfenstein 3D).
- **Procedural Simulation**: 
  - **Dynamic Map Generation**: Every level generates a new, randomized layout.
  - **Timed Levels**: The simulation reboots every 60 seconds, increasing difficulty and shifting the environment.
  - **Scaling Difficulty**: Enemy counts increase by `n * 5` each level.
- **Radius Raid Aesthetic**:
  - Neon-pink (`#ff2d55`) and cyber-cyan (`#00ffff`) color palette.
  - **CRT Post-Processing**: Scanlines, vignette, and radial glow effects rendered natively on the canvas.
  - **Animated Glitch Effects**: Title and UI elements feature frame-based glitch animations.
- **Advanced HUD & Radar**:
  - **Minimap Radar**: A real-time scanning radar with rotating sweep and enemy blips.
  - **Segmented Health Bars**: High-contrast, blocky health indicators for both player and enemies.
  - **Tracer Fire**: Glowing bullet rays and impact sparks.
- **Weapon System**: Animated sprite-based weapon with recoil, muzzle flash, and procedural bobbing.

## 🛠️ Tech Stack

- **Language**: Rust
- **Web Interface**: WebAssembly (WASM) via `wasm-pack`
- **Rendering**: HTML5 Canvas (`web-sys`)
- **Audio**: Web Audio API (Procedural oscillators for retro sound effects)

## 📦 Building and Running

### Prerequisites

1. Install [Rust](https://www.rust-lang.org/tools/install).
2. Install [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/).
3. A local web server (e.g., `python3 -m http.server` or VS Code Live Server).

### Build Instructions

```bash
# 1. Build the WASM package
wasm-pack build --target web

# 2. Run a local server
python3 -m http.server 8000
```

Open your browser to `http://localhost:8000` to start the simulation.

## 🎮 Controls

- **WASD / Arrows**: Move and Rotate
- **Mouse**: Aim (Rotation)
- **Click / Space / F**: Shoot
- **P**: Pause / Resume
- **Enter**: Start Game / Restart
- **C**: Credits

## 📂 Project Structure

- `src/game.rs`: Core game engine, state machine, and main loop.
- `src/display.rs`: Canvas management and post-processing filters.
- `src/player.rs`: Player movement and collision logic.
- `src/enemy.rs`: Enemy AI and 3D billboard rendering.
- `src/minimap.rs`: Radar and scanning logic.
- `src/weapon.rs`: Weapon animation and muzzle effects.
- `src/tracer.rs`: Bullet ray rendering.
- `src/util.rs`: Audio synthesis and helper functions.

---
*Developed by Frost Edson*
