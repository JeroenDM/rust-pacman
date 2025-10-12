pub struct Matrix<T>
where
    T: Clone + Copy + PartialEq,
{
    data: Vec<T>,
    nrows: usize,
    ncols: usize,
}

#[allow(dead_code)]
impl<T> Matrix<T>
where
    T: Clone + Copy + PartialEq,
{
    pub fn fill(nrows: usize, ncols: usize, init: T) -> Self {
        Self {
            data: vec![init; nrows * ncols],
            nrows,
            ncols,
        }
    }

    pub fn from_vec(nrows: usize, ncols: usize, v: Vec<T>) -> Self {
        Self {
            data: v,
            nrows,
            ncols,
        }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.nrows, self.ncols)
    }

    /// Concatenate all rows as one long vector.
    pub fn flatten(&self) -> Vec<T> {
        self.data.clone()
    }

    pub fn get(&self, row: usize, col: usize) -> T {
        self.data[row * self.ncols + col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: T) {
        self.data[row * self.ncols + col] = value;
    }

    pub fn find(&self, value: T) -> Option<(usize, usize)> {
        self.data
            .iter()
            .enumerate()
            .find(|(_, x)| **x == value)
            .map(|(idx, _)| div_rem(idx, self.ncols))
    }
}

fn div_rem(x: usize, y: usize) -> (usize, usize) {
    (x / y, x % y)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_create() {
        let m = Matrix::fill(3, 2, 1.0);
        assert_eq!(m.size(), (3, 2));
        assert_eq!(m.flatten(), vec![1.0; 3 * 2]);
    }

    #[test]
    fn test_indexing() {
        let mut m = Matrix::from_vec(3, 2, vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(m.size(), (3, 2));
        assert_eq!(m.get(0, 0), 1);
        assert_eq!(m.get(0, 1), 2);
        assert_eq!(m.get(1, 0), 3);
        assert_eq!(m.get(1, 1), 4);
        assert_eq!(m.get(2, 0), 5);
        assert_eq!(m.get(2, 1), 6);

        m.set(2, 1, 99);
        assert_eq!(m.get(2, 1), 99);
    }

    #[test]
    fn test_find() {
        let m = Matrix::from_vec(3, 2, vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(m.find(5), Some((2, 0)));
        assert_eq!(m.find(6), Some((2, 1)));
    }
}
