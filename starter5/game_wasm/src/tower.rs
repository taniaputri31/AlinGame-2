pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if scalars.iter().any(|k| !k.is_finite()) || !in_set([0.0, 0.0, 0.0]) {
        return false;
    }
    let members: Vec<Vec3> = samples.iter().copied().filter(|&u| in_set(u)).collect();
    for &u in &members {
        for &v in &members {
            if !in_set([u[0] + v[0], u[1] + v[1], u[2] + v[2]]) {
                return false;
            }
        }
        for &k in scalars {
            if !in_set([k * u[0], k * u[1], k * u[2]]) {
                return false;
            }
        }
    }
    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    let input = [v1, v2, v3];
    if input.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut basis: Vec<Vec3> = Vec::new();
    for v in input {
        let mut residual = v;
        for e in &basis {
            let p = dot(v, *e);
            for i in 0..3 {
                residual[i] -= p * e[i];
            }
        }
        let norm = dot(residual, residual).sqrt();
        if !norm.is_finite() || norm <= EPS {
            return None;
        }
        basis.push([residual[0] / norm, residual[1] / norm, residual[2] / norm]);
    }
    Some([basis[0], basis[1], basis[2]])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    // A v = (kolom pertama) * v[0] + (kolom kedua) * v[1].
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    // Perkalian dua matriks 2 x 2: hasil[i][j] = jumlah dari x[i][k] * y[k][j].
    fn multiply(x: Mat2, y: Mat2) -> Mat2 {
        let mut result = [[0.0; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    result[i][j] += x[i][k] * y[k][j];
                }
            }
        }
        result
    }
    // Urutannya (A M) B: A mengalikan dari kiri, B dari kanan.
    multiply(multiply(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let tr = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let disc = tr * tr - 4.0 * det;
    if !disc.is_finite() || disc < -EPS {
        return None;
    }
    let sqrt_d = if disc.abs() <= EPS { 0.0 } else { disc.sqrt() };
    let l1 = 0.5 * (tr - sqrt_d);
    let l2 = 0.5 * (tr + sqrt_d);
    Some((l1, l2))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }
    let b00 = a[0][0] - lambda;
    let b01 = a[0][1];
    let b10 = a[1][0];
    let b11 = a[1][1] - lambda;
    let det_b = b00 * b11 - b01 * b10;
    let scale = a
        .iter()
        .flatten()
        .map(|x| x.abs())
        .fold(1.0_f64, f64::max)
        .max(lambda.abs());
    if det_b.abs() > EPS * scale * scale {
        return None;
    }
    let r0 = b00.hypot(b01);
    let r1 = b10.hypot(b11);
    if r0 <= EPS && r1 <= EPS {
        return Some([1.0, 0.0]);
    }
    if r0 >= r1 {
        Some([-b01, b00])
    } else {
        Some([-b11, b10])
    }
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !lambda.is_finite()
        || !tol.is_finite()
        || tol < 0.0
        || !v[0].is_finite()
        || !v[1].is_finite()
        || !a.iter().flatten().all(|x| x.is_finite())
    {
        return false;
    }
    let norm = v[0].hypot(v[1]);
    if !norm.is_finite() || norm <= EPS {
        return false;
    }
    let u = [v[0] / norm, v[1] / norm];
    let r0 = a[0][0] * u[0] + a[0][1] * u[1] - lambda * u[0];
    let r1 = a[1][0] * u[0] + a[1][1] * u[1] - lambda * u[1];
    r0.hypot(r1) <= tol
}

#[cfg(test)]
mod tests;
