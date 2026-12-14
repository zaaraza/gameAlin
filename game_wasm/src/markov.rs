pub type Distribution<const N: usize = 3> = [f64; N];
pub type Transition<const N: usize = 3> = [Distribution<N>; N];

/// Hitung `x_{k+1} = P * x_k` dengan `transition[dest][src]` sebagai peluang perpindahan dari `src` ke `dest`.
pub fn advance<const N: usize>(
    distribution: Distribution<N>,
    transition: Transition<N>,
) -> Distribution<N> {
    let mut next = [0.0; N];
    for (dest, row) in transition.iter().enumerate() {
        let mut sum = 0.0;
        for (src, &prob) in row.iter().enumerate() {
            sum += prob * distribution[src];
        }
        next[dest] = sum;
    }
    next
}

fn mat_mul<const N: usize>(a: Transition<N>, b: Transition<N>) -> Transition<N> {
    let mut out = [[0.0; N]; N];
    for col in 0..N {
        let mut col_sum = 0.0;
        for row in 0..N {
            let mut val = 0.0;
            for k in 0..N {
                val += a[row][k] * b[k][col];
            }
            out[row][col] = val;
            col_sum += val;
        }
        if col_sum > 0.0 {
            for row in 0..N {
                out[row][col] /= col_sum;
            }
        }
    }
    out
}

/// Cari distribusi stasioner `P * x = x` (nilai eigen lambda = 1) menggunakan matrix squaring + power iteration.
pub fn stationary<const N: usize>(transition: Transition<N>) -> Distribution<N> {
    let mut state = [1.0 / (N as f64); N];
    let mut mat = transition;

    for _ in 0..32 {
        let next = advance(state, mat);
        let mut diff = 0.0_f64;
        for i in 0..N {
            diff = diff.max((next[i] - state[i]).abs());
        }
        state = next;
        if diff <= 1e-15 {
            break;
        }
        mat = mat_mul(mat, mat);
    }

    for _ in 0..2_000 {
        let next = advance(state, transition);
        let mut diff = 0.0_f64;
        for i in 0..N {
            diff = diff.max((next[i] - state[i]).abs());
        }
        state = next;
        if diff <= 1e-15 {
            break;
        }
    }

    let total: f64 = state.iter().sum();
    if total > 0.0 {
        for v in &mut state {
            *v /= total;
        }
        state
    } else {
        [1.0 / (N as f64); N]
    }
}

/// Ambil sampel indeks state secara deterministik dari distribusi menggunakan LCG RNG.
pub fn sample<const N: usize>(distribution: Distribution<N>, seed: u32) -> (usize, u32) {
    assert!(N > 0, "sampling requires a nonempty distribution");
    let next_seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let draw = f64::from(next_seed) / 4_294_967_296.0;
    let mut cumulative = 0.0;
    for (state, probability) in distribution.into_iter().enumerate() {
        cumulative += probability;
        if draw < cumulative {
            return (state, next_seed);
        }
    }
    (N - 1, next_seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_dist<const N: usize>(actual: Distribution<N>, expected: Distribution<N>) {
        for (a, e) in actual.into_iter().zip(expected) {
            assert!((a - e).abs() < 1e-10, "{a} vs {e}");
        }
    }

    #[test]
    fn advances_2x2_and_3x3_distributions() {
        let p2: Transition<2> = [[0.8, 0.3], [0.2, 0.7]];
        assert_dist(advance([1.0, 0.0], p2), [0.8, 0.2]);
        assert_dist(advance([0.8, 0.2], p2), [0.7, 0.3]);

        let p3: Transition<3> = [[0.70, 0.25, 0.10], [0.25, 0.50, 0.35], [0.05, 0.25, 0.55]];
        assert_dist(advance([1.0, 0.0, 0.0], p3), [0.70, 0.25, 0.05]);
    }

    #[test]
    fn stationary_is_fixed_point_for_2x2_and_3x3() {
        let p2: Transition<2> = [[0.8, 0.3], [0.2, 0.7]];
        let s2 = stationary(p2);
        assert_dist(s2, [0.6, 0.4]);
        assert_dist(advance(s2, p2), s2);

        let p3: Transition<3> = [[0.55, 0.40, 0.45], [0.35, 0.50, 0.40], [0.10, 0.10, 0.15]];
        let s3 = stationary(p3);
        assert_dist(advance(s3, p3), s3);
        assert!((s3.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn handles_absorbing_and_identity_chains() {
        assert_dist(stationary([[1.0, 0.5], [0.0, 0.5]]), [1.0, 0.0]);
        assert_dist(stationary([[1.0, 0.0], [0.0, 1.0]]), [0.5, 0.5]);
    }

    #[test]
    fn sampling_uses_distribution_and_threads_seed() {
        assert_eq!(sample([0.2, 0.8], 0), (1, 1_013_904_223));
        assert_eq!(sample([0.8, 0.2], 0), (0, 1_013_904_223));
        let (_, seed) = sample([0.0, 1.0], 0);
        assert_eq!(sample([1.0, 0.0], seed), (0, 1_196_435_762));
    }

    #[test]
    fn supports_4x4_boss_markov_chain() {
        let p4: Transition<4> = [
            [0.30, 0.25, 0.25, 0.20],
            [0.25, 0.30, 0.20, 0.25],
            [0.25, 0.25, 0.35, 0.25],
            [0.20, 0.20, 0.20, 0.30],
        ];
        let s4 = stationary(p4);
        assert_dist(advance(s4, p4), s4);
        assert!((s4.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }
}
