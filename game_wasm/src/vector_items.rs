// Katalog vektor basis untuk Bab 4 (indeks = item_id di SQLite).
pub const BASIS_VECTORS: [(&str, f32, f32); 6] = [
    ("E1", 1.0, 0.0),
    ("E2", 0.0, 1.0),
    ("A", 1.0, 2.0),
    ("B", 2.0, 4.0),
    ("C", 1.0, 1.0),
    ("D", 1.0, -1.0),
];

#[allow(dead_code)]
pub const STARTER_VECTOR_MASK: u8 = (1 << 0) | (1 << 1);

pub const MAP_COLS: usize = 56;
pub const MAP_ROWS: usize = 36;
pub const WORLD_WIDTH: f32 = (MAP_COLS * 16) as f32;
pub const WORLD_HEIGHT: f32 = (MAP_ROWS * 16) as f32;
