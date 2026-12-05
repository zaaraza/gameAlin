mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
    pub spotted_count: i32,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    magnet_pos: Vec2,
    patrol_to_p2: bool,
    spotted: bool,
    spotted_count: i32,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32, spotted_count: i32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(192.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            magnet_pos: Vec2::new(112.0, 104.0),
            patrol_to_p2: true,
            spotted: false,
            spotted_count,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_spotted_count(&self) -> i32 {
        self.spotted_count
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 { input.y -= 1.0; }
        if self.input_mask & BTN_DOWN != 0 { input.y += 1.0; }
        if self.input_mask & BTN_LEFT != 0 { input.x -= 1.0; }
        if self.input_mask & BTN_RIGHT != 0 { input.x += 1.0; }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        // MODIFIKASI VEKTOR: Medan Magnet di (112, 104) menarik pemain dalam radius 56 px
        let to_magnet = self.magnet_pos.sub(self.player_pos);
        let dist = to_magnet.norm();
        if dist > 4.0 && dist < 56.0 {
            let pull = to_magnet.normalize().scale(0.75);
            self.player_vel = self.player_vel.add(pull);
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;

        // MODIFIKASI VEKTOR: Patroli bolak-balik antara P1(192, 96) dan P2(112, 96)
        let p1 = Vec2::new(192.0, 96.0);
        let p2 = Vec2::new(112.0, 96.0);
        let target = if self.patrol_to_p2 { p2 } else { p1 };
        let to_target = target.sub(self.trainer_pos);

        if to_target.norm() < 1.5 {
            self.patrol_to_p2 = !self.patrol_to_p2;
        } else {
            self.trainer_dir = to_target.normalize();
            self.trainer_pos = self.trainer_pos.add(self.trainer_dir.scale(0.7));
        }

        let now_spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );

        if now_spotted && !self.spotted {
            self.spotted_count += 1;
        }
        self.spotted = now_spotted;
        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        self.is_solid(x + 2.0, y + 2.0)
            || self.is_solid(x + 13.9, y + 2.0)
            || self.is_solid(x + 2.0, y + 13.9)
            || self.is_solid(x + 13.9, y + 13.9)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
            }
        }

        // Zona jangkauan medan magnet (ungu muda) & inti magnet (ungu tua)
        let (mx, my) = (self.magnet_pos.x as i32, self.magnet_pos.y as i32);
        self.draw_rect(mx - 36, my - 36, 88, 88, [195, 165, 245, 255]);
        self.draw_rect(mx + 2, my + 2, 12, 12, [130, 50, 210, 255]);

        // Visualisasi titik-titik kerucut pandang (FOV) Trainer berbasis dot product
        for y in (16..144).step_by(8) {
            for x in (16..224).step_by(8) {
                let sample = Vec2::new(x as f32, y as f32);
                if trainer_can_see(self.trainer_pos, self.trainer_dir, sample, 72.0, 60.0) {
                    let color = if self.spotted {
                        [255, 110, 110, 255]
                    } else {
                        [255, 240, 130, 255]
                    };
                    self.draw_rect(x + 6, y + 6, 3, 3, color);
                }
            }
        }

        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);

        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }

        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
    }
}