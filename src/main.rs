use hecs::World;
use macroquad::prelude::*;

mod shader;
use shader::NoiseShader;

// Bird
const BIRD_SPEED: f32 = 200.0;
const BIRD_SIZE: f32 = 30.0;
const SPAWN_MARGIN: f32 = 50.0;
const BIRD_SAFE_RADIUS: f32 = 80.0;
const BIRD_EYE_SIZE: f32 = 4.0;
const BIRD_EYE_OFFSET: f32 = 8.0;

// FOV
const FOV_RANGE: f32 = 150.0;
const FOV_FADE_DISTANCE: f32 = 90.0;
const FOV_GRADIENT_STEPS: usize = 3;
const FOV_FADE_BASE_ALPHA: f32 = 0.9;
const FOV_FADE_COLOR: (f32, f32, f32) = (0.1, 0.1, 0.2);

// Animation
const ANIMATION_FRAME_DURATION: f32 = 0.3;
const ANIMATION_FRAME_COUNT: u32 = 2;
const MOVEMENT_THRESHOLD: f32 = 0.1;

// Radar ping
const PING_CYCLE_DURATION: f32 = 2.0;
const PING_MIN_RADIUS: f32 = 3.0;
const PING_MAX_RADIUS: f32 = 50.0;
const PING_LINE_THICKNESS: f32 = 2.0;
const PING_COLOR_BASE: (f32, f32, f32) = (0.6, 0.1, 0.1);
const PING_ALPHA_MAX: f32 = 0.9;

// Screen
const SCREEN_MARGIN: f32 = 20.0;
#[cfg(not(target_arch = "wasm32"))]
const WINDOW_SCALE: f32 = 0.8;

// Static entity spawn data: (x, y, entity_type, ping_timer_offset)
const ENTITY_SPAWNS: &[(EntityType, f32)] = &[
    (EntityType::Rock, 0.0),
    (EntityType::Tree, 0.5),
    (EntityType::Rock, 1.0),
    (EntityType::Tree, 1.5),
    (EntityType::Rock, 0.25),
    (EntityType::Rock, 0.75),
];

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
enum FovDirection {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy)]
struct Fov {
    direction: FovDirection,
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

impl EntityType {
    const fn size(self) -> f32 {
        match self {
            EntityType::Rock => 30.0,
            EntityType::Tree => 40.0,
        }
    }

    fn color(self) -> Color {
        match self {
            EntityType::Rock => GRAY,
            EntityType::Tree => GREEN,
        }
    }

    fn name(self) -> &'static str {
        match self {
            EntityType::Rock => "Rock",
            EntityType::Tree => "Tree",
        }
    }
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
    colliding_entities: [Option<hecs::Entity>; 4],
    collision_count: usize,
}

#[derive(Clone, Copy)]
struct RadarPing {
    timer: f32,
    active: bool,
}

fn is_horizontal_input() -> bool {
    is_key_down(KeyCode::Left) || is_key_down(KeyCode::Right)
        || is_key_down(KeyCode::A) || is_key_down(KeyCode::D)
}

fn is_vertical_input() -> bool {
    is_key_down(KeyCode::Up) || is_key_down(KeyCode::Down)
        || is_key_down(KeyCode::W) || is_key_down(KeyCode::S)
}

struct GameState {
    world: World,
    bird_entity: hecs::Entity,
    noise_shader: NoiseShader,
}

impl GameState {
    async fn new(sw: f32, sh: f32) -> Self {
        let mut world = World::new();
        let bird_pos = Position { x: sw / 2.0, y: sh / 2.0 };

        let bird_entity = world.spawn((
            bird_pos,
            Velocity { x: 0.0, y: 0.0 },
            Fov { direction: FovDirection::Vertical, range: FOV_RANGE },
            AnimationState {
                frame: 0,
                timer: 0.0,
                frame_duration: ANIMATION_FRAME_DURATION,
                is_moving: false,
            },
            Collider { width: BIRD_SIZE, height: BIRD_SIZE },
            CollisionState::default(),
            Bird,
        ));

        ENTITY_SPAWNS.iter().for_each(|&(entity_type, ping_timer)| {
            let size = entity_type.size();
            let half = size / 2.0;
            let pos = std::iter::repeat_with(|| Position {
                x: rand::gen_range(SPAWN_MARGIN + half, sw - SPAWN_MARGIN - half),
                y: rand::gen_range(SPAWN_MARGIN + half, sh - SPAWN_MARGIN - half),
            })
            .find(|p| {
                let dx = p.x - bird_pos.x;
                let dy = p.y - bird_pos.y;
                (dx * dx + dy * dy).sqrt() > BIRD_SAFE_RADIUS
            })
            .expect("Could not place entity away from bird");

            world.spawn((
                pos,
                StaticEntity { entity_type },
                Collider { width: size, height: size },
                RadarPing { timer: ping_timer, active: false },
            ));
        });

        let noise_shader = NoiseShader::new().expect("Failed to create noise shader");

        Self { world, bird_entity, noise_shader }
    }

    fn update(&mut self, dt: f32) {
        self.update_bird_movement(dt);
        self.update_fov_direction();
        self.update_animations(dt);
        self.update_radar_pings(dt);
        self.update_collisions();
    }

    fn update_bird_movement(&mut self, dt: f32) {
        if let Ok((pos, velocity)) = self.world.query_one_mut::<(&mut Position, &mut Velocity)>(self.bird_entity) {
            velocity.x = 0.0;
            velocity.y = 0.0;

            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                velocity.x = -BIRD_SPEED;
            }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                velocity.x = BIRD_SPEED;
            }
            if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
                velocity.y = -BIRD_SPEED;
            }
            if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
                velocity.y = BIRD_SPEED;
            }

            pos.x = (pos.x + velocity.x * dt).clamp(SCREEN_MARGIN, screen_width() - SCREEN_MARGIN);
            pos.y = (pos.y + velocity.y * dt).clamp(SCREEN_MARGIN, screen_height() - SCREEN_MARGIN);
        }
    }

    fn update_fov_direction(&mut self) {
        if let Ok(fov) = self.world.query_one_mut::<&mut Fov>(self.bird_entity) {
            if is_horizontal_input() {
                fov.direction = FovDirection::Horizontal;
            } else if is_vertical_input() {
                fov.direction = FovDirection::Vertical;
            }
        }
    }

    fn update_animations(&mut self, dt: f32) {
        if let Ok((vel, anim)) = self.world.query_one_mut::<(&Velocity, &mut AnimationState)>(self.bird_entity) {
            anim.is_moving = vel.x.abs() > MOVEMENT_THRESHOLD || vel.y.abs() > MOVEMENT_THRESHOLD;

            anim.timer += dt;
            if anim.timer >= anim.frame_duration {
                anim.timer = 0.0;
                anim.frame = (anim.frame + 1) % ANIMATION_FRAME_COUNT;
            }
        }
    }

    fn update_radar_pings(&mut self, dt: f32) {
        let (bird_pos, bird_fov) = self.world
            .query_one::<(&Position, &Fov)>(self.bird_entity)
            .ok()
            .and_then(|mut q| q.get().map(|(p, f)| (*p, *f)))
            .expect("Bird must have Position and Fov");

        self.world
            .query_mut::<(&Position, &StaticEntity, &mut RadarPing)>()
            .into_iter()
            .for_each(|(_, (pos, entity, ping))| {
                let visibility = Self::calculate_entity_visibility(
                    pos, &bird_pos, &bird_fov, entity.entity_type.size(),
                );
                if visibility == 0.0 {
                    ping.active = true;
                    ping.timer = (ping.timer + dt) % PING_CYCLE_DURATION;
                } else {
                    ping.active = false;
                    ping.timer = 0.0;
                }
            });
    }

    fn update_collisions(&mut self) {
        if let Ok(mut bird_query) = self.world.query_one::<(&Position, &Collider, &mut CollisionState)>(self.bird_entity) {
            let (bird_pos, bird_collider, collision_state) = bird_query.get().unwrap();

            collision_state.colliding_entities = [None; 4];
            collision_state.collision_count = 0;

            for (entity_id, (pos, collider)) in self.world.query::<(&Position, &Collider)>().iter() {
                if entity_id == self.bird_entity {
                    continue;
                }

                if self.check_collision(bird_pos, bird_collider, pos, collider)
                    && collision_state.collision_count < 4
                {
                    collision_state.colliding_entities[collision_state.collision_count] = Some(entity_id);
                    collision_state.collision_count += 1;
                }
            }
        }
    }

    fn check_collision(&self, pos1: &Position, col1: &Collider, pos2: &Position, col2: &Collider) -> bool {
        let half_w1 = col1.width / 2.0;
        let half_h1 = col1.height / 2.0;
        let half_w2 = col2.width / 2.0;
        let half_h2 = col2.height / 2.0;

        !(pos1.x - half_w1 >= pos2.x + half_w2
            || pos1.x + half_w1 <= pos2.x - half_w2
            || pos1.y - half_h1 >= pos2.y + half_h2
            || pos1.y + half_h1 <= pos2.y - half_h2)
    }

    fn render(&self) {
        clear_background(BLACK);
        self.render_fov();
        self.render_radar_pings();
        self.render_static_entities();
        self.render_bird();
        self.render_ui();
    }

    fn render_fov(&self) {
        if let Ok(mut query) = self.world.query_one::<(&Position, &Fov)>(self.bird_entity) {
            let (pos, fov) = query.get().unwrap();
            self.render_fov_with_fade(pos, fov);
        }
    }

    fn render_fov_with_fade(&self, pos: &Position, fov: &Fov) {
        let steps_f = FOV_GRADIENT_STEPS as f32;

        let (fov_center, beam_x, beam_y, beam_w, beam_h) = match fov.direction {
            FovDirection::Horizontal => (
                pos.y,
                screen_width() / 2.0, pos.y,
                screen_width(), fov.range,
            ),
            FovDirection::Vertical => (
                pos.x,
                pos.x, screen_height() / 2.0,
                fov.range, screen_height(),
            ),
        };

        self.noise_shader.render_fov_noise(beam_x, beam_y, beam_w, beam_h);

        let fov_half_range = fov.range / 2.0;
        let step_size = FOV_FADE_DISTANCE / steps_f;

        (0..FOV_GRADIENT_STEPS).for_each(|i| {
            let fade_alpha = FOV_FADE_BASE_ALPHA * (1.0 - i as f32 / steps_f);
            let fade_color = Color::new(FOV_FADE_COLOR.0, FOV_FADE_COLOR.1, FOV_FADE_COLOR.2, fade_alpha);

            let near_offset = fov_center - fov_half_range - (i + 1) as f32 * step_size;
            let far_offset = fov_center + fov_half_range + i as f32 * step_size;

            match fov.direction {
                FovDirection::Horizontal => {
                    draw_rectangle(0.0, near_offset, screen_width(), step_size, fade_color);
                    draw_rectangle(0.0, far_offset, screen_width(), step_size, fade_color);
                }
                FovDirection::Vertical => {
                    draw_rectangle(near_offset, 0.0, step_size, screen_height(), fade_color);
                    draw_rectangle(far_offset, 0.0, step_size, screen_height(), fade_color);
                }
            }
        });
    }

    fn render_radar_pings(&self) {
        self.world
            .query::<(&Position, &RadarPing)>()
            .iter()
            .filter(|(_, (_, ping))| ping.active)
            .for_each(|(_, (pos, ping))| {
                let progress = ping.timer / PING_CYCLE_DURATION;
                let radius = PING_MIN_RADIUS + progress * PING_MAX_RADIUS;
                let alpha = PING_ALPHA_MAX * (1.0 - progress);
                let color = Color::new(
                    PING_COLOR_BASE.0,
                    PING_COLOR_BASE.1,
                    PING_COLOR_BASE.2,
                    alpha,
                );
                draw_circle_lines(pos.x, pos.y, radius, PING_LINE_THICKNESS, color);
            });
    }

    fn render_static_entities(&self) {
        if let Ok(mut bird_query) = self.world.query_one::<(&Position, &Fov, &CollisionState)>(self.bird_entity) {
            let (bird_pos, bird_fov, collision_state) = bird_query.get().unwrap();
            let colliding = &collision_state.colliding_entities[..collision_state.collision_count];

            self.world.query::<(&Position, &StaticEntity)>()
                .iter()
                .map(|(entity_id, (pos, entity))| {
                    let size = entity.entity_type.size();
                    let base_color = if colliding.contains(&Some(entity_id)) {
                        RED
                    } else {
                        entity.entity_type.color()
                    };
                    let visibility = Self::calculate_entity_visibility(pos, bird_pos, bird_fov, size);
                    (pos, size, base_color, visibility)
                })
                .filter(|(_, _, _, visibility)| *visibility > 0.0)
                .for_each(|(pos, size, color, visibility)| {
                    let half = size / 2.0;
                    let color = Color::new(color.r, color.g, color.b, color.a * visibility);
                    draw_rectangle(pos.x - half, pos.y - half, size, size, color);
                });
        }
    }

    fn interval_overlap_ratio(fov_min: f32, fov_max: f32, entity_min: f32, entity_max: f32) -> f32 {
        let overlap_start = entity_min.max(fov_min);
        let overlap_end = entity_max.min(fov_max);
        if overlap_start < overlap_end {
            let entity_size = entity_max - entity_min;
            ((overlap_end - overlap_start) / entity_size).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn calculate_entity_visibility(entity_pos: &Position, bird_pos: &Position, fov: &Fov, entity_size: f32) -> f32 {
        let half = entity_size / 2.0;
        let fov_half = fov.range / 2.0;

        match fov.direction {
            FovDirection::Horizontal => Self::interval_overlap_ratio(
                bird_pos.y - fov_half, bird_pos.y + fov_half,
                entity_pos.y - half, entity_pos.y + half,
            ),
            FovDirection::Vertical => Self::interval_overlap_ratio(
                bird_pos.x - fov_half, bird_pos.x + fov_half,
                entity_pos.x - half, entity_pos.x + half,
            ),
        }
    }

    fn render_bird(&self) {
        if let Ok(mut query) = self.world.query_one::<(&Position, &Fov)>(self.bird_entity) {
            let (pos, fov) = query.get().unwrap();
            let half = BIRD_SIZE / 2.0;

            draw_rectangle(pos.x - half, pos.y - half, BIRD_SIZE, BIRD_SIZE, YELLOW);

            let eye_offsets: [(f32, f32); 2] = match fov.direction {
                FovDirection::Horizontal => [(0.0, -BIRD_EYE_OFFSET), (0.0, BIRD_EYE_OFFSET)],
                FovDirection::Vertical => [(-BIRD_EYE_OFFSET, 0.0), (BIRD_EYE_OFFSET, 0.0)],
            };

            eye_offsets.iter().for_each(|(dx, dy)| {
                draw_circle(pos.x + dx, pos.y + dy, BIRD_EYE_SIZE, BLACK);
            });
        }
    }

    fn render_ui(&self) {
        if let Ok(mut query) = self.world.query_one::<(&Fov, &CollisionState)>(self.bird_entity) {
            let (fov, collision_state) = query.get().unwrap();

            let fov_text = match fov.direction {
                FovDirection::Horizontal => "FOV: Horizontal",
                FovDirection::Vertical => "FOV: Vertical",
            };
            draw_text(fov_text, 10.0, 30.0, 20.0, WHITE);

            if collision_state.collision_count > 0 {
                draw_text(&format!("Collisions: {}", collision_state.collision_count), 10.0, 55.0, 20.0, RED);

                collision_state.colliding_entities[..collision_state.collision_count]
                    .iter()
                    .flatten()
                    .filter_map(|&entity_id| {
                        self.world.query_one::<&StaticEntity>(entity_id).ok()
                    })
                    .enumerate()
                    .for_each(|(i, mut entity_query)| {
                        let name = entity_query.get().unwrap().entity_type.name();
                        draw_text(&format!("- {}", name), 15.0, 80.0 + i as f32 * 20.0, 16.0, YELLOW);
                    });
            } else {
                draw_text("No Collisions", 10.0, 55.0, 20.0, GREEN);
            }
        }

        draw_text("Use WASD or Arrow Keys to move", 10.0, screen_height() - 20.0, 16.0, WHITE);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Birdseye ECS Game".to_owned(),
        fullscreen: cfg!(not(target_arch = "wasm32")),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    next_frame().await;

    #[cfg(not(target_arch = "wasm32"))]
    let (target_w, target_h) = {
        let monitor_w = screen_width();
        let monitor_h = screen_height();
        set_fullscreen(false);
        next_frame().await;
        let dims = (monitor_w * WINDOW_SCALE, monitor_h * WINDOW_SCALE);
        request_new_screen_size(dims.0, dims.1);
        next_frame().await;
        dims
    };

    #[cfg(target_arch = "wasm32")]
    let (target_w, target_h) = (screen_width(), screen_height());

    let mut game_state = GameState::new(target_w, target_h).await;

    loop {
        let dt = get_frame_time();

        game_state.update(dt);
        game_state.render();

        next_frame().await
    }
}
