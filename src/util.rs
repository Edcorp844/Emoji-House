use rand::Rng;
use web_sys::CanvasRenderingContext2d;

pub(crate) struct Util {}

impl Util {
    pub fn rand(min: f64, max: f64) -> f64 {
        let mut rng = rand::rng();
        rng.random_range(min..max)
    }

    pub fn circle(ctx: &CanvasRenderingContext2d, x: f64, y: f64, radius: f64) {
        let r = if radius <= 0.0 { 1.0 } else { radius };
        ctx.begin_path();
        ctx.arc(x, y, r, 0.0, std::f64::consts::TAU)
            .expect("Failed to draw arc");
    }

    /// Draw a filled circle
    pub fn fill_circle(
        ctx: &CanvasRenderingContext2d,
        x: f64,
        y: f64,
        radius: f64,
        fill_style: &str,
    ) {
        Self::circle(ctx, x, y, radius);
        ctx.set_fill_style_str(fill_style);
        ctx.fill();
    }

    /// Synthesize and play a sound effect using Web Audio API
    pub fn play_sound(ctx_opt: &Option<web_sys::AudioContext>, freq: f32, duration: f32, type_str: &str, volume: f32) {
        let ctx = match ctx_opt {
            Some(c) => c,
            None => return,
        };

        let osc = ctx.create_oscillator().unwrap();
        let gain = ctx.create_gain().unwrap();

        osc.set_type(match type_str {
            "sine" => web_sys::OscillatorType::Sine,
            "square" => web_sys::OscillatorType::Square,
            "sawtooth" => web_sys::OscillatorType::Sawtooth,
            "triangle" => web_sys::OscillatorType::Triangle,
            _ => web_sys::OscillatorType::Sine,
        });

        let now = ctx.current_time();

        osc.frequency().set_value(freq);
        // Frequency slide for "pew" or "thud" effect
        if freq > 100.0 {
            osc.frequency().exponential_ramp_to_value_at_time(freq / 2.0, now + duration as f64).unwrap();
        }

        gain.gain().set_value(volume);
        gain.gain().exponential_ramp_to_value_at_time(0.01, now + duration as f64).unwrap();

        osc.connect_with_audio_node(&gain).unwrap();
        gain.connect_with_audio_node(&ctx.destination()).unwrap();

        osc.start().unwrap();
        osc.stop_with_when(now + duration as f64).unwrap();
    }
}
