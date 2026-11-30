use std::fmt;
use std::iter::Sum;
use std::ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub};

trait Scalar: Copy + PartialEq + fmt::Display + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> + Sum {
    const ZERO: Self;
    const ONE: Self;
    fn is_zero(self) -> bool;
    fn magnitude(self) -> f64;
}
impl Scalar for f64 {
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;
    fn is_zero(self) -> bool {
        self.abs() < 1e-12
    }
    fn magnitude(self) -> f64 {
        self.abs()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fraction {
    numerator: i128,
    denominator: i128,
}
impl Fraction {
    fn new(numerator: i128, denominator: i128) -> Fraction {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs() } else { gcd(b, a % b) }
        }
        let divisor = gcd(numerator, denominator).max(1) * denominator.signum().abs().max(1) * if denominator < 0 { -1 } else { 1 };
        Fraction { numerator: numerator / divisor, denominator: denominator / divisor }
    }
}
impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = if self.denominator == 1 { self.numerator.to_string() } else { format!("{}/{}", self.numerator, self.denominator) };
        f.pad(&text)
    }
}
impl Add for Fraction {
    type Output = Fraction;
    fn add(self, o: Fraction) -> Fraction {
        Fraction::new(self.numerator * o.denominator + o.numerator * self.denominator, self.denominator * o.denominator)
    }
}
impl Sub for Fraction {
    type Output = Fraction;
    fn sub(self, o: Fraction) -> Fraction {
        self + -o
    }
}
impl Mul for Fraction {
    type Output = Fraction;
    fn mul(self, o: Fraction) -> Fraction {
        Fraction::new(self.numerator * o.numerator, self.denominator * o.denominator)
    }
}
impl Div for Fraction {
    type Output = Fraction;
    fn div(self, o: Fraction) -> Fraction {
        Fraction::new(self.numerator * o.denominator, self.denominator * o.numerator)
    }
}
impl Neg for Fraction {
    type Output = Fraction;
    fn neg(self) -> Fraction {
        Fraction { numerator: -self.numerator, denominator: self.denominator }
    }
}
impl Sum for Fraction {
    fn sum<I: Iterator<Item = Fraction>>(iter: I) -> Fraction {
        iter.fold(Fraction::ZERO, Add::add)
    }
}
impl Scalar for Fraction {
    const ZERO: Fraction = Fraction { numerator: 0, denominator: 1 };
    const ONE: Fraction = Fraction { numerator: 1, denominator: 1 };
    fn is_zero(self) -> bool {
        self.numerator == 0
    }
    fn magnitude(self) -> f64 {
        (self.numerator as f64 / self.denominator as f64).abs()
    }
}
#[derive(Debug, Clone, PartialEq)]
struct Matrix<T> {
    rows: usize,
    columns: usize,
    cells: Vec<T>,
}
#[derive(Debug, PartialEq)]
enum MatrixError {
    Shape { left: (usize, usize), right: (usize, usize) },
    NotSquare(usize, usize),
    Singular,
}
impl<T: Scalar> Matrix<T> {
    fn from_fn(rows: usize, columns: usize, f: impl Fn(usize, usize) -> T) -> Matrix<T> {
        Matrix { rows, columns, cells: (0..rows * columns).map(|i| f(i / columns, i % columns)).collect() }
    }
    fn identity(size: usize) -> Matrix<T> {
        Self::from_fn(size, size, |r, c| if r == c { T::ONE } else { T::ZERO })
    }
    fn transpose(&self) -> Matrix<T> {
        Self::from_fn(self.columns, self.rows, |r, c| self[(c, r)])
    }
    fn row(&self, r: usize) -> &[T] {
        &self.cells[r * self.columns..(r + 1) * self.columns]
    }
    fn multiply(&self, other: &Matrix<T>) -> Result<Matrix<T>, MatrixError> {
        if self.columns != other.rows {
            return Err(MatrixError::Shape { left: (self.rows, self.columns), right: (other.rows, other.columns) });
        }
        Ok(Self::from_fn(self.rows, other.columns, |r, c| self.row(r).iter().enumerate().map(|(k, v)| *v * other[(k, c)]).sum()))
    }
    fn eliminate(&self, mut right: Matrix<T>) -> Result<(T, Matrix<T>), MatrixError> {
        if self.rows != self.columns {
            return Err(MatrixError::NotSquare(self.rows, self.columns));
        }
        let mut left = self.clone();
        let mut determinant = T::ONE;
        for pivot in 0..self.rows {
            let best = (pivot..self.rows).max_by(|a, b| left[(*a, pivot)].magnitude().total_cmp(&left[(*b, pivot)].magnitude())).unwrap_or(pivot);
            if left[(best, pivot)].is_zero() {
                return Err(MatrixError::Singular);
            }
            if best != pivot {
                for c in 0..self.columns {
                    left.cells.swap(pivot * self.columns + c, best * self.columns + c);
                }
                for c in 0..right.columns {
                    right.cells.swap(pivot * right.columns + c, best * right.columns + c);
                }
                determinant = -determinant;
            }
            let divisor = left[(pivot, pivot)];
            determinant = determinant * divisor;
            for c in 0..self.columns {
                left[(pivot, c)] = left[(pivot, c)] / divisor;
            }
            for c in 0..right.columns {
                right[(pivot, c)] = right[(pivot, c)] / divisor;
            }
            for r in (0..self.rows).filter(|r| *r != pivot) {
                let factor = left[(r, pivot)];
                if factor.is_zero() {
                    continue;
                }
                for c in 0..self.columns {
                    left[(r, c)] = left[(r, c)] - factor * left[(pivot, c)];
                }
                for c in 0..right.columns {
                    right[(r, c)] = right[(r, c)] - factor * right[(pivot, c)];
                }
            }
        }
        Ok((determinant, right))
    }
    fn inverse(&self) -> Result<Matrix<T>, MatrixError> {
        self.eliminate(Self::identity(self.rows)).map(|(_, inverse)| inverse)
    }
    fn determinant(&self) -> Result<T, MatrixError> {
        match self.eliminate(Self::from_fn(self.rows, 0, |_, _| T::ZERO)) {
            Ok((determinant, _)) => Ok(determinant),
            Err(MatrixError::Singular) => Ok(T::ZERO),
            Err(other) => Err(other),
        }
    }
    fn trace(&self) -> T {
        (0..self.rows.min(self.columns)).map(|i| self[(i, i)]).sum()
    }
}
impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T {
        &self.cells[r * self.columns + c]
    }
}
impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        &mut self.cells[r * self.columns + c]
    }
}
impl<T: Scalar> Add for &Matrix<T> {
    type Output = Matrix<T>;
    fn add(self, other: &Matrix<T>) -> Matrix<T> {
        Matrix::from_fn(self.rows, self.columns, |r, c| self[(r, c)] + other[(r, c)])
    }
}
impl<T: Scalar> Mul<T> for &Matrix<T> {
    type Output = Matrix<T>;
    fn mul(self, factor: T) -> Matrix<T> {
        Matrix::from_fn(self.rows, self.columns, |r, c| self[(r, c)] * factor)
    }
}
impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let texts: Vec<String> = self.cells.iter().map(|v| match f.precision() {
            Some(p) => format!("{v:.p$}"),
            None => v.to_string(),
        }).collect();
        let width = texts.iter().map(|t| t.chars().count()).max().unwrap_or(1);
        for row in texts.chunks(self.columns.max(1)) {
            writeln!(f, "[{}]", row.iter().map(|t| format!("{t:>width$}")).collect::<Vec<_>>().join("  "))?;
        }
        Ok(())
    }
}

fn report<T: Scalar + fmt::Debug>(m: &Matrix<T>, precision: Option<usize>) -> String {
    let show = |m: &Matrix<T>| match precision {
        Some(p) => format!("{m:.p$}"),
        None => format!("{m}"),
    };
    let mut out = format!("A =\n{}Aᵀ =\n{}trace {}\n", show(m), show(&m.transpose()), m.trace());
    out.push_str(&match m.determinant() {
        Ok(d) => format!("det {d}\n"),
        Err(e) => format!("det: {e:?}\n"),
    });
    match m.inverse() {
        Ok(inverse) => {
            let product = m.multiply(&inverse);
            out.push_str(&format!("A⁻¹ =\n{}A·A⁻¹ =\n{}", show(&inverse), product.as_ref().map_or_else(|e| format!("{e:?}\n"), |p| show(p))));
            let twice = &(m + &inverse) * (T::ONE + T::ONE);
            out.push_str(&format!("2(A + A⁻¹) =\n{}", show(&twice)));
        }
        Err(e) => out.push_str(&format!("no inverse: {e:?}\n")),
    }
    out.push_str(&format!("A·Aᵀ: {:?}\n", m.multiply(&m.transpose()).map(|p| p.trace())));
    out.push_str(&format!("A·A: {:?}\n", m.multiply(m).map(|p| (p.rows, p.columns, p.cells.first().copied()))));
    out
}

pub fn run(x: i32) -> String {
    let s = x.rem_euclid(9) as i128 + 1;
    match x.rem_euclid(8) {
        0 => report(&Matrix::from_fn(3, 3, |r, c| ((r * 3 + c) as f64 + s as f64).powi(2) % 7.0 - 3.0), Some(4)),
        1 => report(&Matrix::from_fn(3, 3, |r, c| Fraction::new((r as i128 * 3 + c as i128 + s).pow(2) % 7 - 3, 1)), None),
        2 => report(&Matrix::from_fn(4, 4, |r, c| Fraction::new(1, (r + c) as i128 + s)), None),
        3 => report(&Matrix::from_fn(5, 5, |r, c| 1.0 / ((r + c) as f64 + s as f64)), Some(6)),
        4 => report(&Matrix::from_fn(3, 3, |r, c| Fraction::new((r * c) as i128 * s, 2)), None),
        5 => report(&Matrix::from_fn(2, 3, |r, c| (r as f64 - c as f64) * 1.5 + s as f64), Some(2)),
        6 => report(&Matrix::from_fn(6, 6, |r, c| Fraction::new(if r == c { s + 2 } else { ((r * 7 + c * 3) % 5) as i128 - 2 }, (c % 3) as i128 + 1)), None),
        _ => report(&Matrix::from_fn(8, 8, |r, c| ((r * 8 + c) as f64 * 0.37 + s as f64).sin() + if r == c { 4.0 } else { 0.0 }), Some(5)),
    }
}
