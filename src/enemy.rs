use crate::{
    display::Display,
    game::{Game, GameState},
    player::Player,
};
use std::f32::consts::PI;

#[derive(PartialEq, Clone, Copy)]
pub enum EnemyState {
    Idle,
    Chasing,
    Attacking,
}

pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub emoji: String,
    pub health: i32,
    pub active: bool,
    pub radius: f32,
    pub speed: f32,
    pub detection_range: f32,
    pub state: EnemyState,
    pub hit_timer: f32,
    pub attack_timer: f32,
    pub wander_timer: f32,
    pub wander_angle: f32,
}

impl Enemy {
    pub fn new(emoji: String, map_data: &Option<Vec<Vec<u8>>>, player_pos: (f32, f32)) -> Self {
        let map = map_data
            .as_ref()
            .expect("Map data must be initialized before spawning enemies");
        let height = map.len() as f32;

        let mut x;
        let mut y;

        // Random spawn logic: Find an empty tile (0) AND ensure distance from player
        loop {
            y = (rand::random::<f32>() * height) as i32 as f32;
            let row = &map[y as usize];
            let width = row.len() as f32;
            x = (rand::random::<f32>() * width) as i32 as f32;

            if row[x as usize] == 0 {
                let dx = x + 0.5 - player_pos.0;
                let dy = y + 0.5 - player_pos.1;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > 5.0 {
                    break;
                }
            }
        }

        Self {
            x: x + 0.5, // Center in tile
            y: y + 0.5,
            emoji,
            health: 100,
            active: true,
            radius: 0.4,
            speed: 0.025,         // Smooth movement speed
            detection_range: 8.0, // Distance to start chasing
            state: EnemyState::Idle,
            hit_timer: 0.0,
            attack_timer: 0.0,
            wander_timer: 0.0,
            wander_angle: rand::random::<f32>() * PI * 2.0,
        }
    }
}

impl Game {
    /// Renders all active enemies as 3D billboards with depth-testing (Z-Buffer)
    pub(crate) fn render_enemies(&self, display: &Display, player: &Player) {
        let ctx = &display.game_ctx;
        let state = player.state.as_ref().unwrap();
        let pos = state.position.as_ref().unwrap();
        let z_buf = self.z_buffer.borrow();

        // 1. Sort enemies by distance (Far to Near) to handle depth overlapping correctly
        let mut sorted_enemies: Vec<_> = self.enemies.iter().filter(|e| e.active).collect();
        sorted_enemies.sort_by(|a, b| {
            let dist_a = (pos.x - a.x).powi(2) + (pos.y - a.y).powi(2);
            let dist_b = (pos.x - b.x).powi(2) + (pos.y - b.y).powi(2);
            dist_b
                .partial_cmp(&dist_a)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        for enemy in sorted_enemies {
            // Relative position to player
            let sprite_x = enemy.x as f64 - pos.x as f64;
            let sprite_y = enemy.y as f64 - pos.y as f64;

            // Perspective Transformation Matrix
            let p_angle = pos.angle as f64;
            let dir_x = p_angle.cos();
            let dir_y = p_angle.sin();

            // Camera plane (FOV)
            let plane_x = -dir_y * 0.66;
            let plane_y = dir_x * 0.66;

            let inv_det = 1.0 / (plane_x * dir_y - dir_x * plane_y);
            let transform_x = inv_det * (dir_y * sprite_x - dir_x * sprite_y);
            let transform_y = inv_det * (-plane_y * sprite_x + plane_x * sprite_y);

            // Skip if behind camera
            if transform_y <= 0.1 {
                continue;
            }

            // Screen projection
            let sprite_screen_x =
                ((display.width / 2.0) * (1.0 + transform_x / transform_y)) as i32;
            let sprite_height = (display.height / transform_y).abs() as i32;
            let sprite_width = sprite_height;

            // --- Z-BUFFER CHECK ---
            // Only render if the enemy is closer than the wall at this screen column
            let check_x = sprite_screen_x.clamp(0, (display.width - 1.0) as i32) as usize;
            if transform_y > (z_buf[check_x] + 0.05) {
                continue;
            }

            // --- DRAW EMOJI ---
            ctx.set_font(&format!("{}px serif", sprite_height));
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");

            // Drop Shadow for depth
            ctx.set_fill_style_str("rgba(0,0,0,0.4)");
            let _ = ctx.fill_text(
                &enemy.emoji,
                sprite_screen_x as f64 + 2.0,
                display.height / 2.0 + 2.0,
            );

            // Emoji Body
            ctx.save();
            let mut shake_x = 0.0;
            let mut shake_y = 0.0;
            let scale; //= 1.0;

            if enemy.hit_timer > 0.0 {
                // High-intensity glitch shake
                shake_x = (js_sys::Math::random() * 20.0 - 10.0) * enemy.hit_timer as f64;
                shake_y = (js_sys::Math::random() * 20.0 - 10.0) * enemy.hit_timer as f64;
                scale = 1.0 + (0.2 * enemy.hit_timer as f64);

                // 1. Cyan Glitch Ghost
                ctx.set_fill_style_str("rgba(0, 255, 255, 0.5)");
                let _ = ctx.fill_text(
                    &enemy.emoji,
                    sprite_screen_x as f64 + shake_x * 1.5,
                    display.height / 2.0 + shake_y * 1.5,
                );

                // 2. Hit Marker Icon
                ctx.set_font(&format!("{}px serif", (sprite_height as f64 * 0.5) as i32));
                let _ = ctx.fill_text(
                    "💢",
                    sprite_screen_x as f64 + shake_x,
                    display.height / 2.0 - (sprite_height as f64 * 0.4) + shake_y,
                );
                ctx.set_font(&format!(
                    "{}px serif",
                    (sprite_height as f64 * scale) as i32
                ));
            }

            ctx.set_fill_style_str("white");
            let _ = ctx.fill_text(
                &enemy.emoji,
                sprite_screen_x as f64 + shake_x,
                display.height / 2.0 + shake_y,
            );
            ctx.restore();

            // --- DRAW HEALTH BAR ---
            if enemy.health < 100 && enemy.health > 0 {
                let bar_width = sprite_width as f64 * 0.6;
                let bar_height = (sprite_height as f64 * 0.05).clamp(3.0, 8.0);

                // Position above head
                let bar_y = (display.height / 2.0) - (sprite_height as f64 * 0.55);
                let bar_x = sprite_screen_x as f64 - (bar_width / 2.0);

                // Background Segments
                let segments = 5;
                let seg_w = (bar_width / segments as f64) - 2.0;
                let health_pct = enemy.health as f32 / 100.0;

                for i in 0..segments {
                    let seg_x = bar_x + (i as f64 * (seg_w + 2.0));
                    if (i as f32 / segments as f32) < health_pct {
                        ctx.set_fill_style_str("#ff2d55");
                        ctx.set_shadow_blur(10.0);
                        ctx.set_shadow_color("#ff2d55");
                    } else {
                        ctx.set_fill_style_str("rgba(255, 45, 85, 0.15)");
                        ctx.set_shadow_blur(0.0);
                    }
                    ctx.fill_rect(seg_x, bar_y, seg_w, bar_height);
                }
                ctx.set_shadow_blur(0.0);

                // Tag
                ctx.set_fill_style_str("#00ffff");
                ctx.set_font(&format!("bold {}px monospace", (sprite_height / 8).max(8)));
                let _ = ctx.fill_text("TARGET", sprite_screen_x as f64, bar_y - (bar_height * 2.0));
            }
        }
    }

    /// Handles Enemy AI: Chasing the player with sliding wall collision
    pub(crate) fn update_enemies(&mut self, player_id: i32) {
        let (px, py, is_player_dead) =
            if let Some(player) = self.players.iter().find(|p| p.id == player_id) {
                match player.state.as_ref().and_then(|s| s.position.as_ref()) {
                    Some(pos) => (pos.x, pos.y, player.is_dead),
                    None => return,
                }
            } else {
                return;
            };

        let map = self.mapdata.clone().unwrap();
        let mut pending_messages = Vec::new();

        // 1. First Pass: Update timers and states
        for enemy in self.enemies.iter_mut().filter(|e| e.active) {
            if enemy.hit_timer > 0.0 {
                enemy.hit_timer -= 0.1;
            }
            if enemy.attack_timer > 0.0 {
                enemy.attack_timer -= 0.05;
            }

            let dx = px - enemy.x;
            let dy = py - enemy.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if is_player_dead {
                enemy.state = EnemyState::Idle;
            } else if dist < 0.7 {
                enemy.state = EnemyState::Attacking;
            } else if dist < enemy.detection_range {
                enemy.state = EnemyState::Chasing;
            } else {
                enemy.state = EnemyState::Idle;
            }
        }

        // 2. Second Pass: Movement and Physics
        let enemy_count = self.enemies.len();
        for i in 0..enemy_count {
            if !self.enemies[i].active {
                continue;
            }

            let mut move_x = 0.0;
            let mut move_y = 0.0;

            let (ex, ey, state) = {
                let e = &self.enemies[i];
                (e.x, e.y, e.state)
            };

            // AI Movement Logic
            match state {
                EnemyState::Chasing | EnemyState::Attacking => {
                    let dx = px - ex;
                    let dy = py - ey;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 0.5 {
                        move_x += (dx / dist) * self.enemies[i].speed;
                        move_y += (dy / dist) * self.enemies[i].speed;
                        self.enemies[i].emoji = "😡".to_string();
                    }

                    // Attack logic
                    if state == EnemyState::Attacking && self.enemies[i].attack_timer <= 0.0 {
                        let mut hit_occurred = false;
                        if let Some(player) = self.players.iter_mut().find(|p| p.id == player_id) {
                            player.health -= 10;
                            if player.health <= 0 {
                                player.health = 0;
                                player.is_dead = true;
                                self.state = GameState::GameOver;
                            }
                            hit_occurred = true;
                        }

                        if hit_occurred {
                            self.enemies[i].attack_timer = 1.0;
                            crate::util::Util::play_sound(
                                &self.audio_ctx,
                                150.0,
                                0.2,
                                "square",
                                0.3,
                            ); // Player hit sound
                            pending_messages.push(("OUCH! -10 HP".to_string(), 1.0));
                        }
                    }
                }
                EnemyState::Idle => {
                    self.enemies[i].emoji = "👻".to_string();
                    self.enemies[i].wander_timer -= 0.01;
                    if self.enemies[i].wander_timer <= 0.0 {
                        self.enemies[i].wander_timer = 2.0 + rand::random::<f32>() * 3.0;
                        self.enemies[i].wander_angle = rand::random::<f32>() * PI * 2.0;
                    }
                    move_x += self.enemies[i].wander_angle.cos() * (self.enemies[i].speed * 0.5);
                    move_y += self.enemies[i].wander_angle.sin() * (self.enemies[i].speed * 0.5);
                }
            }

            // Separation Physics: Push away from other enemies
            let mut sep_x = 0.0;
            let mut sep_y = 0.0;
            for j in 0..enemy_count {
                if i == j || !self.enemies[j].active {
                    continue;
                }
                let dx = ex - self.enemies[j].x;
                let dy = ey - self.enemies[j].y;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq < 0.5 {
                    let dist = dist_sq.sqrt().max(0.01);
                    sep_x += (dx / dist) * 0.01;
                    sep_y += (dy / dist) * 0.01;
                }
            }
            move_x += sep_x;
            move_y += sep_y;

            // Apply movement with wall collision
            let next_x = ex + move_x;
            if map[ey.floor() as usize][next_x.floor() as usize] == 0 {
                self.enemies[i].x = next_x;
            }
            let next_y = ey + move_y;
            if map[next_y.floor() as usize][self.enemies[i].x.floor() as usize] == 0 {
                self.enemies[i].y = next_y;
            }
        }

        for (text, timer) in pending_messages {
            self.add_message(text, timer);
        }
    }
}
