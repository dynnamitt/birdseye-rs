use hecs::World;
use macroquad::prelude::*;

mod shader;
use shader::NoiseShader;

#[derive(Clone, Copy)]
struct Position {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
struct Velocity {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum FOVDirection {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy)]
struct FOV {
    direction: FOVDirection,
    range: f32,
}

#[derive(Clone, Copy)]
struct AnimationState {
    frame: u32,
    timer: f32,
    frame_duration: f32,
    is_moving: bool,
}

#[derive(Clone, Copy)]
struct Bird;

#[derive(Clone, Copy)]
enum EntityType {
    Rock,
    Tree,
}

#[derive(Clone, Copy)]
struct StaticEntity {
    entity_type: EntityType,
}

#[derive(Clone, Copy)]
struct Collider {
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, Default)]
struct CollisionState {
    colliding_entities: [Option<hecs::Entity>; 4], // Store up to 4 colliding entities
    collision_count: usize,
}

struct GameState {
    world: World,
    bird_entity: hecs::Entity,
    noise_shader: NoiseShader,
}

impl GameState {
    async fn new() -> Self {
        let mut world = World::new();
        
        // Create bird entity
        let bird_entity = world.spawn((
            Position { x: 400.0, y: 300.0 },
            Velocity { x: 0.0, y: 0.0 },
            FOV { direction: FOVDirection::Vertical, range: 150.0 },
            AnimationState { 
                frame: 0, 
                timer: 0.0, 
                frame_duration: 0.3,
                is_moving: false,
            },
            Collider { width: 30.0, height: 30.0 },
            CollisionState::default(),
            Bird,
        ));

        // Create some static entities (rocks and trees)
        world.spawn((
            Position { x: 200.0, y: 200.0 },
            StaticEntity { entity_type: EntityType::Rock },
            Collider { width: 30.0, height: 30.0 },
        ));
        
        world.spawn((
            Position { x: 600.0, y: 400.0 },
            StaticEntity { entity_type: EntityType::Tree },
            Collider { width: 40.0, height: 40.0 },
        ));
        
        world.spawn((
            Position { x: 300.0, y: 500.0 },
            StaticEntity { entity_type: EntityType::Rock },
            Collider { width: 30.0, height: 30.0 },
        ));
        
        world.spawn((
            Position { x: 700.0, y: 150.0 },
            StaticEntity { entity_type: EntityType::Tree },
            Collider { width: 40.0, height: 40.0 },
        ));

        // Initialize noise shader
        let noise_shader = NoiseShader::new().expect("Failed to create noise shader");

        Self { world, bird_entity, noise_shader }
    }

    fn update(&mut self, dt: f32) {
        self.update_bird_movement();
        self.update_fov_direction();
        self.update_animations(dt);
        self.update_collisions();
    }

    fn update_bird_movement(&mut self) {
        if let Ok(mut velocity) = self.world.query_one_mut::<&mut Velocity>(self.bird_entity) {
            let speed = 200.0;
            let mut new_vel = Velocity { x: 0.0, y: 0.0 };
            
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                new_vel.x = -speed;
            }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                new_vel.x = speed;
            }
            if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
                new_vel.y = -speed;
            }
            if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
                new_vel.y = speed;
            }
            
            *velocity = new_vel;
        }

        // Update position based on velocity
        if let Ok((mut pos, vel)) = self.world.query_one_mut::<(&mut Position, &Velocity)>(self.bird_entity) {
            pos.x += vel.x * get_frame_time();
            pos.y += vel.y * get_frame_time();
            
            // Keep bird on screen
            pos.x = pos.x.clamp(20.0, screen_width() - 20.0);
            pos.y = pos.y.clamp(20.0, screen_height() - 20.0);
        }
    }

    fn update_fov_direction(&mut self) {
        if let Ok(mut fov) = self.world.query_one_mut::<&mut FOV>(self.bird_entity) {
            // Only change FOV direction when keys are actively pressed
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Right) || 
               is_key_down(KeyCode::A) || is_key_down(KeyCode::D) {
                fov.direction = FOVDirection::Horizontal;
            } else if is_key_down(KeyCode::Up) || is_key_down(KeyCode::Down) || 
                      is_key_down(KeyCode::W) || is_key_down(KeyCode::S) {
                fov.direction = FOVDirection::Vertical;
            }
            // If no keys are pressed, maintain the current direction
        }
    }

    fn update_animations(&mut self, dt: f32) {
        if let Ok((vel, mut anim)) = self.world.query_one_mut::<(&Velocity, &mut AnimationState)>(self.bird_entity) {
            let is_moving = vel.x.abs() > 0.1 || vel.y.abs() > 0.1;
            anim.is_moving = is_moving;
            
            anim.timer += dt;
            if anim.timer >= anim.frame_duration {
                anim.timer = 0.0;
                anim.frame = (anim.frame + 1) % 2; // 2 frames for both idle and moving
            }
        }
    }

    fn update_collisions(&mut self) {
        // Get bird position and collider
        if let Ok(mut bird_query) = self.world.query_one::<(&Position, &Collider, &mut CollisionState)>(self.bird_entity) {
            let (bird_pos, bird_collider, mut collision_state) = bird_query.get().unwrap();
            
            // Reset collision state
            collision_state.colliding_entities = [None; 4];
            collision_state.collision_count = 0;
            
            // Check collisions with all other entities
            for (entity_id, (pos, collider)) in self.world.query::<(&Position, &Collider)>().iter() {
                // Skip checking collision with itself
                if entity_id == self.bird_entity {
                    continue;
                }
                
                // Check AABB collision
                if self.check_collision(bird_pos, bird_collider, pos, collider) {
                    if collision_state.collision_count < 4 {
                        collision_state.colliding_entities[collision_state.collision_count] = Some(entity_id);
                        collision_state.collision_count += 1;
                    }
                }
            }
        }
    }

    fn check_collision(&self, pos1: &Position, col1: &Collider, pos2: &Position, col2: &Collider) -> bool {
        let left1 = pos1.x - col1.width / 2.0;
        let right1 = pos1.x + col1.width / 2.0;
        let top1 = pos1.y - col1.height / 2.0;
        let bottom1 = pos1.y + col1.height / 2.0;
        
        let left2 = pos2.x - col2.width / 2.0;
        let right2 = pos2.x + col2.width / 2.0;
        let top2 = pos2.y - col2.height / 2.0;
        let bottom2 = pos2.y + col2.height / 2.0;
        
        !(left1 >= right2 || right1 <= left2 || top1 >= bottom2 || bottom1 <= top2)
    }

    fn render(&self) {
        clear_background(BLACK);
        
        // Render FOV lighting first
        self.render_fov();
        
        // Render static entities
        self.render_static_entities();
        
        // Render bird
        self.render_bird();
        
        // Render UI
        self.render_ui();
    }

    fn render_fov(&self) {
        if let Ok(mut query) = self.world.query_one::<(&Position, &FOV)>(self.bird_entity) {
            let (pos, fov) = query.get().unwrap();
            
            match fov.direction {
                FOVDirection::Horizontal => {
                    self.render_horizontal_fov_with_fade(pos, fov);
                }
                FOVDirection::Vertical => {
                    self.render_vertical_fov_with_fade(pos, fov);
                }
            }
        }
    }
    
    fn render_horizontal_fov_with_fade(&self, pos: &Position, fov: &FOV) {
        let fade_distance = 80.0; // Distance over which to fade
        let fov_center = pos.y;
        let fov_half_range = fov.range / 2.0;
        
        // Draw the main FOV beam with noise shader
        self.noise_shader.render_fov_noise(
            screen_width() / 2.0,
            fov_center,
            screen_width(),
            fov.range,
        );
        
        // Draw fade gradients on top and bottom edges
        let gradient_steps = 8;
        for i in 0..gradient_steps {
            let progress = i as f32 / gradient_steps as f32;
            let fade_alpha = 0.3 * (1.0 - progress); // Fade from FOV alpha to 0
            
            let fade_color = Color::new(0.1, 0.1, 0.2, fade_alpha);
            let step_height = fade_distance / gradient_steps as f32;
            
            // Top gradient (fade upward from FOV edge)
            draw_rectangle(
                0.0,
                fov_center - fov_half_range - (i + 1) as f32 * step_height,
                screen_width(),
                step_height,
                fade_color,
            );
            
            // Bottom gradient (fade downward from FOV edge)
            draw_rectangle(
                0.0,
                fov_center + fov_half_range + i as f32 * step_height,
                screen_width(),
                step_height,
                fade_color,
            );
        }
    }
    
    fn render_vertical_fov_with_fade(&self, pos: &Position, fov: &FOV) {
        let fade_distance = 80.0; // Distance over which to fade
        let fov_center = pos.x;
        let fov_half_range = fov.range / 2.0;
        
        // Draw the main FOV beam with noise shader
        self.noise_shader.render_fov_noise(
            fov_center,
            screen_height() / 2.0,
            fov.range,
            screen_height(),
        );
        
        // Draw fade gradients on left and right edges
        let gradient_steps = 8;
        for i in 0..gradient_steps {
            let progress = i as f32 / gradient_steps as f32;
            let fade_alpha = 0.3 * (1.0 - progress); // Fade from FOV alpha to 0
            
            let fade_color = Color::new(0.1, 0.1, 0.2, fade_alpha);
            let step_width = fade_distance / gradient_steps as f32;
            
            // Left gradient (fade leftward from FOV edge)
            draw_rectangle(
                fov_center - fov_half_range - (i + 1) as f32 * step_width,
                0.0,
                step_width,
                screen_height(),
                fade_color,
            );
            
            // Right gradient (fade rightward from FOV edge)
            draw_rectangle(
                fov_center + fov_half_range + i as f32 * step_width,
                0.0,
                step_width,
                screen_height(),
                fade_color,
            );
        }
    }

    fn render_static_entities(&self) {
        // Get bird position, FOV, and collision state for rendering
        if let Ok(mut bird_query) = self.world.query_one::<(&Position, &FOV, &CollisionState)>(self.bird_entity) {
            let (bird_pos, bird_fov, collision_state) = bird_query.get().unwrap();
            
            for (entity_id, (pos, entity)) in self.world.query::<(&Position, &StaticEntity)>().iter() {
                let mut base_color = match entity.entity_type {
                    EntityType::Rock => GRAY,
                    EntityType::Tree => GREEN,
                };
                
                let size = match entity.entity_type {
                    EntityType::Rock => 30.0,
                    EntityType::Tree => 40.0,
                };
                
                // Check if this entity is colliding with the bird
                let is_colliding = collision_state.colliding_entities[..collision_state.collision_count]
                    .iter()
                    .any(|&colliding_entity| colliding_entity == Some(entity_id));
                
                // Change color if colliding
                if is_colliding {
                    base_color = RED; // Highlight colliding entities in red
                }
                
                // Calculate visibility based on FOV
                let visibility = self.calculate_entity_visibility(pos, bird_pos, bird_fov, size);
                
                if visibility > 0.0 {
                    // Apply visibility to color (fade entities outside FOV)
                    let color = Color::new(
                        base_color.r,
                        base_color.g,
                        base_color.b,
                        base_color.a * visibility,
                    );
                    
                    draw_rectangle(pos.x - size/2.0, pos.y - size/2.0, size, size, color);
                }
            }
        }
    }
    
    fn calculate_entity_visibility(&self, entity_pos: &Position, bird_pos: &Position, fov: &FOV, entity_size: f32) -> f32 {
        match fov.direction {
            FOVDirection::Horizontal => {
                // Check if entity is within horizontal FOV range
                let fov_top = bird_pos.y - fov.range / 2.0;
                let fov_bottom = bird_pos.y + fov.range / 2.0;
                let entity_top = entity_pos.y - entity_size / 2.0;
                let entity_bottom = entity_pos.y + entity_size / 2.0;
                
                // Calculate overlap
                let overlap_start = entity_top.max(fov_top);
                let overlap_end = entity_bottom.min(fov_bottom);
                
                if overlap_start < overlap_end {
                    // Calculate visibility based on how much of the entity is inside FOV
                    let overlap_height = overlap_end - overlap_start;
                    let visibility_ratio = overlap_height / entity_size;
                    visibility_ratio.clamp(0.0, 1.0)
                } else {
                    0.0 // No overlap, invisible
                }
            }
            FOVDirection::Vertical => {
                // Check if entity is within vertical FOV range
                let fov_left = bird_pos.x - fov.range / 2.0;
                let fov_right = bird_pos.x + fov.range / 2.0;
                let entity_left = entity_pos.x - entity_size / 2.0;
                let entity_right = entity_pos.x + entity_size / 2.0;
                
                // Calculate overlap
                let overlap_start = entity_left.max(fov_left);
                let overlap_end = entity_right.min(fov_right);
                
                if overlap_start < overlap_end {
                    // Calculate visibility based on how much of the entity is inside FOV
                    let overlap_width = overlap_end - overlap_start;
                    let visibility_ratio = overlap_width / entity_size;
                    visibility_ratio.clamp(0.0, 1.0)
                } else {
                    0.0 // No overlap, invisible
                }
            }
        }
    }

    fn render_bird(&self) {
        if let Ok(mut query) = self.world.query_one::<(&Position, &FOV)>(self.bird_entity) {
            let (pos, fov) = query.get().unwrap();
            
            // Draw bird body as solid yellow rectangle
            draw_rectangle(pos.x - 15.0, pos.y - 15.0, 30.0, 30.0, YELLOW);
            
            // Draw eyes based on FOV direction
            let eye_size = 4.0;
            let eye_color = BLACK;
            
            match fov.direction {
                FOVDirection::Horizontal => {
                    // Moving left/right - eyes on top and bottom
                    let eye_offset_y = 8.0;
                    let eye_x = pos.x;
                    
                    // Top eye
                    draw_circle(eye_x, pos.y - eye_offset_y, eye_size, eye_color);
                    
                    // Bottom eye
                    draw_circle(eye_x, pos.y + eye_offset_y, eye_size, eye_color);
                }
                FOVDirection::Vertical => {
                    // Moving up/down - eyes on left and right sides
                    let eye_offset_x = 8.0;
                    let eye_y = pos.y;
                    
                    // Left eye
                    draw_circle(pos.x - eye_offset_x, eye_y, eye_size, eye_color);
                    
                    // Right eye
                    draw_circle(pos.x + eye_offset_x, eye_y, eye_size, eye_color);
                }
            }
        }
    }

    fn render_ui(&self) {
        if let Ok(mut query) = self.world.query_one::<(&FOV, &CollisionState)>(self.bird_entity) {
            let (fov, collision_state) = query.get().unwrap();
            
            let fov_text = match fov.direction {
                FOVDirection::Horizontal => "FOV: Horizontal",
                FOVDirection::Vertical => "FOV: Vertical",
            };
            draw_text(fov_text, 10.0, 30.0, 20.0, WHITE);
            
            // Display collision information
            if collision_state.collision_count > 0 {
                draw_text(&format!("Collisions: {}", collision_state.collision_count), 10.0, 55.0, 20.0, RED);
                
                // Show which entities we're colliding with
                let mut y_offset = 80.0;
                for i in 0..collision_state.collision_count {
                    if let Some(entity_id) = collision_state.colliding_entities[i] {
                        if let Ok(mut entity_query) = self.world.query_one::<&StaticEntity>(entity_id) {
                            let static_entity = entity_query.get().unwrap();
                            let entity_name = match static_entity.entity_type {
                                EntityType::Rock => "Rock",
                                EntityType::Tree => "Tree",
                            };
                            draw_text(&format!("- {}", entity_name), 15.0, y_offset, 16.0, YELLOW);
                            y_offset += 20.0;
                        }
                    }
                }
            } else {
                draw_text("No Collisions", 10.0, 55.0, 20.0, GREEN);
            }
        }
        
        draw_text("Use WASD or Arrow Keys to move", 10.0, screen_height() - 20.0, 16.0, WHITE);
    }
}

#[macroquad::main("Birdseye ECS Game")]
async fn main() {
    let mut game_state = GameState::new().await;
    
    loop {
        let dt = get_frame_time();
        
        game_state.update(dt);
        game_state.render();
        
        next_frame().await
    }
}