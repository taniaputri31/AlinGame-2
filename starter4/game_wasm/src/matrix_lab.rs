pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }
        let mut result = Matrix::new(self.rows, rhs.cols, vec![0.0; self.rows * rhs.cols]);
        for i in 0..self.rows {
            for j  in 0..rhs.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(i, k) * rhs.get(k, j);
                }
                result.set(i, j, sum);
            }
        }
        Some(result)
    }
    pub fn transpose(&self) -> Matrix {
        let mut result = Matrix::new(self.cols, self.rows, vec![0.0; self.rows * self.cols]);
        for i in 0..self.rows {
            for j in 0..self.cols {
                result.set(j, i, self.get(i, j));
            }
        }
        result
    }
    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut det = 1.0;
        for col in 0..n {
            let mut pivot = col;
            for r in (col + 1)..n {
                if a.get(r, col).abs() > a.get(pivot, col).abs() {
                    pivot = r;
                }
            }
            if a.get(pivot, col).abs() <= EPS {
                return Some(0.0);
            }
            if pivot != col {
                for c in 0..n {
                    let tmp = a.get(col, c);
                    a.set(col, c, a.get(pivot, c));
                    a.set(pivot, c, tmp);
                }
                det = -det;
            }
            let p = a.get(col, col);
            det *= p;
            for r in (col + 1)..n {
                let factor = a.get(r, col) / p;
                for c in col..n {
                    a.set(r, c, a.get(r, c) - factor * a.get(col, c));
                }
            }
        }
        Some(det)
    }

    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut inv = Matrix::new(n, n, vec![0.0; n * n]);
        for i in 0..n {
            inv.set(i, i, 1.0);
        }
        for col in 0..n {
            let mut pivot = col;
            for r in (col + 1)..n {
                if a.get(r, col).abs() > a.get(pivot, col).abs() {
                    pivot = r;
                }
            }
            if a.get(pivot, col).abs() <= EPS {
                return None;
            }
            if pivot != col {
                for c in 0..n {
                    let t = a.get(col, c);
                    a.set(col, c, a.get(pivot, c));
                    a.set(pivot, c, t);
                    let t = inv.get(col, c);
                    inv.set(col, c, inv.get(pivot, c));
                    inv.set(pivot, c, t);
                }
            }
            let p = a.get(col, col);
            for c in 0..n {
                a.set(col, c, a.get(col, c) / p);
                inv.set(col, c, inv.get(col, c) / p);
            }
            for r in 0..n {
                if r != col {
                    let factor = a.get(r, col);
                    if factor != 0.0 {
                        for c in 0..n {
                            a.set(r, c, a.get(r, c) - factor * a.get(col, c));
                            inv.set(r, c, inv.get(r, c) - factor * inv.get(col, c));
                        }
                    }
                }
            }
        }
        Some(inv)
    }
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let mut m = self.clone();
        let (pivots, _, _) = reduce(&mut m, self.cols);
        let rank = pivots.len();
        (rank, self.cols - rank)
    }
}

/// Reduksi baris (Gauss-Jordan) pada `limit` kolom pertama.
/// Mengembalikan kolom pivot, jumlah pertukaran baris, dan hasil kali semua pivot
/// (sebelum baris dibagi pivotnya). Dipakai oleh determinan, invers, rank, dan SPL.
fn reduce(m: &mut Matrix, limit: usize) -> (Vec<usize>, usize, f64) {
    let mut pivots = Vec::new();
    let mut swaps = 0;
    let mut product = 1.0;
    let mut row = 0;
    for col in 0..limit {
        if row == m.rows {
            break;
        }
        // Pilih baris dengan nilai mutlak terbesar di kolom ini agar hitungan stabil.
        let mut best = row;
        for r in row + 1..m.rows {
            if m.get(r, col).abs() > m.get(best, col).abs() {
                best = r;
            }
        }
        if m.get(best, col).abs() <= EPS {
            continue; // kolom ini tidak punya pivot
        }
        if best != row {
            for c in 0..m.cols {
                let tmp = m.get(row, c);
                m.set(row, c, m.get(best, c));
                m.set(best, c, tmp);
            }
            swaps += 1;
        }
        // Jadikan pivot bernilai 1.
        let pivot = m.get(row, col);
        product *= pivot;
        for c in 0..m.cols {
            m.set(row, c, m.get(row, c) / pivot);
        }
        // Nolkan kolom ini pada semua baris lain.
        for r in 0..m.rows {
            if r != row {
                let factor = m.get(r, col);
                for c in 0..m.cols {
                    m.set(r, c, m.get(r, c) - factor * m.get(row, c));
                }
            }
        }
        pivots.push(col);
        row += 1;
    }
    (pivots, swaps, product)
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    assert_eq!(a.rows, b.len(), "jumlah elemen b harus sama dengan jumlah baris A");
    let n = a.cols;
    // Matriks augmented [A | b].
    let mut augmented = Matrix::new(a.rows, n + 1, vec![0.0; a.rows * (n + 1)]);
    for i in 0..a.rows {
        for j in 0..n {
            augmented.set(i, j, a.get(i, j));
        }
        augmented.set(i, n, b[i]);
    }
    let (pivots, _, _) = reduce(&mut augmented, n);
    // Baris tanpa pivot yang ruas kanannya bukan nol berarti 0 = bilangan bukan nol.
    for r in pivots.len()..a.rows {
        if augmented.get(r, n).abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }
    if pivots.len() == n {
        NonHomogenSolution::Unique((0..n).map(|i| augmented.get(i, n)).collect())
    } else {
        NonHomogenSolution::Infinite
    }
}

pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let n = a.cols;
    let mut m = a.clone();
    let (pivots, _, _) = reduce(&mut m, n);
    // Cari kolom pertama yang bukan kolom pivot (variabel bebas).
    let Some(free) = (0..n).find(|c| !pivots.contains(c)) else {
        return HomogenSolution::TrivialOnly;
    };
    // Variabel bebas = 1, variabel pivot = -(entri baris pivot di kolom bebas).
    let mut v = vec![0.0; n];
    v[free] = 1.0;
    for (row, &pivot_col) in pivots.iter().enumerate() {
        v[pivot_col] = -m.get(row, free);
    }
    HomogenSolution::NonTrivial(v)
}

pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests;
