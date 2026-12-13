pub type Distribution<const N: usize = 2> = [f64; N];
pub type Transition<const N: usize = 2> = [Distribution<N>; N];

/// Multiply a column-stochastic transition matrix by a column distribution.
/// Entry [destination][source] is the probability of moving from source to destination.
pub fn advance<const N: usize>(
    distribution: Distribution<N>,
    transition: Transition<N>,
) -> Distribution<N> {
    let mut next = [0.0; N];
    for destination in 0..N {
        for source in 0..N {
            next[destination] += transition[destination][source] * distribution[source];
        }
    }
    next
}

/// Find a stationary distribution of a two-state chain by power iteration.
/// A chain with two absorbing states keeps the uniform starting distribution.
pub fn stationary(transition: Transition) -> Distribution {
    let mut p = transition;
    // Kalikan matriks dengan dirinya sendiri berulang kali(2^60 langkah) hingga peluangnya stabil (konvergen)
    for _ in 0..60 {
        let mut next_p = [[0.0; 2]; 2];
        for col in 0..2 {
            for row in 0..2 {
                next_p[row][col] = p[row][0] * p[0][col] + p[row][1] * p[1][col];
            }
            let col_sum = next_p[0][col] + next_p[1][col];
            if col_sum > 0.0 {
                next_p[0][col] /= col_sum;
                next_p[1][col] /= col_sum;
            }
        }
        p = next_p;
    }

    // Hitung peluang akhir dari kondisi awal yang sama besar [0.5, 0.5]
    let mut pi = [
        0.5 * (p[0][0] + p[0][1]),
        0.5 * (p[1][0] + p[1][1]),
    ];
    let sum = pi[0] + pi[1];
    if sum > 0.0 {
        pi[0] /= sum;
        pi[1] /= sum;
    }
    pi
}

/// Sample a state and return the updated RNG seed along with the state index.
/// The wrapping arithmetic makes the same seed reproducible on native and WASM.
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
    // A normalized distribution can sum to slightly less than 1 after rounding.
    (N - 1, next_seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLASSROOM: Transition = [[0.8, 0.3], [0.2, 0.7]];
    // Source 0 transitions to (0.8, 0.2) and source 1 to (0.6, 0.4).
    const REFERENCE: Transition = [[0.8, 0.6], [0.2, 0.4]];

    fn assert_distribution(actual: Distribution, expected: Distribution) {
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-12, "{actual} vs {expected}");
        }
    }

    #[test]
    fn advances_reference_distribution() {
        assert_distribution(advance([1.0, 0.0], REFERENCE), [0.8, 0.2]);
        assert_distribution(advance([0.8, 0.2], REFERENCE), [0.76, 0.24]);
        assert_distribution(advance([0.8, 0.2], CLASSROOM), [0.7, 0.3]);
    }

    #[test]
    fn reference_stationary_distribution_is_a_fixed_point() {
        let distribution = stationary(REFERENCE);
        assert_distribution(distribution, [0.75, 0.25]);
        assert_distribution(advance(distribution, REFERENCE), distribution);
        let distribution = stationary(CLASSROOM);
        assert_distribution(distribution, [0.6, 0.4]);
        assert_distribution(advance(distribution, CLASSROOM), distribution);
    }

    #[test]
    fn handles_absorbing_periodic_and_slow_chains() {
        assert_distribution(stationary([[1.0, 0.5], [0.0, 0.5]]), [1.0, 0.0]);
        assert_distribution(
            stationary([[1.0 - 1e-8, 3e-8], [1e-8, 1.0 - 3e-8]]),
            [0.75, 0.25],
        );
        assert_eq!(stationary([[1.0, 0.0], [0.0, 1.0]]), [0.5, 0.5]);
        assert_eq!(stationary([[0.0, 1.0], [1.0, 0.0]]), [0.5, 0.5]);
    }

    #[test]
    fn sampling_uses_the_distribution_and_threads_the_seed() {
        assert_eq!(sample([0.2, 0.8], 0), (1, 1_013_904_223));
        assert_eq!(sample([0.8, 0.2], 0), (0, 1_013_904_223));
        let (_, seed) = sample([0.0, 1.0], 0);
        assert_eq!(sample([1.0, 0.0], seed), (0, 1_196_435_762));
    }
}
