use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, window};

use crate::util::Util;

/// Manages the HTML5 Canvas layers used for rendering the game.
/// Supports a layered approach with static background and dynamic foreground.
pub(crate) struct Display {
    /// Context for static elements like the sky and floor.
    pub(crate) bg_ctx: CanvasRenderingContext2d,
    /// Context for dynamic elements like walls, enemies, and HUD.
    pub(crate) game_ctx: CanvasRenderingContext2d,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Display {
    pub fn new(width: f64, height: f64, parent_selector: String) -> Self {
        let window = window();
        let document = window.ok_or("no window").unwrap().document();

        let parent_el = document
            .clone()
            .ok_or("no document")
            .unwrap()
            .query_selector(&parent_selector)
            .unwrap()
            .ok_or("parent selector not found");

        // Create a container to hold our absolute-positioned layers
        let container = document
            .clone()
            .unwrap()
            .create_element("div")
            .unwrap()
            .dyn_into::<web_sys::HtmlElement>()
            .unwrap();
        container
            .style()
            .set_property("position", "relative")
            .unwrap();
        container
            .style()
            .set_property("width", &format!("{}px", width))
            .unwrap();
        container
            .style()
            .set_property("height", &format!("{}px", height))
            .unwrap();
        parent_el.unwrap().append_child(&container).unwrap();

        // Helper to spawn a layer and set styles via Rust
        let create_layer = |z_index: &str| -> CanvasRenderingContext2d {
            let canvas = document
                .clone()
                .unwrap()
                .create_element("canvas")
                .unwrap()
                .dyn_into::<HtmlCanvasElement>()
                .unwrap();
            canvas.set_width(width as u32);
            canvas.set_height(height as u32);

            let style = canvas.style();
            style.set_property("position", "absolute").unwrap();
            style.set_property("top", "0").unwrap();
            style.set_property("left", "0").unwrap();
            style.set_property("z-index", z_index).unwrap();

            container.append_child(&canvas).unwrap();

            canvas
                .get_context("2d")
                .unwrap()
                .unwrap()
                .dyn_into::<CanvasRenderingContext2d>()
                .unwrap()
        };

        let bg_ctx = create_layer("1");
        let game_ctx = create_layer("2");

        Self {
            bg_ctx,
            game_ctx,
            width,
            height,
        }
    }

    /// Call this ONCE at start or on RESIZE
    pub fn draw_static_background(&self) {
        let ctx = &self.bg_ctx;
        let w = self.width;
        let h = self.height;
        let half_h = h / 2.0;

        // 1. Draw Sky
        ctx.set_fill_style_str("#050510"); // Darker for better contrast
        ctx.fill_rect(0.0, 0.0, w, half_h);

        // Stars
        for _ in 0..300 {
            let x = Util::rand(0.0, w);
            let y = Util::rand(0.0, half_h);
            let r = Util::rand(0.2, 1.0);
            let a = Util::rand(0.1, 0.5);
            Util::fill_circle(ctx, x, y, r, &format!("rgba(255, 255, 255, {})", a));
        }

        // 2. Draw Solid Floor Base
        ctx.set_fill_style_str("#0a0a1a");
        ctx.fill_rect(0.0, half_h, w, half_h);

        // 4. Horizon Glow (Adds atmosphere)
        let gradient = ctx.create_linear_gradient(0.0, half_h, 0.0, half_h + 40.0);
        gradient
            .add_color_stop(0.0, "rgba(78, 204, 163, 0.5)")
            .unwrap(); // Minty glow
        gradient.add_color_stop(1.0, "rgba(0, 0, 0, 0)").unwrap();

        ctx.set_fill_style_canvas_gradient(&gradient);
        ctx.fill_rect(0.0, half_h, w, 40.0);
    }
}
