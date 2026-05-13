use crate::game::Game;
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub(crate) struct Minimap {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) scale: f64,
    pub(crate) color: String,
    pub(crate) stroke_color: String,
    pub(crate) map_data: Option<Vec<Vec<u8>>>,
}

impl Game {
    /// Renders the radar minimap to the screen.
    ///
    /// This function draws the radar background, grid lines, player position,
    /// and enemy markers relative to the player's view.
    ///
    /// # Logic
    /// 1. **Clear**: Fills the radar area with a semi-transparent dark background.
    /// 2. **Grid**: Draws concentric circles for spatial reference.
    /// 3. **Sweep**: Draws a rotating line to simulate radar sweeping.
    /// 4. **Map**: Renders floor tiles as semi-transparent green squares.
    /// 5. **Enemies**: Renders enemy blips as glowing cyan dots.
    /// 6. **Player**: Renders a white triangle at the center representing the player.
    /// 7. **Border**: Draws the final radar frame.
    ///
    /// # Position
    /// The radar is positioned in the bottom-right corner of the screen.
    /// It uses the `game_ctx` for rendering.
    pub(crate) fn render_minimap(&self) {
        let player_id = 1;
        let display = match self.display.as_ref() {
            Some(d) => d,
            None => return,
        };

        let ctx = &display.game_ctx;
        let map = match self.mapdata.as_ref() {
            Some(m) => m,
            None => return,
        };

        let player = match self.players.iter().find(|p| p.id == player_id) {
            Some(p) => p,
            None => return,
        };

        let pos = match player.state.as_ref().and_then(|s| s.position.as_ref()) {
            Some(p) => p,
            None => return,
        };

        // Radar Config
        let size = 150.0;
        let margin = 30.0;
        let radar_x = display.width as f64 - size - margin;
        let radar_y = display.height as f64 - size - margin;
        let center_x = radar_x + size / 2.0;
        let center_y = radar_y + size / 2.0;
        let radius = size / 2.0;

        // 1. Radar Background (Circular)
        ctx.set_fill_style_str("rgba(0, 5, 5, 0.8)");
        ctx.begin_path();
        ctx.arc(center_x, center_y, radius, 0.0, std::f64::consts::PI * 2.0)
            .unwrap();
        ctx.fill();

        // 2. Radar Grid (Concentric Circles)
        ctx.set_stroke_style_str("rgba(255, 45, 85, 0.2)");
        ctx.set_line_width(1.0);
        for i in 1..4 {
            ctx.begin_path();
            ctx.arc(
                center_x,
                center_y,
                radius * (i as f64 / 3.0),
                0.0,
                std::f64::consts::PI * 2.0,
            )
            .unwrap();
            ctx.stroke();
        }

        // Crosshairs
        ctx.begin_path();
        ctx.move_to(center_x - radius, center_y);
        ctx.line_to(center_x + radius, center_y);
        ctx.move_to(center_x, center_y - radius);
        ctx.line_to(center_x, center_y + radius);
        ctx.stroke();

        // 3. Radar Sweep Line
        ctx.set_stroke_style_str("rgba(255, 45, 85, 0.6)");
        ctx.set_line_width(2.0);
        ctx.begin_path();
        ctx.move_to(center_x, center_y);
        ctx.line_to(
            center_x + (self.radar_angle as f64).cos() * radius,
            center_y + (self.radar_angle as f64).sin() * radius,
        );
        ctx.stroke();

        // 3.5 Subtle Radar Glow (Radial)
        let gradient = ctx
            .create_radial_gradient(center_x, center_y, 0.0, center_x, center_y, radius)
            .unwrap();
        gradient
            .add_color_stop(0.0, "rgba(255, 45, 85, 0.1)")
            .unwrap();
        gradient
            .add_color_stop(1.0, "rgba(255, 45, 85, 0.0)")
            .unwrap();
        ctx.set_fill_style_canvas_gradient(&gradient);
        ctx.begin_path();
        ctx.arc(center_x, center_y, radius, 0.0, std::f64::consts::PI * 2.0)
            .unwrap();
        ctx.fill();

        // 4. Render Map Tiles (Relative to player)
        let scale = radius / 8.0; // 8 tiles visible from center
        ctx.set_fill_style_str("rgba(255, 45, 85, 0.3)");

        for y in 0..map.len() {
            for x in 0..map[y].len() {
                if map[y][x] == 1 {
                    let rel_x = x as f64 + 0.5 - pos.x as f64;
                    let rel_y = y as f64 + 0.5 - pos.y as f64;

                    let draw_x = center_x + rel_x * scale;
                    let draw_y = center_y + rel_y * scale;

                    // Only draw if inside the radar circle
                    let dist_sq = (draw_x - center_x).powi(2) + (draw_y - center_y).powi(2);
                    if dist_sq < radius.powi(2) {
                        ctx.fill_rect(draw_x - scale / 2.0, draw_y - scale / 2.0, scale, scale);
                    }
                }
            }
        }

        // 5. Render Enemies (Glowing Blips)
        ctx.set_shadow_blur(10.0);
        ctx.set_shadow_color("#00ffff");
        ctx.set_fill_style_str("#00ffff");
        for enemy in self.enemies.iter().filter(|e| e.active) {
            let rel_x = enemy.x as f64 - pos.x as f64;
            let rel_y = enemy.y as f64 - pos.y as f64;

            let draw_x = center_x + rel_x * scale;
            let draw_y = center_y + rel_y * scale;

            let dist_sq = (draw_x - center_x).powi(2) + (draw_y - center_y).powi(2);
            if dist_sq < radius.powi(2) {
                ctx.begin_path();
                ctx.arc(draw_x, draw_y, 3.0, 0.0, std::f64::consts::PI * 2.0)
                    .unwrap();
                ctx.fill();
            }
        }

        // 6. Player Marker (Center Arrow)
        ctx.set_shadow_blur(15.0);
        ctx.set_shadow_color("#ffffff");
        ctx.set_fill_style_str("#ffffff");
        ctx.save();
        ctx.translate(center_x, center_y).unwrap();
        ctx.rotate(pos.angle as f64).unwrap();

        ctx.begin_path();
        ctx.move_to(8.0, 0.0);
        ctx.line_to(-6.0, -5.0);
        ctx.line_to(-6.0, 5.0);
        ctx.close_path();
        ctx.fill();
        ctx.restore();

        // 7. Radar Outer Ring
        ctx.set_shadow_blur(0.0);
        ctx.set_stroke_style_str("#ff2d55");
        ctx.set_line_width(3.0);
        ctx.begin_path();
        ctx.arc(center_x, center_y, radius, 0.0, std::f64::consts::PI * 2.0)
            .unwrap();
        ctx.stroke();
    }
}
