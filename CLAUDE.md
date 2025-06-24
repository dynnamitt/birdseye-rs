# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an ECS (Entity-Component-System) game built in Rust featuring a bird character with a directional Field of View (FOV) system. The bird can move across the screen and illuminates entities and background with either vertical or horizontal FOV beams based on movement direction.

## Core Architecture

### ECS Structure
- **Entity-Component-System**: Uses the `hecs` crate for ECS architecture
- **Components**: Position, Velocity, FOV, AnimationState, Bird (marker), StaticEntity
- **Systems**: Movement, FOV direction updates, animation updates, rendering with visibility culling

### Key Game Mechanics
- **FOV System**: Switches between horizontal (left/right movement) and vertical (up/down movement)
- **FOV Persistence**: FOV direction persists in the last triggered state when keys are released
- **Entity Visibility**: Static entities outside FOV are invisible, partially visible entities are rendered with reduced alpha based on overlap with FOV
- **FOV Rendering**: Main beam with fade-to-dark gradients on edges (40px fade distance with 20-step gradients)

### Game State Management
- Single `GameState` struct contains the `hecs::World` and bird entity reference
- Main game loop: update (movement, FOV, animations) → render (FOV, entities, bird, UI)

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
All components are `Clone + Copy` for performance. The FOV component tracks both direction and range, while AnimationState handles 2-frame animations for moving/idle states.

### Shader System
The `shader.rs` module contains a GLSL noise shader for FOV rendering:
- **NoiseShader**: Renders gray random noise with 1% pixel flickering
- **GLSL Features**: Fractal noise, time-based animation, random pixel intensity changes
- **Integration**: Replaces solid color FOV rectangles with animated noise texture

### Rendering Pipeline
1. Clear background (black)
2. Render FOV with noise shader + fade gradients
3. Render static entities (with visibility culling)
4. Render bird (with animation)
5. Render UI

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