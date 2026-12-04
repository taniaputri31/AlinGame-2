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

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Petak Angin (Wind Zone)
// Vektor dorong angin w = (wx, wy), ditambahkan ke player_vel tiap frame di tile 3
const WIND: (f32, f32) = (0.8, 0.0);
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 1, 2, 2, 2, 1, 2, 2, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 1],
    [1, 0, 0, 2, 1, 2, 2, 2, 2, 2, 1, 2, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 1, 2, 2, 2, 2, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 3, 3, 3, 3, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 3, 3, 3, 3, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    input_mask: u8,
    patrol_a: Vec2,
    patrol_b: Vec2,
    patrol_to_b: bool,
    trainer2_pos: Vec2,
    trainer2_dir: Vec2,
    spotted2: bool,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            input_mask: 0,
            patrol_a: Vec2::new(176.0, 96.0),
            patrol_b: Vec2::new(112.0, 96.0),
            patrol_to_b: true,
            trainer2_pos: Vec2::new(192.0, 16.0),
            trainer2_dir: Vec2::new(-1.0, 1.0).normalize(),
            spotted2: false,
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
        self.spotted || self.spotted2
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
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

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }
        // Wind Zone: v_baru = v_pemain + w (penjumlahan vektor, Bab 3)
        if tile == 3 {
            self.player_vel = self.player_vel.add(Vec2::new(WIND.0, WIND.1));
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

        // arah = (tujuan - posisi) / ||tujuan - posisi||
        let tujuan = if self.patrol_to_b { self.patrol_b } else { self.patrol_a };
        let selisih = tujuan.sub(self.trainer_pos);
        if selisih.norm() < 1.0 {
            self.patrol_to_b = !self.patrol_to_b;      // sampai: balik arah
        } else {
            self.trainer_dir = selisih.normalize();    // arah hadap = arah gerak
            self.trainer_pos = self.trainer_pos.add(self.trainer_dir.scale(0.5));
        }

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );

        // Trainer 2: sudut pandang lebih lebar (100 derajat), jangkauan lebih pendek
        self.spotted2 = trainer_can_see(
            self.trainer2_pos,
            self.trainer2_dir,
            self.player_pos,
            64.0,
            100.0,
        );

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
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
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

    fn put_pixel(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
            let idx = ((y as usize) * WIDTH + (x as usize)) * 4;
            self.buffer[idx..idx + 4].copy_from_slice(&rgba);
        }
    }

    /// Garis lurus antara dua titik (algoritma Bresenham).
    fn draw_line(&mut self, a: Vec2, b: Vec2, rgba: [u8; 4]) {
        let (mut x, mut y) = (a.x.round() as i32, a.y.round() as i32);
        let (x1, y1) = (b.x.round() as i32, b.y.round() as i32);
        let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
        let (sx, sy) = (if x < x1 { 1 } else { -1 }, if y < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        loop {
            self.put_pixel(x, y, rgba);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Gambar vektor `v` sebagai panah yang berpangkal di `origin`.
    /// Arah panah = arah vektor, panjang panah = ||v|| (dalam piksel).
    /// Kepala panah: vektor -v/||v|| (panjang 4 px) diputar +/- 0.5 rad
    /// dengan matriks rotasi [cos -sin; sin cos].
    fn draw_vector(&mut self, origin: Vec2, v: Vec2, rgba: [u8; 4]) {
        if v.norm() < 1.0 {
            return;
        }
        let tip = origin.add(v);
        self.draw_line(origin, tip, rgba);
        let back = v.normalize().scale(-4.0);
        let (c, s) = (0.5f32.cos(), 0.5f32.sin());
        let left = Vec2::new(back.x * c - back.y * s, back.x * s + back.y * c);
        let right = Vec2::new(back.x * c + back.y * s, -back.x * s + back.y * c);
        self.draw_line(tip, tip.add(left), rgba);
        self.draw_line(tip, tip.add(right), rgba);
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [190, 170, 235, 255],
                    _ => [130, 200, 100, 255],
                };
                let (bx, by) = (tx as i32 * 16, ty as i32 * 16);
                self.draw_rect(bx, by, 16, 16, c);
                if MAP[ty][tx] == 3 {
                    // panah kecil searah angin (w): batang + kepala panah
                    let arrow = [255, 255, 255, 255];
                    self.draw_rect(bx + 3, by + 7, 8, 2, arrow);
                    self.draw_rect(bx + 9, by + 5, 2, 6, arrow);
                    self.draw_rect(bx + 11, by + 6, 2, 4, arrow);
                }
            }
        }
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }

        // Trainer 2 (ungu)  <-- TAMBAHAN: mulai dari sini
        let (t2x, t2y) = (self.trainer2_pos.x as i32, self.trainer2_pos.y as i32);
        self.draw_rect(t2x + 2, t2y + 2, 12, 12, [150, 60, 200, 255]);
        let f2x = t2x + 7 + (self.trainer2_dir.x * 4.0) as i32;
        let f2y = t2y + 7 + (self.trainer2_dir.y * 4.0) as i32;
        self.draw_rect(f2x, f2y, 2, 2, [255, 235, 120, 255]);
        if self.spotted2 {
            self.draw_rect(t2x + 6, t2y - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(t2x + 6, t2y - 2, 4, 2, [255, 50, 50, 255]);
        }
        
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );

        // ===== Tantangan C: Visualisasi Vektor =====
        // 1) Vektor arah hadap Trainer (satuan x 20 px), berpangkal di pusat kotak Trainer.
        let c1 = self.trainer_pos.add(Vec2::new(8.0, 8.0));
        self.draw_vector(c1, self.trainer_dir.scale(20.0), [255, 235, 120, 255]);
        let c2 = self.trainer2_pos.add(Vec2::new(8.0, 8.0));
        self.draw_vector(c2, self.trainer2_dir.scale(20.0), [255, 235, 120, 255]);
        // 2) Vektor kecepatan pemain (dikali 8 supaya terlihat), berpangkal di pusat pemain.
        let cp = self.player_pos.add(Vec2::new(8.0, 8.0));
        self.draw_vector(cp, self.player_vel.scale(8.0), [40, 230, 255, 255]);
    }
}