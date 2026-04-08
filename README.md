# Birdseye

[![Play in browser](https://img.shields.io/badge/Play_in_browser-WASM-00ffcc)](https://dynnamitt.github.io/birdseye-rs/)

A game built with [hecs](https://crates.io/crates/hecs) + [macroquad](https://crates.io/crates/macroquad) in Rust. Control a bird with a directional Field of View, navigating a dark world where your FOV beam reveals entities and hidden objects pulse with radar pings.

![Screenshot](screenshot.png)

## Mechanics

- **Directional FOV** — Movement switches between horizontal and vertical FOV beams. The beam persists in the last direction when you stop.
- **Visibility** — Entities outside the FOV are invisible. Partially overlapping entities render with reduced alpha.
- **Radar pings** — Fully hidden entities emit repeating dark red expanding rings, hinting at their location.
- **Collision detection** — AABB-based collision with visual feedback (entities turn red, UI shows collision info).
- **Swirling fog shader** — The FOV beam renders with a domain-warped FBM noise shader producing an animated green fog effect.

## Controls

- **WASD** or **Arrow Keys** to move
- FOV direction follows your input direction

## Building

```bash
cargo run
```

## Dependencies

- [hecs](https://crates.io/crates/hecs) — ECS framework
- [macroquad](https://crates.io/crates/macroquad) — Game engine and graphics
