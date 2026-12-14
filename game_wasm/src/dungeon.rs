use crate::linalg::Vec2;
use crate::vector_items::{MAP_COLS, MAP_ROWS};

pub const TILE_FLOOR: u8 = 0;
pub const TILE_WALL: u8 = 1;
pub const TILE_ICE: u8 = 2;
pub const TILE_WIND: u8 = 3;
pub const TILE_BUMPER: u8 = 4;
pub const TILE_LASER: u8 = 5;
pub const TILE_CARPET: u8 = 6;
pub const TILE_GATE: u8 = 7;
pub const TILE_STAIRS_DOWN: u8 = 8;
pub const TILE_PORTAL: u8 = 9;
pub const TILE_SPIKES: u8 = 10;
pub const TILE_LAVA: u8 = 11;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Melee,
    Ranged,
    Charger,
    ShieldKnight,
    MiniBoss1,
    MiniBoss2,
}

pub struct NpcDef {
    pub floor: u8,
    pub pos: Vec2,
    pub is_shop: bool,
    pub name: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

pub struct ChestDef {
    pub id: u8,
    pub floor: u8,
    pub pos: Vec2,
    pub gold: i32,
    pub potions: i32,
    pub relic_id: Option<u8>,
}

pub struct MuralDef {
    pub floor: u8,
    pub pos: Vec2,
    pub title: &'static str,
    pub body: &'static str,
}

pub const NPCS: [NpcDef; 2] = [
    NpcDef {
        floor: 0,
        pos: Vec2 { x: 352.0, y: 224.0 },
        is_shop: true,
        name: "Pandai Besi",
        title: "Toko & Tempa Base Camp",
        body: "Tempa Pedang, perkuat Zirah, tingkatkan Cincin Mana & Sepatu Dash sebelum turun!",
    },
    NpcDef {
        floor: 0,
        pos: Vec2 { x: 512.0, y: 224.0 },
        is_shop: false,
        name: "Kapten Penjaga",
        title: "Panggilan Petualangan 5 Lantai",
        body: "Raja Iblis bangkit di Lantai 5! Jelajahi Lantai 1-2 untuk Permata A-C, kalahkan Ksatria Eksekutor (L3) dan Penyihir Abisal (L4) untuk membuka Portal Pintas, hancurkan 3 Altar Segel di Lantai 4, lalu hadapi 3 Fase Raja Iblis! Gunakan Shift untuk Dash dan Klik Kiri (Pedang) untuk mengisi Mana Petir Belok.",
    },
];

pub const CHESTS: [ChestDef; 5] = [
    ChestDef {
        id: 0,
        floor: 1,
        pos: Vec2 { x: 128.0, y: 256.0 },
        gold: 30,
        potions: 1,
        relic_id: Some(2), // A (1, 2)
    },
    ChestDef {
        id: 1,
        floor: 1,
        pos: Vec2 { x: 736.0, y: 256.0 },
        gold: 35,
        potions: 1,
        relic_id: None,
    },
    ChestDef {
        id: 2,
        floor: 2,
        pos: Vec2 { x: 128.0, y: 240.0 },
        gold: 40,
        potions: 1,
        relic_id: Some(4), // C (1, 1)
    },
    ChestDef {
        id: 3,
        floor: 2,
        pos: Vec2 { x: 752.0, y: 240.0 },
        gold: 40,
        potions: 1,
        relic_id: Some(3), // B (2, 4)
    },
    ChestDef {
        id: 4,
        floor: 3,
        pos: Vec2 { x: 240.0, y: 192.0 },
        gold: 55,
        potions: 1,
        relic_id: Some(5), // D (1, -1)
    },
];

pub const MURALS: [MuralDef; 2] = [
    MuralDef {
        floor: 4,
        pos: Vec2 { x: 192.0, y: 416.0 },
        title: "Mural Kuno: 3 Fase Raja Iblis",
        body: "Hancurkan ke-3 Altar Segel di Lantai 4 untuk meruntuhkan Perisai Bos (90%->0%). Di Fase 2 (<65% HP) Iblis memanggil Kristal Regen yang menyembuhkannya; hancurkan segera! Di Fase 3 (<30% HP) tepi Ruang Takhta terbakar menjadi Ring Lava!",
    },
    MuralDef {
        floor: 4,
        pos: Vec2 { x: 688.0, y: 416.0 },
        title: "Catatan Ksatria: Laser & Perisai",
        body: "Altar ke-3 terkurung Gerbang Laser Darah! Pasang Kartu A (1,2) + B (2,4) untuk menembusnya dengan Mode Rel 1D. Ksatria Perisai kebal tebasan depan: Dash (Shift) ke belakangnya atau tembak Petir Belok!",
    },
];

pub const FLOOR1_LEVER_POSITIONS: [Vec2; 2] = [
    Vec2 { x: 128.0, y: 368.0 },
    Vec2 { x: 736.0, y: 368.0 },
];
pub const FLOOR2_MAGNET_POS: Vec2 = Vec2 { x: 160.0, y: 352.0 };
pub const FLOOR2_LEVER_POS: Vec2 = Vec2 { x: 752.0, y: 384.0 };
pub const MINIBOSS1_SPAWN: Vec2 = Vec2 { x: 432.0, y: 240.0 };
pub const MINIBOSS2_SPAWN: Vec2 = Vec2 { x: 432.0, y: 224.0 };
pub const BOSS_SPAWN: Vec2 = Vec2 { x: 432.0, y: 128.0 };
pub const REGEN_CRYSTAL_POS: Vec2 = Vec2 { x: 240.0, y: 176.0 };

pub const ALTAR_POSITIONS: [Vec2; 3] = [
    Vec2 { x: 128.0, y: 288.0 }, // Floor 4 West Lava
    Vec2 { x: 736.0, y: 256.0 }, // Floor 4 East Lava
    Vec2 { x: 800.0, y: 416.0 }, // Floor 4 SE Laser Vault
];

pub const TORCHES_FLOOR0: [(f32, f32); 6] = [
    (280.0, 152.0), (584.0, 152.0),
    (280.0, 392.0), (584.0, 392.0),
    (408.0, 136.0), (472.0, 136.0),
];
pub const TORCHES_FLOOR1: [(f32, f32); 8] = [
    (360.0, 192.0), (520.0, 192.0),
    (136.0, 192.0), (744.0, 192.0),
    (360.0, 384.0), (520.0, 384.0),
    (408.0, 88.0),  (472.0, 88.0),
];
pub const TORCHES_FLOOR2: [(f32, f32); 8] = [
    (360.0, 192.0), (520.0, 192.0),
    (136.0, 192.0), (744.0, 192.0),
    (360.0, 384.0), (520.0, 384.0),
    (408.0, 88.0),  (472.0, 88.0),
];
pub const TORCHES_FLOOR3: [(f32, f32); 6] = [
    (232.0, 184.0), (648.0, 184.0),
    (232.0, 392.0), (648.0, 392.0),
    (376.0, 88.0),  (504.0, 88.0),
];
pub const TORCHES_FLOOR4: [(f32, f32); 8] = [
    (136.0, 232.0), (744.0, 232.0),
    (344.0, 200.0), (536.0, 200.0),
    (344.0, 408.0), (536.0, 408.0),
    (376.0, 88.0),  (504.0, 88.0),
];
pub const TORCHES_FLOOR5: [(f32, f32); 8] = [
    (232.0, 96.0),  (648.0, 96.0),
    (232.0, 320.0), (648.0, 320.0),
    (376.0, 88.0),  (504.0, 88.0),
    (360.0, 424.0), (520.0, 424.0),
];

pub fn floor_spawn(floor: u8) -> Vec2 {
    match floor {
        0 => Vec2 { x: 432.0, y: 352.0 },
        1 => Vec2 { x: 432.0, y: 464.0 },
        2 => Vec2 { x: 432.0, y: 464.0 },
        3 => Vec2 { x: 432.0, y: 480.0 },
        4 => Vec2 { x: 432.0, y: 480.0 },
        _ => Vec2 { x: 432.0, y: 480.0 },
    }
}

pub fn campfire_pos(floor: u8) -> Option<Vec2> {
    match floor {
        0 => Some(Vec2 { x: 432.0, y: 288.0 }),
        5 => Some(Vec2 { x: 432.0, y: 432.0 }),
        _ => None,
    }
}

pub fn stairs_down_pos(floor: u8) -> Option<Vec2> {
    match floor {
        0 => Some(Vec2 { x: 432.0, y: 144.0 }),
        1 => Some(Vec2 { x: 432.0, y: 96.0 }),
        2 => Some(Vec2 { x: 432.0, y: 96.0 }),
        3 => Some(Vec2 { x: 496.0, y: 96.0 }),
        4 => Some(Vec2 { x: 496.0, y: 96.0 }),
        _ => None,
    }
}

pub fn portal_pos(floor: u8) -> Option<Vec2> {
    match floor {
        0 => Some(Vec2 { x: 560.0, y: 160.0 }),
        3 => Some(Vec2 { x: 368.0, y: 96.0 }),
        4 => Some(Vec2 { x: 368.0, y: 96.0 }),
        5 => Some(Vec2 { x: 368.0, y: 432.0 }),
        _ => None,
    }
}

pub fn floor_enemies(floor: u8) -> &'static [(EnemyKind, f32, f32)] {
    match floor {
        1 => &[
            (EnemyKind::Melee, 320.0, 320.0),
            (EnemyKind::Melee, 544.0, 320.0),
            (EnemyKind::Charger, 208.0, 272.0),
            (EnemyKind::Ranged, 640.0, 272.0),
            (EnemyKind::Melee, 432.0, 208.0),
        ],
        2 => &[
            (EnemyKind::ShieldKnight, 336.0, 304.0),
            (EnemyKind::ShieldKnight, 528.0, 304.0),
            (EnemyKind::Charger, 208.0, 272.0),
            (EnemyKind::Ranged, 656.0, 288.0),
            (EnemyKind::Melee, 432.0, 208.0),
        ],
        3 => &[(EnemyKind::MiniBoss1, MINIBOSS1_SPAWN.x, MINIBOSS1_SPAWN.y)],
        4 => &[
            (EnemyKind::Charger, 192.0, 336.0),
            (EnemyKind::Ranged, 112.0, 368.0),
            (EnemyKind::ShieldKnight, 672.0, 304.0),
            (EnemyKind::Charger, 704.0, 368.0),
            (EnemyKind::MiniBoss2, MINIBOSS2_SPAWN.x, MINIBOSS2_SPAWN.y),
        ],
        _ => &[],
    }
}

fn carve(m: &mut [[u8; MAP_COLS]; MAP_ROWS], x0: usize, y0: usize, x1: usize, y1: usize, tile: u8) {
    for row in m.iter_mut().take(y1).skip(y0) {
        for cell in row.iter_mut().take(x1).skip(x0) {
            *cell = tile;
        }
    }
}

pub fn build_floor_map(floor: u8) -> [[u8; MAP_COLS]; MAP_ROWS] {
    let mut m = [[TILE_WALL; MAP_COLS]; MAP_ROWS];
    match floor {
        0 => {
            // Base Camp
            carve(&mut m, 14, 8, 42, 28, TILE_FLOOR);
            carve(&mut m, 24, 15, 32, 21, TILE_CARPET);
            m[9][27] = TILE_STAIRS_DOWN;
            m[10][35] = TILE_PORTAL;
        }
        1 => {
            // Lantai 1: Katakomba Batu & Es + 2 Tuas
            carve(&mut m, 22, 24, 34, 32, TILE_FLOOR);
            carve(&mut m, 20, 11, 36, 25, TILE_FLOOR);
            carve(&mut m, 25, 18, 31, 20, TILE_SPIKES);

            // Sayap Barat (Es + Peti A + Tuas 0)
            carve(&mut m, 4, 12, 21, 27, TILE_FLOOR);
            carve(&mut m, 6, 14, 15, 22, TILE_ICE);

            // Sayap Timur (Peti 1 + Tuas 1)
            carve(&mut m, 35, 12, 52, 27, TILE_FLOOR);
            carve(&mut m, 40, 17, 44, 19, TILE_SPIKES);

            // Ruang Tangga Utara (terkunci sampai 2 Tuas ditarik)
            carve(&mut m, 22, 4, 34, 10, TILE_FLOOR);
            carve(&mut m, 25, 10, 31, 11, TILE_GATE);
            m[6][27] = TILE_STAIRS_DOWN;
        }
        2 => {
            // Lantai 2: Lorong Badai, Magnet, Bumper, Ksatria Perisai
            carve(&mut m, 22, 24, 34, 32, TILE_FLOOR);
            carve(&mut m, 20, 11, 36, 25, TILE_FLOOR);
            m[15][24] = TILE_BUMPER;
            m[15][31] = TILE_BUMPER;

            // Sayap Barat (Magnet + Peti C)
            carve(&mut m, 4, 12, 21, 27, TILE_FLOOR);

            // Sayap Timur (Wind Zone + Peti B + Tuas L2)
            carve(&mut m, 35, 12, 52, 27, TILE_FLOOR);
            carve(&mut m, 38, 14, 49, 20, TILE_WIND);

            // Ruang Tangga Utara
            carve(&mut m, 22, 4, 34, 10, TILE_FLOOR);
            carve(&mut m, 25, 10, 31, 11, TILE_GATE);
            m[6][27] = TILE_STAIRS_DOWN;
        }
        3 => {
            // Lantai 3: Benteng Mini-Boss 1 (Ksatria Eksekutor) & Shortcut 1
            carve(&mut m, 22, 26, 34, 33, TILE_FLOOR);
            carve(&mut m, 12, 10, 44, 27, TILE_FLOOR);
            m[14][18] = TILE_BUMPER;
            m[22][18] = TILE_BUMPER;
            m[14][37] = TILE_BUMPER;
            m[22][37] = TILE_BUMPER;

            // Ruang Pintas Utara
            carve(&mut m, 20, 4, 36, 9, TILE_FLOOR);
            carve(&mut m, 25, 9, 31, 10, TILE_GATE);
            m[6][23] = TILE_PORTAL;
            m[6][31] = TILE_STAIRS_DOWN;
        }
        4 => {
            // Lantai 4: Gua Lava, Mural, 3 Altar Segel, Penjara Laser, Mini-Boss 2
            carve(&mut m, 22, 26, 34, 33, TILE_FLOOR);
            carve(&mut m, 18, 10, 38, 27, TILE_FLOOR);

            // Sayap Barat (Lava + Altar 0 + Mural 0)
            carve(&mut m, 4, 14, 19, 29, TILE_FLOOR);
            carve(&mut m, 17, 23, 19, 29, TILE_LAVA);
            carve(&mut m, 4, 21, 7, 23, TILE_LAVA);

            // Sayap Timur (Lava + Altar 1 + Mural 1 + Penjara Laser Altar 2)
            carve(&mut m, 37, 14, 52, 29, TILE_FLOOR);
            carve(&mut m, 37, 23, 39, 29, TILE_LAVA);
            carve(&mut m, 46, 23, 52, 24, TILE_LASER);
            carve(&mut m, 46, 23, 47, 29, TILE_LASER);

            // Ruang Pintas Utara (terkunci sampai Mini-Boss 2 kalah)
            carve(&mut m, 20, 4, 36, 9, TILE_FLOOR);
            carve(&mut m, 25, 9, 31, 10, TILE_GATE);
            m[6][23] = TILE_PORTAL;
            m[6][31] = TILE_STAIRS_DOWN;
        }
        _ => {
            // Lantai 5: Ruang Persiapan Aman + Ruang Takhta Bos Besar (36x21 tile)
            carve(&mut m, 20, 25, 36, 33, TILE_FLOOR);
            carve(&mut m, 22, 26, 34, 30, TILE_CARPET);
            m[27][23] = TILE_PORTAL;

            // Ruang Takhta Bos
            carve(&mut m, 10, 3, 46, 25, TILE_FLOOR);
            carve(&mut m, 15, 6, 41, 21, TILE_CARPET);
            m[7][16] = TILE_WALL;
            m[7][39] = TILE_WALL;
            m[19][16] = TILE_WALL;
            m[19][39] = TILE_WALL;
        }
    }
    m
}

pub fn is_throne_enrage_lava_tile(tx: usize, ty: usize) -> bool {
    (10..46).contains(&tx)
        && (3..25).contains(&ty)
        && (tx < 13 || tx >= 43 || ty < 6 || ty >= 22)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_walkable(m: &[[u8; MAP_COLS]; MAP_ROWS], pos: Vec2) -> bool {
        let tx = (pos.x / 16.0) as usize;
        let ty = (pos.y / 16.0) as usize;
        let t = m[ty][tx];
        t != TILE_WALL && t != TILE_LAVA
    }

    #[test]
    fn all_6_floor_entities_are_on_walkable_tiles() {
        for f in 0..=5 {
            let m = build_floor_map(f);
            assert!(is_walkable(&m, floor_spawn(f)), "Spawn blocked on floor {f}");
            if let Some(c) = campfire_pos(f) {
                assert!(is_walkable(&m, c), "Campfire blocked on floor {f}");
            }
            if let Some(s) = stairs_down_pos(f) {
                assert!(is_walkable(&m, s), "Stairs blocked on floor {f}");
            }
            if let Some(p) = portal_pos(f) {
                assert!(is_walkable(&m, p), "Portal blocked on floor {f}");
            }
            for &(_, ex, ey) in floor_enemies(f) {
                assert!(is_walkable(&m, Vec2::new(ex, ey)), "Enemy blocked on floor {f}");
            }
        }
        let m0 = build_floor_map(0);
        for npc in &NPCS {
            assert!(is_walkable(&m0, npc.pos));
        }
        for ch in &CHESTS {
            let mf = build_floor_map(ch.floor);
            assert!(is_walkable(&mf, ch.pos), "Chest {} blocked", ch.id);
        }
        let m1 = build_floor_map(1);
        for lv in &FLOOR1_LEVER_POSITIONS {
            assert!(is_walkable(&m1, *lv));
        }
        let m2 = build_floor_map(2);
        assert!(is_walkable(&m2, FLOOR2_MAGNET_POS));
        assert!(is_walkable(&m2, FLOOR2_LEVER_POS));

        let m4 = build_floor_map(4);
        for a in &ALTAR_POSITIONS {
            assert!(is_walkable(&m4, *a));
        }
        for mu in &MURALS {
            assert!(is_walkable(&m4, mu.pos));
        }

        let m5 = build_floor_map(5);
        assert!(is_walkable(&m5, BOSS_SPAWN));
        assert!(is_walkable(&m5, REGEN_CRYSTAL_POS));
    }
}
