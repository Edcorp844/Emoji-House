use crate::bullet::Bullet;
use crate::display::Display;
use crate::enemy::Enemy;
use crate::player::Player;
use std::cell::RefCell;
use std::collections::HashSet;
use std::f32::consts::PI;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(PartialEq, Clone, Copy)]
/// Represents the possible states of the game simulation.
pub enum GameState {
    /// Initial splash screen with animated title.
    Intro,
    /// Active gameplay state where players can move and shoot.
    Playing,
    /// Paused simulation state with overlay.
    Paused,
    /// Terminal state after player health reaches zero.
    GameOver,
    /// Display of developers and inspirations.
    Credits,
}

#[derive(Clone)]
struct Star {
    x: f64,
    y: f64,
    r: f64,
    speed: f64,
    opacity: f64,
}

#[wasm_bindgen]
pub struct Game {
    instance_id: i32,
    parent_selector: String,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) display: Option<Display>,
    pub(crate) mapdata: Option<Vec<Vec<u8>>>,
    pub(crate) players: Vec<Player>,
    pub(crate) enemies: Vec<Enemy>,
    pub(crate) z_buffer: RefCell<Vec<f64>>,
    pressed_keys: HashSet<String>,
    pub(crate) audio_ctx: Option<web_sys::AudioContext>,
    pub(crate) messages: Vec<(String, f32)>,
    pub(crate) state: GameState,
    pub(crate) radar_angle: f32,
    pub(crate) frame_count: u64,
    pub(crate) level: u32,
    pub(crate) level_timer: f32,
    pub(crate) level_duration: f32,
    stars: Vec<Star>,
}

#[wasm_bindgen]
impl Game {
    /// Creates a new instance of the EmojiHouse game engine.
    /// 
    /// # Arguments
    /// * `instance_id` - Unique identifier for this game session.
    /// * `parent_selector` - CSS selector of the DOM element to mount the canvas (e.g., "#wasm-root").
    /// * `width` - Display width in pixels.
    /// * `height` - Display height in pixels.
    #[wasm_bindgen(constructor)]
    pub fn new(instance_id: i32, parent_selector: String, width: u32, height: u32) -> Game {
        Game {
            instance_id,
            parent_selector,
            width,
            height,
            display: None,
            mapdata: None,
            players: Vec::new(),
            enemies: Vec::new(),
            z_buffer: RefCell::new(Vec::with_capacity(width as usize)),
            pressed_keys: HashSet::new(),
            audio_ctx: None,
            messages: Vec::new(),
            state: GameState::Intro,
            radar_angle: 0.0,
            frame_count: 0,
            level: 1,
            level_duration: 60.0,
            level_timer: 60.0,
            stars: (0..150)
                .map(|_| Star {
                    x: js_sys::Math::random() * width as f64,
                    y: js_sys::Math::random() * height as f64,
                    r: js_sys::Math::random() * 1.5 + 0.3,
                    speed: js_sys::Math::random() * 0.5 + 0.1,
                    opacity: js_sys::Math::random(),
                })
                .collect(),
        }
    }

    /// Initializes the rendering display and prepares the map data.
    /// Should be called immediately after the constructor.
    pub fn set_up(&mut self) -> Result<(), JsValue> {
        let display = Display::new(
            self.width as f64,
            self.height as f64,
            self.parent_selector.clone(),
        );
        display.draw_static_background();
        self.display = Some(display);

        // Dynamic map with irregular row lengths
        self.mapdata = Some(vec![
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 1, 1, 1, 0, 1, 1, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 1, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1],
            vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        ]);

        let initial_depth = 1000.0;
        self.z_buffer
            .replace(vec![initial_depth; self.width as usize]);

        self.add_player(1, "Player 1".to_string());

        let p_pos = if let Some(player) = self.players.first() {
            if let Some(pos) = player.state.as_ref().and_then(|s| s.position.as_ref()) {
                (pos.x, pos.y)
            } else {
                (8.0, 8.0)
            }
        } else {
            (8.0, 8.0)
        };

        for emoji in [
            "👻", "👽", "👑", "👿", "👻", "👽", "👑", "👿", "👻", "👽", "👑", "👿",
        ]
        .iter()
        {
            self.enemies
                .push(Enemy::new(emoji.to_string(), &self.mapdata, p_pos));
        }

        self.add_message("WASD to Move | Mouse to Aim & Shoot".to_string(), 5.0);
        Ok(())
    }

    pub fn add_message(&mut self, text: String, duration: f32) {
        self.messages.push((text, duration));
    }

    /// Handles keyboard input events from the browser.
    /// 
    /// # Arguments
    /// * `key` - The raw key string from the JS event (e.g., "Enter", "w").
    pub fn handle_keydown(&mut self, key: String) {
        let key_lower = key.to_lowercase();
        self.pressed_keys.insert(key_lower.clone());

        // Lazy init AudioContext on first interaction
        if self.audio_ctx.is_none() {
            self.audio_ctx = web_sys::AudioContext::new().ok();
        }

        match self.state {
            GameState::Intro => {
                if key_lower == " " || key_lower == "enter" || key_lower == "r" {
                    self.start_game();
                } else if key_lower == "c" {
                    self.state = GameState::Credits;
                }
                return;
            }
            GameState::GameOver => {
                if key_lower == "r" || key_lower == " " || key_lower == "enter" {
                    self.reset_game();
                    self.start_game();
                }
                return;
            }
            GameState::Credits => {
                if key_lower == "escape" || key_lower == " " || key_lower == "enter" {
                    self.state = GameState::Intro;
                }
                return;
            }
            GameState::Paused => {
                if key_lower == "p" || key_lower == "escape" {
                    self.state = GameState::Playing;
                }
                return;
            }
            GameState::Playing => {
                if key_lower == "p" {
                    self.state = GameState::Paused;
                    return;
                }
                if key_lower == "escape" {
                    self.state = GameState::Intro;
                    return;
                }
            }
        }

        // Trigger shooting on spacebar or specific key
        if key_lower == " " || key_lower == "f" {
            self.process_shooting(1);
        }
    }

    /// Notifies the engine that a key has been released.
    pub fn handle_keyup(&mut self, key: String) {
        self.pressed_keys.remove(&key.to_lowercase());
    }

    /// Handles mouse click events, primarily for shooting and menu selection.
    pub fn handle_mousedown(&mut self) {
        match self.state {
            GameState::Intro => {
                self.start_game();
            }
            GameState::GameOver => {
                self.reset_game();
                self.start_game();
            }
            GameState::Credits => {
                self.state = GameState::Intro;
            }
            GameState::Paused => {
                self.state = GameState::Playing;
            }
            GameState::Playing => {
                if self.audio_ctx.is_none() {
                    self.audio_ctx = web_sys::AudioContext::new().ok();
                }
                self.process_shooting(1);
            }
        }
    }

    fn start_game(&mut self) {
        self.state = GameState::Playing;
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        if let Some(canvas) = document.query_selector("canvas").ok().flatten() {
            let _ = canvas
                .dyn_into::<web_sys::HtmlElement>()
                .unwrap()
                .request_pointer_lock();
        }
    }

    fn reset_game(&mut self) {
        for player in self.players.iter_mut() {
            player.health = 100;
            player.score = 0;
            player.is_dead = false;
            if let Some(state) = player.state.as_mut() {
                if let Some(pos) = state.position.as_mut() {
                    pos.x = 2.0;
                    pos.y = 2.0;
                    pos.angle = 0.0;
                }
            }
        }

        self.level = 1;
        self.level_timer = self.level_duration;
        self.mapdata = Some(Self::generate_random_map(20, 20));
        self.enemies.clear();
        self.spawn_level_enemies();

        self.messages.clear();
        self.add_message("SIMULATION RESET | LEVEL 1".to_string(), 3.0);
    }

    /// Spawns a new wave of enemies based on the current level.
    /// Archetypes change every few levels to vary combat.
    fn spawn_level_enemies(&mut self) {
        let p_pos = if let Some(player) = self.players.first() {
            if let Some(pos) = player.state.as_ref().and_then(|s| s.position.as_ref()) {
                (pos.x, pos.y)
            } else {
                (2.0, 2.0)
            }
        } else {
            (2.0, 2.0)
        };

        let count = self.level * 5;
        for _ in 0..count {
            let emoji = match self.level % 4 {
                0 => "👿",
                1 => "👻",
                2 => "👽",
                _ => "👑",
            };
            self.enemies
                .push(Enemy::new(emoji.to_string(), &self.mapdata, p_pos));
        }
    }

    /// Procedurally generates a randomized 2D map with boundary walls.
    /// Ensures a safe zone around the initial player spawn.
    fn generate_random_map(width: usize, height: usize) -> Vec<Vec<u8>> {
        let mut map = vec![vec![0; width]; height];
        // Boundaries
        for i in 0..width {
            map[0][i] = 1;
            map[height - 1][i] = 1;
        }
        for i in 0..height {
            map[i][0] = 1;
            map[i][width - 1] = 1;
        }

        // Random Pillars/Blocks
        for _ in 0..30 {
            let rx = (js_sys::Math::random() * (width - 2) as f64) as usize + 1;
            let ry = (js_sys::Math::random() * (height - 2) as f64) as usize + 1;
            if (rx > 3 || ry > 3) {
                // Keep start area clear
                map[ry][rx] = 1;
            }
        }
        map
    }

    /// Processes mouse movement for first-person look rotation.
    /// 
    /// # Arguments
    /// * `movement_x` - Relative horizontal movement from the mouse event.
    pub fn handle_mouse_move(&mut self, movement_x: f32) {
        let player_id = 1;
        if let Some(player) = self.players.iter_mut().find(|p| p.id == player_id) {
            let sensitivity = 0.0015;
            player.vel_angle += movement_x * sensitivity;
        }
    }
    fn process_shooting(&mut self, player_id: i32) {
        let game_w = self.width as f64;
        let game_h = self.height as f64;

        let map = match self.mapdata.as_ref() {
            Some(m) => m,
            None => return,
        };

        let mut pending_messages = Vec::new();

        if let Some(player) = self.players.iter_mut().find(|p| p.id == player_id) {
            let mut enemy_killed = false;
            player.weapon.shoot();
            crate::util::Util::play_sound(&self.audio_ctx, 440.0, 0.1, "sine", 0.15); // Shoot sound

            let (px, py, p_angle) =
                if let Some(pos) = player.state.as_ref().and_then(|s| s.position.as_ref()) {
                    (pos.x as f64, pos.y as f64, pos.angle as f64)
                } else {
                    return;
                };

            // 1. Get distance to the wall (the maximum range of the shot)
            let wall_dist = Self::cast_single_ray(px, py, p_angle, map);

            // 2. Check enemies
            let ray_dir_x = p_angle.cos();
            let ray_dir_y = p_angle.sin();

            for enemy in self.enemies.iter_mut().filter(|e| e.active) {
                // Vector from player to enemy
                let vec_x = enemy.x as f64 - px;
                let vec_y = enemy.y as f64 - py;

                // Project enemy position onto the ray direction (dot product)
                let projection = vec_x * ray_dir_x + vec_y * ray_dir_y;

                // If the enemy is behind the player or further than the wall hit, skip
                if projection < 0.0 || projection > wall_dist {
                    continue;
                }

                // Calculate the perpendicular distance from the enemy to the ray
                let closest_point_x = px + ray_dir_x * projection;
                let closest_point_y = py + ray_dir_y * projection;

                let dist_to_ray = ((enemy.x as f64 - closest_point_x).powi(2)
                    + (enemy.y as f64 - closest_point_y).powi(2))
                .sqrt();

                // 3. Register Hit
                if dist_to_ray < 0.4 {
                    // 0.4 is the enemy hit-box size
                    enemy.health -= 25;
                    enemy.hit_timer = 1.0; // Trigger visual effect

                    if enemy.health <= 0 {
                        enemy.active = false;
                        enemy.emoji = "💥".to_string(); // Temporary death effect
                        crate::util::Util::play_sound(&self.audio_ctx, 100.0, 0.4, "sawtooth", 0.3); // Death sound

                        // Increment score directly on the already borrowed player
                        player.score += 100;
                        enemy_killed = true;
                    } else {
                        crate::util::Util::play_sound(&self.audio_ctx, 220.0, 0.1, "square", 0.2); // Hit sound
                    }
                    // Break after first hit if you don't want "piercing" bullets
                    break;
                }
            }

            if enemy_killed {
                pending_messages.push(("+100 SCORE".to_string(), 1.5));
            }

            let (px, py, p_angle) =
                if let Some(pos) = player.state.as_ref().and_then(|s| s.position.as_ref()) {
                    (pos.x as f64, pos.y as f64, pos.angle as f64)
                } else {
                    return;
                };

            let hit_dist = Self::cast_single_ray(px, py, p_angle, map);

            let crosshair_y_offset = 20.0;
            let screen_hit_x = game_w / 2.0 - 30.0;
            let screen_hit_y = (game_h / 2.0) + crosshair_y_offset;

            player.weapon.impacts.push(Bullet {
                x: screen_hit_x,
                y: screen_hit_y,
                life: 1.0,
            });

            // Create Tracer Ray
            // muzzle_x/y should match the weapon sprite's barrel tip on screen
            let muzzle_x = (game_w / 2.0) - 38.0; // Centered offset
            let muzzle_y = game_h - 130.0; // Positioned near the gun barrel

            player.weapon.tracers.push(crate::tracer::Tracer::new(
                muzzle_x,
                muzzle_y,
                screen_hit_x,
                screen_hit_y,
            ));
        }

        for (text, timer) in pending_messages {
            self.add_message(text, timer);
        }
    }

    /// Performs a single raycast through the 2D grid and returns the distance to the first wall.
    /// Implements DDA (Digital Differential Analyzer) for grid traversal.
    fn cast_single_ray(px: f64, py: f64, angle: f64, map: &Vec<Vec<u8>>) -> f64 {
        let r_dir_x = angle.cos();
        let r_dir_y = angle.sin();

        let mut m_x = px.floor() as i32;
        let mut m_y = py.floor() as i32;

        let d_dist_x = (1.0 / r_dir_x).abs();
        let d_dist_y = (1.0 / r_dir_y).abs();

        let (step_x, mut s_dist_x) = if r_dir_x < 0.0 {
            (-1, (px - m_x as f64) * d_dist_x)
        } else {
            (1, (m_x as f64 + 1.0 - px) * d_dist_x)
        };
        let (step_y, mut s_dist_y) = if r_dir_y < 0.0 {
            (-1, (py - m_y as f64) * d_dist_y)
        } else {
            (1, (m_y as f64 + 1.0 - py) * d_dist_y)
        };

        let mut hit = false;
        let mut side = 0;

        for _ in 0..50 {
            if s_dist_x < s_dist_y {
                s_dist_x += d_dist_x;
                m_x += step_x;
                side = 0;
            } else {
                s_dist_y += d_dist_y;
                m_y += step_y;
                side = 1;
            }

            if m_y < 0
                || m_y as usize >= map.len()
                || m_x < 0
                || m_x as usize >= map[m_y as usize].len()
            {
                break;
            }
            if map[m_y as usize][m_x as usize] == 1 {
                hit = true;
                break;
            }
        }

        if side == 0 {
            s_dist_x - d_dist_x
        } else {
            s_dist_y - d_dist_y
        }
    }

    /// Updates the game state for the current frame.
    /// Handles physics, enemy AI, level progression, and animation timers.
    pub fn update(&mut self) {
        let player_id = 1;
        self.frame_count += 1;

        // Update Stars
        let h = self.height as f64;
        let w = self.width as f64;
        for star in self.stars.iter_mut() {
            star.y += star.speed;
            if star.y > h {
                star.y = 0.0;
                star.x = js_sys::Math::random() * w;
            }
        }

        if self.state != GameState::Playing {
            self.draw();
            return;
        }

        let map = match self.mapdata.as_ref() {
            Some(m) => m,
            None => return,
        };

        if let Some(player) = self.players.iter_mut().find(|p| p.id == player_id) {
            // 1. Movement State Check
            let is_moving = [
                "w",
                "s",
                "a",
                "d",
                "arrowup",
                "arrowdown",
                "arrowleft",
                "arrowright",
            ]
            .iter()
            .any(|&key| self.pressed_keys.contains(key));

            player.weapon.update(is_moving);

            if let Some(pos) = player.state.as_mut().and_then(|s| s.position.as_mut()) {
                let accel = 0.015;
                let friction = 0.85;
                let rotate_friction = 0.7;

                // 2. Forward / Backward (W & S)
                if self.pressed_keys.contains("w") || self.pressed_keys.contains("arrowup") {
                    player.vel_x += pos.angle.cos() * accel;
                    player.vel_y += pos.angle.sin() * accel;
                }
                if self.pressed_keys.contains("s") || self.pressed_keys.contains("arrowdown") {
                    player.vel_x -= pos.angle.cos() * accel;
                    player.vel_y -= pos.angle.sin() * accel;
                }

                // 3. Sideways Strafing (A & D)
                let strafe_angle = pos.angle + std::f32::consts::PI / 2.0;
                if self.pressed_keys.contains("a") || self.pressed_keys.contains("arrowleft") {
                    player.vel_x -= strafe_angle.cos() * accel;
                    player.vel_y -= strafe_angle.sin() * accel;
                }
                if self.pressed_keys.contains("d") || self.pressed_keys.contains("arrowright") {
                    player.vel_x += strafe_angle.cos() * accel;
                    player.vel_y += strafe_angle.sin() * accel;
                }

                // Apply Friction
                player.vel_x *= friction;
                player.vel_y *= friction;
                player.vel_angle *= rotate_friction;

                // Update Position and Angle
                pos.angle += player.vel_angle;

                let dx = player.vel_x;
                let dy = player.vel_y;

                // 4. Collision Detection with Sliding
                let buffer = 0.2;

                // Check X Movement
                let next_x = pos.x + dx;
                let check_x = if dx > 0.0 {
                    next_x + buffer
                } else {
                    next_x - buffer
                };
                let current_map_y = pos.y.floor() as usize;

                if let Some(row) = map.get(current_map_y) {
                    if let Some(&tile) = row.get(check_x.floor() as usize) {
                        if tile == 0 {
                            pos.x = next_x;
                        } else {
                            player.vel_x = 0.0;
                        }
                    }
                }

                // Check Y Movement
                let next_y = pos.y + dy;
                let check_y = if dy > 0.0 {
                    next_y + buffer
                } else {
                    next_y - buffer
                };
                let current_map_x = pos.x.floor() as usize;

                if let Some(row) = map.get(check_y.floor() as usize) {
                    if let Some(&tile) = row.get(current_map_x) {
                        if tile == 0 {
                            pos.y = next_y;
                        } else {
                            player.vel_y = 0.0;
                        }
                    }
                }
            }
        }

        // Final render
        self.update_enemies(player_id);

        // Time-based Leveling
        self.level_timer -= 0.016; // 60fps
        if self.level_timer <= 0.0 {
            self.level += 1;
            self.level_timer = self.level_duration;

            self.mapdata = Some(Self::generate_random_map(20, 20));
            self.enemies.clear();
            self.spawn_level_enemies();

            let msg = format!("PROTOCOL ADVANCED: LEVEL {}", self.level);
            self.add_message(msg, 4.0);
            crate::util::Util::play_sound(&self.audio_ctx, 1000.0, 0.4, "sine", 0.6);
        }

        // Update messages
        self.messages.retain_mut(|m| {
            m.1 -= 0.016; // Roughly 60fps
            m.1 > 0.0
        });

        // Update radar
        self.radar_angle = (self.radar_angle + 0.05) % (PI * 2.0);

        self.draw();
    }

    /// Renders the current frame to the web canvas.
    /// Handles background, 3D world, HUD, and post-processing filters.
    pub fn draw(&self) {
        let player_id = 1;
        let display = match self.display.as_ref() {
            Some(d) => d,
            None => return,
        };

        let ctx = &display.game_ctx;
        ctx.clear_rect(0.0, 0.0, display.width as f64, display.height as f64);

        // 1. Background: Solid Black
        ctx.set_fill_style_str("#000");
        ctx.fill_rect(0.0, 0.0, display.width as f64, display.height as f64);

        // 2. Starfield
        self.render_starfield(display);

        if self.state == GameState::Intro {
            self.render_intro(display);
            self.render_crt_effects(display);
            return;
        }

        if self.state == GameState::Credits {
            self.render_credits(display);
            self.render_crt_effects(display);
            return;
        }

        if self.state == GameState::Paused {
            if let Some(player) = self.players.iter().find(|p| p.id == player_id) {
                self.render_walls(display, player);
                self.render_enemies(display, player);
                player.weapon.draw_ui(display);
                self.render_professional_hud(display, player);
                self.render_pause_screen(display);
            }
            self.render_minimap();
            self.render_crt_effects(display);
            return;
        }

        if let Some(player) = self.players.iter().find(|p| p.id == player_id) {
            self.render_walls(display, player);
            self.render_enemies(display, player);
            player.weapon.draw_ui(display);

            self.render_professional_hud(display, player);

            if player.is_dead {
                self.render_game_over(display, player);
            }
        }

        self.render_minimap();

        // 3. Post-Process: CRT Effects
        self.render_crt_effects(display);
    }

    fn render_starfield(&self, display: &Display) {
        let ctx = &display.game_ctx;
        for star in &self.stars {
            ctx.set_fill_style_str(&format!("rgba(255, 255, 255, {})", star.opacity));
            ctx.begin_path();
            ctx.arc(star.x, star.y, star.r, 0.0, std::f64::consts::PI * 2.0)
                .unwrap();
            ctx.fill();
        }
    }

    fn render_crt_effects(&self, display: &Display) {
        let ctx = &display.game_ctx;
        let w = display.width as f64;
        let h = display.height as f64;

        // Scanlines
        ctx.set_fill_style_str("rgba(0, 0, 0, 0.15)");
        for i in (0..display.height as i32).step_by(4) {
            ctx.fill_rect(0.0, i as f64, w, 2.0);
        }

        // CRT Vignette
        let gradient = ctx
            .create_radial_gradient(w / 2.0, h / 2.0, h / 3.0, w / 2.0, h / 2.0, h * 0.8)
            .unwrap();
        gradient.add_color_stop(0.0, "rgba(0, 0, 0, 0.0)").unwrap();
        gradient.add_color_stop(1.0, "rgba(0, 0, 0, 0.6)").unwrap();
        ctx.set_fill_style_canvas_gradient(&gradient);
        ctx.fill_rect(0.0, 0.0, w, h);

        // Subtle Pink Horizon Glow
        let horizon = ctx
            .create_radial_gradient(w / 2.0, h, 0.0, w / 2.0, h, h / 2.0)
            .unwrap();
        horizon
            .add_color_stop(0.0, "rgba(255, 45, 85, 0.15)")
            .unwrap();
        horizon
            .add_color_stop(1.0, "rgba(255, 45, 85, 0.0)")
            .unwrap();
        ctx.set_fill_style_canvas_gradient(&horizon);
        ctx.fill_rect(0.0, 0.0, w, h);
    }

    fn render_intro(&self, display: &Display) {
        let ctx = &display.game_ctx;
        let w = display.width as f64;
        let h = display.height as f64;

        // Title with Glitch Effect
        let offset_x = if self.frame_count % 30 < 5 {
            (js_sys::Math::random() * 10.0 - 5.0) as f64
        } else {
            0.0
        };

        ctx.set_text_align("center");
        ctx.set_font("bold 80px Arial"); // We'll use Arial but style it pixel-like

        // Cyan Glitch Layer
        if offset_x != 0.0 {
            ctx.set_fill_style_str("rgba(0, 255, 255, 0.4)");
            let _ = ctx.fill_text("EMOJI HOUSE", w / 2.0 + offset_x, h / 2.0 - 100.0);
        }

        // Main Title (Pink)
        ctx.set_shadow_blur(20.0);
        ctx.set_shadow_color("#ff2d55");
        ctx.set_fill_style_str("#ff2d55");
        let _ = ctx.fill_text("EMOJI HOUSE", w / 2.0, h / 2.0 - 100.0);
        ctx.set_shadow_blur(0.0);

        // Instructions Box
        let box_w = 420.0;
        let box_h = 220.0;
        let box_x = w / 2.0 - box_w / 2.0;
        let box_y = h / 2.0 - 50.0;

        ctx.set_stroke_style_str("rgba(255, 45, 85, 0.5)");
        ctx.set_line_width(2.0);
        ctx.stroke_rect(box_x, box_y, box_w, box_h);

        // Decorative Corner Brackets
        let len = 20.0;
        ctx.set_stroke_style_str("#ff2d55");
        ctx.set_line_width(4.0);
        // Top-left
        ctx.begin_path();
        ctx.move_to(box_x, box_y + len);
        ctx.line_to(box_x, box_y);
        ctx.line_to(box_x + len, box_y);
        ctx.stroke();
        // Bottom-right
        ctx.begin_path();
        ctx.move_to(box_x + box_w, box_y + box_h - len);
        ctx.line_to(box_x + box_w, box_y + box_h);
        ctx.line_to(box_x + box_w - len, box_y + box_h);
        ctx.stroke();

        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 18px monospace");
        let _ = ctx.fill_text("— HOW TO PLAY —", w / 2.0, box_y + 40.0);

        let controls = [
            ("WASD", "MOVE"),
            ("MOUSE", "AIM"),
            ("CLICK", "FIRE"),
            ("SPACE", "SHOOT"),
            ("C", "CREDITS"),
        ];

        for (i, (k, l)) in controls.iter().enumerate() {
            let row_y = box_y + 80.0 + (i as f64 * 30.0);
            ctx.set_fill_style_str("#ff2d55");
            ctx.fill_rect(w / 2.0 - 100.0, row_y - 15.0, 60.0, 20.0);
            ctx.set_fill_style_str("#000");
            let _ = ctx.fill_text(k, w / 2.0 - 70.0, row_y);
            ctx.set_fill_style_str("rgba(255, 255, 255, 0.6)");
            let _ = ctx.fill_text(l, w / 2.0 + 40.0, row_y);
        }

        // Pulsing Start Text
        let pulse = (self.radar_angle.cos() * 0.5 + 0.5) as f64;
        ctx.set_fill_style_str(&format!("rgba(255, 45, 85, {})", 0.4 + pulse * 0.6));
        ctx.set_font("bold 28px Arial");
        let _ = ctx.fill_text("— PRESS START —", w / 2.0, h - 100.0);
    }

    fn render_professional_hud(&self, display: &Display, player: &Player) {
        let ctx = &display.game_ctx;
        let w = display.width as f64;
        let h = display.height as f64;

        // 1. Pink Health HUD (Bottom Left)
        let bar_w = 250.0;
        let bar_h = 16.0;
        let x = 30.0;
        let y = h - 50.0;

        ctx.set_text_align("left");
        ctx.set_fill_style_str("#ff2d55");
        ctx.set_font("bold 12px monospace");
        let _ = ctx.fill_text("VITAL STATUS", x, y - 10.0);

        // Bar Background Blocks
        let segments = 10;
        let seg_w = (bar_w / segments as f64) - 4.0;
        let health_pct = player.health as f32 / 100.0;

        for i in 0..segments {
            let seg_x = x + (i as f64 * (seg_w + 4.0));
            if (i as f32 / segments as f32) < health_pct {
                ctx.set_fill_style_str("#ff2d55");
                ctx.set_shadow_blur(10.0);
                ctx.set_shadow_color("#ff2d55");
            } else {
                ctx.set_fill_style_str("rgba(255, 45, 85, 0.15)");
                ctx.set_shadow_blur(0.0);
            }
            ctx.fill_rect(seg_x, y, seg_w, bar_h);
        }
        ctx.set_shadow_blur(0.0);

        // 2. Cyber Score HUD (Top Right)
        ctx.set_text_align("right");
        ctx.set_fill_style_str("#ff2d55");
        ctx.set_font("bold 36px monospace");
        ctx.set_shadow_blur(15.0);
        ctx.set_shadow_color("#ff2d55");
        let _ = ctx.fill_text(&format!("{:07}", player.score), w - 30.0, 50.0);
        ctx.set_shadow_blur(0.0);

        ctx.set_font("bold 10px Arial");
        let _ = ctx.fill_text(
            &format!(
                "SESSION DATA LOG | LEVEL {} | RESET IN {:.0}s",
                self.level, self.level_timer
            ),
            w - 30.0,
            70.0,
        );

        // 3. Render Messages (Neon Cyan)
        ctx.set_text_align("center");
        ctx.set_font("bold 22px Arial");
        for (i, (text, timer)) in self.messages.iter().enumerate() {
            let alpha = (timer * 2.0).min(1.0);
            ctx.set_fill_style_str(&format!("rgba(0, 255, 255, {})", alpha));
            let _ = ctx.fill_text(text, w / 2.0, 140.0 + (i as f64 * 35.0));
        }
    }

    fn render_game_over(&self, display: &Display, player: &Player) {
        let ctx = &display.game_ctx;
        let w = display.width as f64;
        let h = display.height as f64;

        ctx.set_fill_style_str("rgba(255, 45, 85, 0.3)");
        ctx.fill_rect(0.0, 0.0, w, h);

        ctx.set_text_align("center");
        ctx.set_fill_style_str("#ff2d55");
        ctx.set_font("bold 80px Arial");
        ctx.set_shadow_blur(30.0);
        ctx.set_shadow_color("#ff2d55");
        let _ = ctx.fill_text("SESSION TERMINATED", w / 2.0, h / 2.0);

        ctx.set_shadow_blur(0.0);
        ctx.set_fill_style_str("#fff");
        ctx.set_font("bold 24px monospace");
        let _ = ctx.fill_text(
            &format!("SCORE: {:07}", player.score),
            w / 2.0,
            h / 2.0 + 70.0,
        );
        let _ = ctx.fill_text("▶ PRESS ENTER TO RESTART GAME", w / 2.0, h / 2.0 + 120.0);
    }

    fn render_credits(&self, display: &Display) {
        let ctx = &display.game_ctx;
        let w = display.width as f64;
        let h = display.height as f64;

        ctx.set_fill_style_str("rgba(0, 0, 0, 0.9)");
        ctx.fill_rect(0.0, 0.0, w, h);

        ctx.set_text_align("center");
        ctx.set_fill_style_str("#00ffff");
        ctx.set_font("bold 48px Arial");
        let _ = ctx.fill_text("CREDITS", w / 2.0, 100.0);

        ctx.set_fill_style_str("#ff2d55");
        ctx.set_font("bold 20px monospace");

        let lines = [
            "EMOJI HOUSE v1.0",
            "",
            "FROST EDSON GAME CENTER 2026",
            "DEVELOPED BY",
            "FROST EDSON",
            "",
            "ART & DESIGN",
            "FROST EDSON",
            "",
            "SPECIAL THANKS",
            "ONE LONE CODER @https://www.youtube.com/watch?v=xW8skO7MFYw&t=742s",
            "",
            "INSPIRATIONS",
            "RUST WASM GAME DEV, FIRST PERSON SHOOTER GAMES, HTML CANVAS",
            "",
            "PRESS ANY KEY TO RETURN",
        ];

        for (i, line) in lines.iter().enumerate() {
            let color = if i % 3 == 0 { "#00ffff" } else { "#ffffff" };
            ctx.set_fill_style_str(color);
            let _ = ctx.fill_text(line, w / 2.0, 180.0 + (i as f64 * 30.0));
        }
    }

    fn render_pause_screen(&self, display: &Display) {
        let ctx = &display.game_ctx;
        let w = display.width as f64;
        let h = display.height as f64;

        // Dim background
        ctx.set_fill_style_str("rgba(0,0,0,0.5)");
        ctx.fill_rect(0.0, 0.0, w, h);

        ctx.set_text_align("center");
        ctx.set_shadow_blur(15.0);
        ctx.set_shadow_color("#00ffff");
        ctx.set_fill_style_str("#00ffff");
        ctx.set_font("bold 60px monospace");
        let _ = ctx.fill_text("PAUSED", w / 2.0, h / 2.0);

        ctx.set_font("20px monospace");
        ctx.set_fill_style_str("#ff2d55");
        ctx.set_shadow_color("#ff2d55");
        let _ = ctx.fill_text("▶ PRESS 'P' TO RESUME", w / 2.0, h / 2.0 + 60.0);
        ctx.set_shadow_blur(0.0);
    }

    fn render_walls(&self, display: &Display, player: &crate::player::Player) {
        let mut z_buf = self.z_buffer.borrow_mut();

        let ctx = &display.game_ctx;
        let w = display.width;
        let h = display.height;

        let state = player.state.as_ref().unwrap();
        let pos = state.position.as_ref().unwrap();
        let map = self.mapdata.as_ref().unwrap();

        let dir_x = (pos.angle as f64).cos();
        let dir_y = (pos.angle as f64).sin();
        let plane_x = -dir_y * 0.66;
        let plane_y = dir_x * 0.66;

        for x in 0..(w as u32) {
            let camera_x = 2.0 * x as f64 / w - 1.0;
            let r_dir_x = dir_x + plane_x * camera_x;
            let r_dir_y = dir_y + plane_y * camera_x;

            let mut m_x = pos.x.floor() as i32;
            let mut m_y = pos.y.floor() as i32;

            let d_dist_x = (1.0 / r_dir_x).abs();
            let d_dist_y = (1.0 / r_dir_y).abs();

            let (step_x, mut s_dist_x) = if r_dir_x < 0.0 {
                (-1, (pos.x as f64 - m_x as f64) * d_dist_x)
            } else {
                (1, (m_x as f64 + 1.0 - pos.x as f64) * d_dist_x)
            };
            let (step_y, mut s_dist_y) = if r_dir_y < 0.0 {
                (-1, (pos.y as f64 - m_y as f64) * d_dist_y)
            } else {
                (1, (m_y as f64 + 1.0 - pos.y as f64) * d_dist_y)
            };

            let mut hit = false;
            let mut side = 0;

            while !hit {
                if s_dist_x < s_dist_y {
                    s_dist_x += d_dist_x;
                    m_x += step_x;
                    side = 0;
                } else {
                    s_dist_y += d_dist_y;
                    m_y += step_y;
                    side = 1;
                }

                if m_y < 0 || (m_y as usize) >= map.len() {
                    break;
                }
                if m_x < 0 || (m_x as usize) >= map[m_y as usize].len() {
                    break;
                }
                if map[m_y as usize][m_x as usize] == 1 {
                    hit = true;
                }
            }

            let perp_dist = if side == 0 {
                s_dist_x - d_dist_x
            } else {
                s_dist_y - d_dist_y
            };

            if (x as usize) < z_buf.len() {
                z_buf[x as usize] = perp_dist;
            }

            let line_h = h / (perp_dist + 0.0001);
            let y_start = (h / 2.0) - (line_h / 2.0);

            let mut color_val = (255.0 * (1.0 - (perp_dist / 15.0).min(1.0))) as u8;
            if side == 1 {
                color_val = (color_val as f64 * 0.7) as u8;
            }

            ctx.set_fill_style_str(&format!("rgb({},{},{})", color_val, color_val, color_val));
            ctx.fill_rect(x as f64, y_start, 1.1, line_h);
        }
    }

    fn add_player(&mut self, id: i32, name: String) {
        let p = crate::player::Player::new(id, name, self.width, self.mapdata.clone().unwrap());
        self.players.push(p);
    }
}
