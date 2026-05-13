use web_sys::CanvasRenderingContext2d;

pub struct Tracer {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub life: f32,
}

impl Tracer {
    pub fn new(sx: f64, sy: f64, ex: f64, ey: f64) -> Self {
        Self {
            start_x: sx,
            start_y: sy,
            end_x: ex,
            end_y: ey,
            life: 1.0,
        }
    }

    pub fn draw(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();
        ctx.set_global_composite_operation("lighter").unwrap();
        
        // Glowing Beam
        let alpha = self.life as f64;
        ctx.set_stroke_style_str(&format!("rgba(255, 200, 50, {})", alpha * 0.8));
        ctx.set_line_width(2.0 * alpha);
        ctx.set_shadow_blur(10.0 * alpha);
        ctx.set_shadow_color("#ffaa00");

        ctx.begin_path();
        ctx.move_to(self.start_x, self.start_y);
        ctx.line_to(self.end_x, self.end_y);
        ctx.stroke();

        // Core White Beam
        ctx.set_stroke_style_str(&format!("rgba(255, 255, 255, {})", alpha));
        ctx.set_line_width(1.0 * alpha);
        ctx.set_shadow_blur(0.0);
        ctx.begin_path();
        ctx.move_to(self.start_x, self.start_y);
        ctx.line_to(self.end_x, self.end_y);
        ctx.stroke();

        ctx.restore();
    }
}
