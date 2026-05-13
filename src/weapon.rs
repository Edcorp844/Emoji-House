use web_sys::HtmlImageElement;

use crate::bullet::Bullet;
use crate::display::Display;

pub struct Weapon {
    pub frame: i32,
    pub is_firing: bool,
    pub fire_timer: f32, // New: controls how long the flash lasts
    pub bob_timer: f32,
    pub sprite: HtmlImageElement,
    pub impacts: Vec<Bullet>,
    pub tracers: Vec<crate::tracer::Tracer>,
}

impl Weapon {
    pub fn new() -> Self {
        let img = HtmlImageElement::new().unwrap();
        img.set_src("assets/weapon.png");

        Self {
            frame: 0,
            is_firing: false,
            fire_timer: 0.0,
            bob_timer: 0.0,
            sprite: img,
            impacts: Vec::new(),
            tracers: Vec::new(),
        }
    }

    pub fn update(&mut self, is_moving: bool) {
        // Handle fire timer - this stops the constant glowing
        if self.fire_timer > 0.0 {
            self.fire_timer -= 0.2; // Adjust for flash speed
            if self.fire_timer <= 0.0 {
                self.is_firing = false;
            }
        }

        // Clean up old impact effects
        self.impacts.retain_mut(|b| {
            b.life -= 0.1;
            b.life > 0.0
        });

        self.tracers.retain_mut(|t| {
            t.life -= 0.2;
            t.life > 0.0
        });

        if is_moving {
            self.bob_timer += 0.15;
        } else {
            self.bob_timer *= 0.85;
        }
    }

    pub(crate) fn shoot(&mut self) {
        self.is_firing = true;
        self.fire_timer = 1.0; // Reset the timer every shot
    }

    pub(crate) fn draw_ui(&self, display: &Display) {
        self.draw_weapon(display);

        // Draw hit sparks on the walls
        let ctx = &display.game_ctx;
        for impact in &self.impacts {
            impact.draw(ctx);
        }

        for tracer in &self.tracers {
            tracer.draw(ctx);
        }

        self.draw_crosshair(display);
    }

    fn draw_crosshair(&self, display: &Display) {
        let ctx = &display.game_ctx;
        let cx = display.width / 2.0 - 30.0;

        // Offset down to match enemy torso perspective
        let vertical_offset = 20.0;
        let cy = (display.height / 2.0) + vertical_offset;

        let size = 12.0;
        let gap = 4.0;

        ctx.save();
        ctx.set_shadow_blur(5.0);
        ctx.set_shadow_color("#00ff00");
        ctx.set_stroke_style_str("#00ff00");
        ctx.set_line_width(2.5);

        ctx.begin_path();
        // Top
        ctx.move_to(cx, cy - gap);
        ctx.line_to(cx, cy - gap - (size * 0.7));
        // Bottom
        ctx.move_to(cx, cy + gap);
        ctx.line_to(cx, cy + gap + size);
        // Left
        ctx.move_to(cx - gap, cy);
        ctx.line_to(cx - gap - size, cy);
        // Right
        ctx.move_to(cx + gap, cy);
        ctx.line_to(cx + gap + size, cy);
        ctx.stroke();

        // Kill-dot
        ctx.set_fill_style_str("#ff3300");
        ctx.fill_rect(cx - 1.0, cy - 1.0, 2.0, 2.0);
        ctx.restore();
    }
    pub(crate) fn draw_weapon(&self, display: &Display) {
        if !self.sprite.complete() {
            return;
        }

        let ctx = &display.game_ctx;
        let w = display.width;
        let h = display.height;

        let bob_x = (self.bob_timer.cos() * 6.0) as f64;
        let bob_y = (self.bob_timer.sin().abs() * 8.0) as f64;
        let tilt = (self.bob_timer.cos() * 0.02) as f64;
        let recoil = if self.is_firing { -45.0 } else { 0.0 };

        let img_w = 580.0;
        let img_h = 380.0;

        let base_x = (w / 2.0) - (img_w / 2.0) + bob_x + 120.0;
        let base_y = h - img_h + 100.0 + bob_y + recoil;

        ctx.save();

        let pivot_x = base_x + (img_w / 2.0);
        let pivot_y = base_y + img_h;

        ctx.translate(pivot_x, pivot_y).unwrap();
        ctx.rotate(tilt).unwrap();
        ctx.translate(-pivot_x, -pivot_y).unwrap();

        ctx.draw_image_with_html_image_element_and_dw_and_dh(
            &self.sprite,
            base_x,
            base_y,
            img_w,
            img_h,
        )
        .expect("Failed to draw image");

        if self.is_firing {
            let barrel_tip_offset_x = 125.0;
            let barrel_tip_offset_y = 80.0;
            self.draw_muzzle_flash(
                ctx,
                base_x + barrel_tip_offset_x,
                base_y + barrel_tip_offset_y,
            );
        }

        ctx.restore();
    }

    fn draw_muzzle_flash(&self, ctx: &web_sys::CanvasRenderingContext2d, x: f64, y: f64) {
        ctx.save();
        ctx.set_global_composite_operation("lighter").unwrap();

        // Vary flash size based on timer for a flickering effect
        let size = 45.0 * (self.fire_timer as f64);

        let grad = ctx.create_radial_gradient(x, y, 2.0, x, y, size).unwrap();
        grad.add_color_stop(0.0, "#ffffaa").unwrap();
        grad.add_color_stop(0.4, "#ffaa00").unwrap();
        grad.add_color_stop(1.0, "transparent").unwrap();

        ctx.set_fill_style_canvas_gradient(&grad);
        ctx.begin_path();
        ctx.arc(x, y, size, 0.0, 6.28).unwrap();
        ctx.fill();

        ctx.restore();
    }
}
