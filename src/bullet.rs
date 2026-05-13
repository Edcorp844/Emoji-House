pub struct Bullet {
    pub x: f64,
    pub y: f64,
    pub life: f32, // Countdown for the spark effect
}

impl Bullet {
    pub fn draw(&self, ctx: &web_sys::CanvasRenderingContext2d) {
        ctx.save();
        ctx.set_fill_style_str("#ffff00");
        ctx.set_global_alpha((self.life as f64).min(1.0));
        ctx.begin_path();
        ctx.arc(self.x, self.y, 3.0, 0.0, 6.28).unwrap();
        ctx.fill();
        ctx.restore();
    }
}
