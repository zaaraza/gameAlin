use crate::linalg::Vec2;

/// Matriks 2x2 dengan vektor `a` dan `b` sebagai kolom: `det([a b]) = a.x * b.y - b.x * a.y`.
pub fn determinant(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - b.x * a.y
}

/// Dua vektor kolom membentang R^2 (bebas linear) jika determinannya tidak mendekati nol.
pub fn spans_plane(a: Vec2, b: Vec2) -> bool {
    determinant(a, b).abs() > 1e-6
}

/// Koordinat `target` dalam basis terurut `(a, b)` sehingga `c1 * a + c2 * b = target`.
/// Mengembalikan `None` jika `a` dan `b` bergantung linear (`!spans_plane(a, b)`).
pub fn coordinates_in_basis(a: Vec2, b: Vec2, target: Vec2) -> Option<Vec2> {
    if !spans_plane(a, b) {
        return None;
    }
    let det = determinant(a, b);
    let cx = determinant(target, b) / det;
    let cy = determinant(a, target) / det;
    Some(Vec2::new(cx, cy))
}

/// Kombinasi linear `c1 * a + c2 * b`.
pub fn linear_combination(a: Vec2, b: Vec2, c1: f32, c2: f32) -> Vec2 {
    a.scale(c1).add(b.scale(c2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_vectors_do_not_span_the_plane() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(2.0, 4.0);
        assert_eq!(determinant(a, b), 0.0);
        assert!(!spans_plane(a, b));
        assert_eq!(coordinates_in_basis(a, b, Vec2::new(5.0, 1.0)), None);
        assert!(!spans_plane(Vec2::new(1.0, 0.0), Vec2::new(1.0, 5e-7)));
    }

    #[test]
    fn coordinates_follow_column_order_and_roundtrip() {
        let a = Vec2::new(2.0, 1.0);
        let b = Vec2::new(3.0, 2.0);
        let target = Vec2::new(5.0, 1.0);
        assert_eq!(determinant(a, b), 1.0);
        assert!(spans_plane(a, b));
        assert_eq!(
            coordinates_in_basis(a, b, target),
            Some(Vec2::new(7.0, -3.0))
        );
        assert_eq!(
            coordinates_in_basis(b, a, target),
            Some(Vec2::new(-3.0, 7.0))
        );
        let rebuilt = linear_combination(a, b, 7.0, -3.0);
        assert!((rebuilt.x - target.x).abs() < 1e-5 && (rebuilt.y - target.y).abs() < 1e-5);
    }

    #[test]
    fn orthogonal_basis_with_negative_determinant() {
        let c = Vec2::new(1.0, 1.0);
        let d = Vec2::new(1.0, -1.0);
        assert_eq!(determinant(c, d), -2.0);
        assert!(spans_plane(c, d));
        let coords = coordinates_in_basis(c, d, Vec2::new(4.0, 2.0)).unwrap();
        assert!((coords.x - 3.0).abs() < 1e-5 && (coords.y - 1.0).abs() < 1e-5);
    }
}
