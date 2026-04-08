# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an ECS (Entity-Component-System) game built in Rust featuring a bird character with a directional Field of View (FOV) system. The bird can move across the screen and illuminates entities and background with either vertical or horizontal FOV beams based on movement direction.

## Core Architecture

### ECS Structure
- **Entity-Component-System**: Uses the `hecs` crate for ECS architecture
- **Components**: Position, Velocity, FOV, AnimationState, Bird (marker), StaticEntity, Collider, CollisionState, RadarPing
- **Systems**: Movement, FOV direction updates, animation updates, radar ping updates, collision detection, rendering with visibility culling

### Key Game Mechanics
- **FOV System**: Switches between horizontal (left/right movement) and vertical (up/down movement)
- **FOV Persistence**: FOV direction persists in the last triggered state when keys are released
- **Entity Visibility**: Static entities outside FOV are invisible, partially visible entities are rendered with reduced alpha based on overlap with FOV
- **Radar Pings**: Hidden entities (visibility == 0.0) show repeating dark red expanding rings, staggered 0.5s apart
- **Collision Detection**: Bird collides with static entities via AABB overlap
- **FOV Rendering**: Main beam with fade-to-dark gradients on edges, configurable via `FOV_FADE_DISTANCE` and `FOV_GRADIENT_STEPS` constants

### Game State Management
- Single `GameState` struct contains the `hecs::World`, bird entity reference, and `NoiseShader`
- Main game loop: update (movement, FOV, animations, radar pings, collisions) → render (FOV, radar pings, entities, bird, UI)
- **Window startup**: Briefly goes fullscreen to detect monitor resolution, then resizes to 80% (`WINDOW_SCALE`)
- **Data-driven spawning**: Entity positions/types defined in `ENTITY_SPAWNS` const array, iterated at init

## Development Commands

### Build and Run
```bash
cargo run          # Build and run the game
cargo build        # Compile without running
cargo check        # Fast compile check
```

### Key Dependencies
- `hecs = "0.10.5"` - ECS framework
- `macroquad = "0.4.14"` - Game engine and graphics

## Code Organization

### Component Design
All components are `Clone + Copy` for performance. The FOV component tracks both direction and range, while AnimationState handles 2-frame animations for moving/idle states. `EntityType` has helper methods: `size()` (const), `color()`, `name()`.

### Shader System
The `shader.rs` module contains a GLSL shader for FOV rendering:
- **NoiseShader**: Renders swirling green fog using domain-warped fractional Brownian motion (FBM)
- **GLSL Features**: Two-layer domain warping over 5-octave FBM, pixelated (8x8 grid snapping), `highp` precision required
- **Color palette**: Deep forest green → mossy green → emerald highlights, mixed via warp magnitudes
- **Integration**: Drawn as a rectangle covering the FOV area, uniforms set per frame (time, resolution, fov_center, fov_size)

### Rendering Pipeline
1. Clear background (black)
2. Render FOV with swirling fog shader + fade gradients
3. Render radar pings (dark red expanding rings on hidden entities)
4. Render static entities (with visibility culling)
5. Render bird (with animation)
6. Render UI

### Entity Visibility Algorithm
Visibility is calculated by determining overlap between entity bounds and FOV bounds:
- Horizontal FOV: calculates vertical overlap
- Vertical FOV: calculates horizontal overlap
- Visibility ratio = overlap_size / entity_size
- Applied as alpha transparency to entity color

## Controls
- WASD or Arrow Keys for movement
- FOV switches based on key press direction (not velocity)
- Bird movement is clamped to screen boundaries
