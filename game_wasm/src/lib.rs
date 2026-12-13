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

// 0 = Rumput, 1 = Dinding Bata (Slide), 2 = Lantai Es, 3 = Wind Zone, 4 = Bumper Pemantul (Refleksi)
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 0, 0, 0, 4, 4, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 0, 1],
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
    player_dir: Vec2,
    bounce_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    patrol_to_p2: bool,
    magnet_pos: Vec2,
    spotted: bool,
    spotted_count: i32,
    tick: u32,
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
            player_dir: Vec2::new(0.0, 1.0),
            bounce_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(192.0, 128.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            patrol_to_p2: true,
            magnet_pos: Vec2::new(48.0, 104.0),
            spotted: false,
            spotted_count,
            tick: 0,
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
        self.tick = self.tick.wrapping_add(1);

        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        if input.norm() > 0.0 {
            self.player_dir = input.normalize();
        }

        // Gerak dasar & Lantai Es (Tile 2)
        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        // OPSI 1: Wind Zone (Tile 3) — dorongan angin ke kiri
        if tile == 3 {
            let wind_force = Vec2::new(-0.55, 0.0);
            self.player_vel = self.player_vel.add(wind_force);
        }

        // OPSI 3: Medan Magnet di (48, 104)
        let to_magnet = self.magnet_pos.sub(self.player_pos);
        let dist = to_magnet.norm();
        if dist > 4.0 && dist < 44.0 {
            let pull = to_magnet.normalize().scale(0.65);
            self.player_vel = self.player_vel.add(pull);
        }

        // OPSI 4: Impuls pantulan dari Bumper (Tile 4)
        self.player_vel = self.player_vel.add(self.bounce_vel);
        self.bounce_vel = self.bounce_vel.scale(0.85);
        if self.bounce_vel.norm() < 0.05 {
            self.bounce_vel = Vec2::new(0.0, 0.0);
        }

        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_bumper(next.x, self.player_pos.y) {
            let n = Vec2::new(1.0, 0.0);
            let reflected = self.player_vel.sub(self.player_vel.project_onto(n).scale(2.0));
            self.bounce_vel = reflected.scale(2.2);
            next.x = self.player_pos.x;
        } else if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        if self.hits_bumper(next.x, next.y) {
            let n = Vec2::new(0.0, 1.0);
            let reflected = self.player_vel.sub(self.player_vel.project_onto(n).scale(2.0));
            self.bounce_vel = reflected.scale(2.2);
            next.y = self.player_pos.y;
        } else if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        // OPSI 2: NPC Trainer Patroli
        let p1 = Vec2::new(192.0, 128.0);
        let p2 = Vec2::new(112.0, 128.0);
        let target = if self.patrol_to_p2 { p2 } else { p1 };
        let to_target = target.sub(self.trainer_pos);
        if to_target.norm() < 1.5 {
            self.patrol_to_p2 = !self.patrol_to_p2;
        } else {
            self.trainer_dir = to_target.normalize();
            self.trainer_pos = self.trainer_pos.add(self.trainer_dir.scale(0.65));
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
        let t = self.tile_at(px, py);
        t == 1 || t == 4
    }

    fn is_bumper(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 4
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn hits_bumper(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_bumper(min_x, min_y)
            || self.is_bumper(max_x, min_y)
            || self.is_bumper(min_x, max_y)
            || self.is_bumper(max_x, max_y)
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

    // Sprite karakter RPG 16x16 (dengan topi/rambut, wajah, mata, baju, sepatu, dan bayangan)
    fn draw_character(&mut self, x: i32, y: i32, dir: Vec2, hat: [u8; 4], shirt: [u8; 4], step: i32) {
        let bob = if step != 0 { -1 } else { 0 };
        // Bayangan bawah kaki
        self.draw_rect(x + 3, y + 14, 10, 2, [35, 65, 35, 255]);
        // Sepatu (animasi langkah kaki)
        self.draw_rect(x + 4, y + 12 + step, 3, 3, [55, 40, 35, 255]);
        self.draw_rect(x + 9, y + 12 - step, 3, 3, [55, 40, 35, 255]);
        // Badan / Baju + lengan
        self.draw_rect(x + 3, y + 7 + bob, 10, 5, shirt);
        self.draw_rect(x + 2, y + 8 + bob, 1, 3, [245, 205, 170, 255]);
        self.draw_rect(x + 13, y + 8 + bob, 1, 3, [245, 205, 170, 255]);
        // Kepala & Wajah
        self.draw_rect(x + 4, y + 2 + bob, 8, 6, [250, 215, 180, 255]);
        // Rambut / Topi
        self.draw_rect(x + 3, y + 1 + bob, 10, 3, hat);
        // Mata mengikuti arah hadap
        if dir.y >= -0.4 {
            let eye_shift = (dir.x * 1.5).round() as i32;
            self.draw_rect(x + 5 + eye_shift, y + 5 + bob, 1, 2, [25, 25, 35, 255]);
            self.draw_rect(x + 9 + eye_shift, y + 5 + bob, 1, 2, [25, 25, 35, 255]);
        } else {
            // Menghadap atas: tampilkan rambut belakang
            self.draw_rect(x + 4, y + 3 + bob, 8, 4, hat);
        }
    }

    fn render(&mut self) {
        let anim_offset = ((self.tick / 6) % 16) as i32;

        for ty in 0..10 {
            for tx in 0..15 {
                let bx = tx as i32 * 16;
                let by = ty as i32 * 16;
                match MAP[ty][tx] {
                    1 => {
                        // Dinding Batu / Bata bertekstur 3D
                        self.draw_rect(bx, by, 16, 16, [45, 85, 55, 255]);
                        self.draw_rect(bx + 1, by + 1, 14, 6, [62, 112, 72, 255]);
                        self.draw_rect(bx + 1, by + 9, 6, 6, [55, 102, 65, 255]);
                        self.draw_rect(bx + 9, by + 9, 6, 6, [62, 112, 72, 255]);
                        self.draw_rect(bx + 1, by + 1, 14, 1, [85, 140, 95, 255]);
                    }
                    2 => {
                        // Lantai Es dengan kilau kristal
                        self.draw_rect(bx, by, 16, 16, [160, 222, 248, 255]);
                        self.draw_rect(bx + 2, by + 3, 4, 1, [225, 248, 255, 255]);
                        self.draw_rect(bx + 3, by + 2, 2, 1, [225, 248, 255, 255]);
                        self.draw_rect(bx + 10, by + 11, 4, 1, [225, 248, 255, 255]);
                    }
                    3 => {
                        // Wind Zone / Arus Angin beranimasi ke kiri
                        self.draw_rect(bx, by, 16, 16, [75, 145, 215, 255]);
                        let wx1 = bx + ((15 - anim_offset) % 12);
                        let wx2 = bx + ((23 - anim_offset) % 12);
                        self.draw_rect(wx1, by + 4, 4, 1, [195, 235, 255, 255]);
                        self.draw_rect(wx2, by + 11, 4, 1, [195, 235, 255, 255]);
                    }
                    4 => {
                        // Dinding Pemantul / Bumper Oranye berbingkai
                        self.draw_rect(bx, by, 16, 16, [195, 110, 20, 255]);
                        self.draw_rect(bx + 1, by + 1, 14, 14, [248, 168, 42, 255]);
                        self.draw_rect(bx + 3, by + 3, 10, 10, [255, 205, 95, 255]);
                        self.draw_rect(bx + 7, by + 4, 2, 8, [220, 120, 25, 255]);
                        self.draw_rect(bx + 4, by + 7, 8, 2, [220, 120, 25, 255]);
                    }
                    _ => {
                        // Rumput dengan variasi helai & bunga kecil
                        self.draw_rect(bx, by, 16, 16, [126, 198, 96, 255]);
                        self.draw_rect(bx + 3, by + 4, 2, 1, [106, 178, 78, 255]);
                        self.draw_rect(bx + 11, by + 12, 2, 1, [106, 178, 78, 255]);
                        if (tx + ty) % 3 == 0 {
                            self.draw_rect(bx + 7, by + 6, 2, 2, [250, 235, 115, 255]);
                        } else if (tx * 2 + ty) % 5 == 0 {
                            self.draw_rect(bx + 12, by + 4, 2, 2, [245, 245, 255, 255]);
                        }
                    }
                }
            }
        }

        // Opsi 3: Medan Magnet (gelombang tarik berdenyut + ikon magnet U)
        let (mx, my) = (self.magnet_pos.x as i32, self.magnet_pos.y as i32);
        let pulse = ((self.tick / 10) % 4) as i32;
        self.draw_rect(mx - 28 + pulse, my - 28 + pulse, 72 - pulse * 2, 72 - pulse * 2, [192, 162, 242, 255]);
        self.draw_rect(mx + 2, my + 2, 12, 12, [70, 35, 130, 255]);
        self.draw_rect(mx + 4, my + 4, 3, 8, [235, 65, 65, 255]);
        self.draw_rect(mx + 9, my + 4, 3, 8, [65, 130, 240, 255]);
        self.draw_rect(mx + 4, my + 10, 8, 3, [215, 220, 230, 255]);

        // Opsi 2: Radar titik FOV Trainer
        for y in (16..144).step_by(8) {
            for x in (16..224).step_by(8) {
                let sample = Vec2::new(x as f32, y as f32);
                if trainer_can_see(self.trainer_pos, self.trainer_dir, sample, 72.0, 60.0) {
                    let color = if self.spotted {
                        [255, 95, 95, 255]
                    } else {
                        [255, 242, 135, 255]
                    };
                    self.draw_rect(x + 7, y + 7, 2, 2, color);
                }
            }
        }

        // Render NPC Trainer (Topi biru tua, baju biru)
        let trainer_step = if ((self.tick / 8) % 2) == 0 { 1 } else { 0 };
        self.draw_character(
            self.trainer_pos.x as i32,
            self.trainer_pos.y as i32,
            self.trainer_dir,
            [25, 45, 115, 255],
            [45, 95, 225, 255],
            trainer_step,
        );

        if self.spotted {
            let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
            self.draw_rect(tx + 5, ty - 13, 6, 13, [255, 255, 255, 255]);
            self.draw_rect(tx + 7, ty - 12, 2, 7, [235, 40, 40, 255]);
            self.draw_rect(tx + 7, ty - 3, 2, 2, [235, 40, 40, 255]);
        }

        // Render Pemain (Topi & baju merah ala Trainer GBA)
        let player_step = if self.player_vel.norm() > 0.1 && ((self.tick / 6) % 2) == 0 {
            1
        } else {
            0
        };
        self.draw_character(
            self.player_pos.x as i32,
            self.player_pos.y as i32,
            self.player_dir,
            [200, 35, 35, 255],
            [225, 55, 55, 255],
            player_step,
        );
    }
}