use crate::weapon::Weapon;

#[derive(Clone)]
/// Represents the physical location and orientation of an entity in the 2D grid.
pub struct PlayerPosition {
    /// X coordinate in grid units.
    pub x: f32,
    /// Y coordinate in grid units.
    pub y: f32,
    /// Rotation in radians.
    pub angle: f32,
}

impl PlayerPosition {
    pub fn new(x: f32, y: f32, angle: f32) -> PlayerPosition {
        PlayerPosition { x, y, angle }
    }

    pub fn update(&mut self, x: f32, y: f32, angle: f32) {
        self.x = x;
        self.y = y;
        self.angle = angle;
    }
}

/// Tracks the internal rendering state and camera parameters of a player.
pub(crate) struct PlayerState {
    pub(crate) position: Option<PlayerPosition>,
    pub(crate) fieild_of_view: f32,
    pub(crate) ray_angle: f32,
}

impl PlayerState {
    pub(crate) fn new(screen_width: u32, map_data: &Option<Vec<Vec<u8>>>) -> PlayerState {
        let rows = 16;
        let cols = 16;

        let mut random_x: f32 = 0.0;
        let mut random_y: f32 = 0.0;
        let mut valid_spawn = false;

        // 1. Validation Loop: Keep picking coordinates until we find a '0'
        while !valid_spawn {
            // Generate coordinates within grid bounds
            let tx = (js_sys::Math::random() * (cols as f64 - 2.0) + 1.0).floor();
            let ty = (js_sys::Math::random() * (rows as f64 - 2.0) + 1.0).floor();

            // Check the map data for collision
            if let Some(map) = map_data {
                if let Some(row) = map.get(ty as usize) {
                    if let Some(&tile) = row.get(tx as usize) {
                        if tile == 0 {
                            // Found an empty space! Add 0.5 to center the player in the tile
                            random_x = (tx + 0.5) as f32;
                            random_y = (ty + 0.5) as f32;
                            valid_spawn = true;
                        }
                    }
                }
            } else {
                // Fallback if map_data is missing
                random_x = 8.0;
                random_y = 8.0;
                valid_spawn = true;
            }
        }

        let random_angle = (js_sys::Math::random() * std::f64::consts::PI * 2.0) as f32;
        let position = Some(PlayerPosition::new(random_x, random_y, random_angle));

        let fieild_of_view = std::f32::consts::PI / 4.0;
        let ray_angle = (random_angle - fieild_of_view / 2.0)
            + (random_x / screen_width as f32) * fieild_of_view;

        PlayerState {
            position,
            fieild_of_view,
            ray_angle,
        }
    }
}

pub(crate) struct Player {
    pub(crate) id: i32,
    pub(crate) name: String,
    pub(crate) score: u32,
    pub(crate) health: i32,
    pub(crate) max_health: i32,
    pub(crate) is_dead: bool,
    pub(crate) vel_x: f32,
    pub(crate) vel_y: f32,
    pub(crate) vel_angle: f32,
    pub(crate) weapon: Weapon,
    pub(crate) state: Option<PlayerState>,
}

impl Player {
    pub(crate) fn new(id: i32, name: String, screen_width: u32, map_data: Vec<Vec<u8>>) -> Player {
        let state = Some(PlayerState::new(screen_width, &Some(map_data)));
        let weapon = Weapon::new();
        Player {
            id,
            name,
            score: 0,
            health: 100,
            max_health: 100,
            is_dead: false,
            vel_x: 0.0,
            vel_y: 0.0,
            vel_angle: 0.0,
            weapon,
            state,
        }
    }
}
