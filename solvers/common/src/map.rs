/// A rectangular 2D grid stored as a single row-major `Vec`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Map<T> {
    data: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Map<T> {
    /// Builds a map from its rows. Panics if the rows don't all have the same length.
    pub fn new(rows: Vec<Vec<T>>) -> Self {
        let height = rows.len();
        let width = rows.first().map_or(0, Vec::len);
        let mut data = Vec::with_capacity(width * height);
        for (y, row) in rows.into_iter().enumerate() {
            assert_eq!(
                row.len(),
                width,
                "Map rows must all have the same length (row {y})"
            );
            data.extend(row);
        }
        Self {
            data,
            width,
            height,
        }
    }

    /// Builds a `width` x `height` map filled with `value`.
    pub fn filled(width: usize, height: usize, value: T) -> Self
    where
        T: Clone,
    {
        Self {
            data: vec![value; width * height],
            width,
            height,
        }
    }

    /// Parses a grid of bytes, one line per row, mapping each byte with `f`.
    pub fn parse_bytes(input: &str, f: impl FnMut(u8) -> T) -> Self {
        let width = input.lines().next().map_or(0, str::len);
        let data: Vec<T> = input
            .lines()
            .inspect(|l| assert_eq!(l.len(), width, "Map rows must all have the same length"))
            .flat_map(str::bytes)
            .map(f)
            .collect();
        let height = if width == 0 { 0 } else { data.len() / width };
        Self {
            data,
            width,
            height,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    #[inline]
    pub fn contains(&self, pos: Vec2) -> bool {
        // Negative coordinates wrap to huge values and fail the comparison.
        (pos.x as u64) < self.width as u64 && (pos.y as u64) < self.height as u64
    }

    #[inline]
    fn offset(&self, pos: Vec2) -> Option<usize> {
        self.contains(pos)
            .then(|| pos.y as usize * self.width + pos.x as usize)
    }

    #[inline]
    fn pos_of(&self, offset: usize) -> Vec2 {
        vec2((offset % self.width) as i64, (offset / self.width) as i64)
    }

    #[inline]
    pub fn get(&self, pos: Vec2) -> Option<&T> {
        self.data.get(self.offset(pos)?)
    }

    #[inline]
    pub fn get_mut(&mut self, pos: Vec2) -> Option<&mut T> {
        let i = self.offset(pos)?;
        self.data.get_mut(i)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Vec2, &T)> {
        self.rows().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, val)| (vec2(x as i64, y as i64), val))
        })
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Vec2, &mut T)> {
        let width = self.width.max(1);
        self.data
            .chunks_exact_mut(width)
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter_mut()
                    .enumerate()
                    .map(move |(x, val)| (vec2(x as i64, y as i64), val))
            })
    }

    /// Positions of all cells matching `pred`.
    pub fn positions<'a>(
        &'a self,
        mut pred: impl FnMut(&T) -> bool + 'a,
    ) -> impl Iterator<Item = Vec2> + 'a {
        self.data
            .iter()
            .enumerate()
            .filter(move |(_, v)| pred(v))
            .map(|(i, _)| self.pos_of(i))
    }

    /// Iterates over the rows, as slices.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[T]> + DoubleEndedIterator {
        // `max(1)` keeps `chunks_exact` from panicking on an empty map.
        self.data.chunks_exact(self.width.max(1))
    }

    /// The cells, in row-major order.
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    pub fn iter_from_point(
        &self,
        start: Vec2,
        direction: Vec2,
    ) -> impl Iterator<Item = (Vec2, &T)> {
        let mut current = start;
        std::iter::from_fn(move || {
            let value = self.get(current)?;
            let pos = current;
            current = current + direction;
            Some((pos, value))
        })
    }

    pub fn eight_adjacent_iter(&self, pos: Vec2) -> impl Iterator<Item = &T> {
        self.eight_adjacent_pos_iter(pos).map(|p| &self[p])
    }

    pub fn eight_adjacent_pos_iter(&self, pos: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        // Same order as before: row above, left, right, row below.
        [
            Vec2::NORTH_WEST,
            Vec2::NORTH,
            Vec2::NORTH_EAST,
            Vec2::WEST,
            Vec2::EAST,
            Vec2::SOUTH_WEST,
            Vec2::SOUTH,
            Vec2::SOUTH_EAST,
        ]
        .into_iter()
        .map(move |d| pos + d)
        .filter(|&p| self.contains(p))
    }

    pub fn four_adjacent_iter(&self, pos: Vec2) -> impl Iterator<Item = &T> {
        pos.four_adjacent_iter().filter_map(|p| self.get(p))
    }

    pub fn four_adjacent_pos_iter(&self, pos: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        pos.four_adjacent_iter().filter(|&p| self.contains(p))
    }

    pub fn len(&self) -> usize {
        self.width() * self.height()
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Map<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows() {
            for c in row {
                write!(f, "{}", c)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<T> std::ops::Index<Vec2> for Map<T> {
    type Output = T;

    #[inline]
    fn index(&self, pos: Vec2) -> &Self::Output {
        match self.offset(pos) {
            Some(i) => &self.data[i],
            None => panic!("{pos} out of {}x{} map", self.width, self.height),
        }
    }
}

impl<T> std::ops::IndexMut<Vec2> for Map<T> {
    #[inline]
    fn index_mut(&mut self, pos: Vec2) -> &mut Self::Output {
        match self.offset(pos) {
            Some(i) => &mut self.data[i],
            None => panic!("{pos} out of {}x{} map", self.width, self.height),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Vec2 {
    pub x: i64,
    pub y: i64,
}

pub fn vec2(x: impl Into<i64>, y: impl Into<i64>) -> Vec2 {
    Vec2 {
        x: x.into(),
        y: y.into(),
    }
}

impl Vec2 {
    pub const EAST: Self = Vec2 { x: 1, y: 0 };
    pub const SOUTH_EAST: Self = Vec2 { x: 1, y: 1 };
    pub const SOUTH: Self = Vec2 { x: 0, y: 1 };
    pub const SOUTH_WEST: Self = Vec2 { x: -1, y: 1 };
    pub const WEST: Self = Vec2 { x: -1, y: 0 };
    pub const NORTH_WEST: Self = Vec2 { x: -1, y: -1 };
    pub const NORTH: Self = Vec2 { x: 0, y: -1 };
    pub const NORTH_EAST: Self = Vec2 { x: 1, y: -1 };

    pub fn directions() -> [Vec2; 8] {
        [
            Vec2::EAST,
            Vec2::SOUTH_EAST,
            Vec2::SOUTH,
            Vec2::SOUTH_WEST,
            Vec2::WEST,
            Vec2::NORTH_WEST,
            Vec2::NORTH,
            Vec2::NORTH_EAST,
        ]
    }

    pub fn rotate(self, angle: f32) -> Self {
        let x = self.x as f32;
        let y = self.y as f32;
        let x_rotated = (x * angle.cos()) - (y * angle.sin());
        let y_rotated = (y * angle.cos()) + (x * angle.sin());
        vec2(x_rotated as i64, y_rotated as i64)
    }

    pub fn rotate_90_cw(self) -> Self {
        vec2(self.y, -self.x)
    }

    pub fn rotate_90_ccw(self) -> Self {
        vec2(-self.y, self.x)
    }

    pub fn square_norm(&self) -> i64 {
        self.x * self.x + self.y * self.y
    }

    pub fn four_adjacent_iter(&self) -> impl Iterator<Item = Vec2> {
        let x = self.x;
        let y = self.y;
        [
            // Above
            vec2(x, y - 1),
            // Left
            vec2(x - 1, y),
            // Right
            vec2(x + 1, y),
            // Bellow
            vec2(x, y + 1),
        ]
        .into_iter()
    }

    pub fn scalar(self, other: Self) -> i64 {
        self.x * other.x + self.y * other.y
    }
}

impl std::fmt::Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Self) -> Self::Output {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Add<i64> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: i64) -> Self::Output {
        Vec2 {
            x: self.x + rhs,
            y: self.y + rhs,
        }
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Sub<i64> for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: i64) -> Self::Output {
        Vec2 {
            x: self.x - rhs,
            y: self.y - rhs,
        }
    }
}

impl std::ops::Sub<Vec2> for i64 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Self::Output {
        Vec2 {
            x: self - rhs.x,
            y: self - rhs.y,
        }
    }
}

impl std::ops::Mul<Vec2> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Self::Output {
        Vec2 {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl std::ops::Mul<i64> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: i64) -> Self::Output {
        Vec2 {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::Mul<Vec2> for i64 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Self::Output {
        rhs.mul(self)
    }
}

impl std::ops::Div<i64> for Vec2 {
    type Output = Vec2;

    fn div(self, rhs: i64) -> Self::Output {
        Vec2 {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl std::ops::Div<Vec2> for i64 {
    type Output = Vec2;

    fn div(self, rhs: Vec2) -> Self::Output {
        rhs.div(self)
    }
}

impl std::iter::Sum for Vec2 {
    fn sum<I: Iterator<Item = Vec2>>(iter: I) -> Self {
        iter.fold(Vec2::default(), |acc, v| acc + v)
    }
}
