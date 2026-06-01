use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Point {
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Movement {
    Four,
    Eight,
}

#[derive(Clone, Debug)]
pub struct GridMap {
    pub name: String,
    pub width: usize,
    pub height: usize,
    cells: Vec<Tile>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tile {
    Passable,
    Blocked,
}

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min_x: usize,
    pub max_x: usize,
    pub min_y: usize,
    pub max_y: usize,
}

impl Bounds {
    pub fn contains(self, p: Point) -> bool {
        p.x >= self.min_x && p.x <= self.max_x && p.y >= self.min_y && p.y <= self.max_y
    }

    pub fn around_path(path: &[Point], radius: usize, width: usize, height: usize) -> Option<Self> {
        let first = path.first()?;
        let mut min_x = first.x;
        let mut max_x = first.x;
        let mut min_y = first.y;
        let mut max_y = first.y;
        for p in path {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        Some(Self {
            min_x: min_x.saturating_sub(radius),
            max_x: (max_x + radius).min(width.saturating_sub(1)),
            min_y: min_y.saturating_sub(radius),
            max_y: (max_y + radius).min(height.saturating_sub(1)),
        })
    }
}

impl GridMap {
    pub fn new(
        name: impl Into<String>,
        width: usize,
        height: usize,
        rows: &[String],
    ) -> Result<Self, String> {
        if rows.len() != height {
            return Err(format!("expected {height} map rows, got {}", rows.len()));
        }
        let mut cells = Vec::with_capacity(width * height);
        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != width {
                return Err(format!(
                    "row {y} has width {}, expected {width}",
                    row.chars().count()
                ));
            }
            for ch in row.chars() {
                cells.push(match ch {
                    '.' | 'G' | 'S' | 'W' => Tile::Passable,
                    '@' | 'O' | 'T' => Tile::Blocked,
                    other => return Err(format!("unsupported map tile {other:?}")),
                });
            }
        }
        Ok(Self {
            name: name.into(),
            width,
            height,
            cells,
        })
    }

    pub fn in_bounds(&self, p: Point) -> bool {
        p.x < self.width && p.y < self.height
    }

    pub fn passable(&self, p: Point) -> bool {
        self.in_bounds(p) && self.cells[self.index(p)] == Tile::Passable
    }

    pub fn index(&self, p: Point) -> usize {
        p.y * self.width + p.x
    }

    pub fn point(&self, index: usize) -> Point {
        Point {
            x: index % self.width,
            y: index / self.width,
        }
    }

    pub fn neighbors(
        &self,
        p: Point,
        movement: Movement,
        bounds: Option<Bounds>,
    ) -> Vec<(Point, f64)> {
        let directions: &[(isize, isize)] = match movement {
            Movement::Four => &[(1, 0), (-1, 0), (0, 1), (0, -1)],
            Movement::Eight => &[
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ],
        };
        let mut out = Vec::with_capacity(directions.len());
        for (dx, dy) in directions {
            let Some(nx) = p.x.checked_add_signed(*dx) else {
                continue;
            };
            let Some(ny) = p.y.checked_add_signed(*dy) else {
                continue;
            };
            let next = Point::new(nx, ny);
            if !self.passable(next) || bounds.is_some_and(|b| !b.contains(next)) {
                continue;
            }
            if *dx != 0 && *dy != 0 {
                let side_a = Point::new(nx, p.y);
                let side_b = Point::new(p.x, ny);
                if !self.passable(side_a) || !self.passable(side_b) {
                    continue;
                }
            }
            let cost = if *dx != 0 && *dy != 0 {
                std::f64::consts::SQRT_2
            } else {
                1.0
            };
            out.push((next, cost));
        }
        out
    }

    pub fn path_cost(&self, path: &[Point], movement: Movement) -> Option<f64> {
        let mut cost = 0.0;
        for pair in path.windows(2) {
            let from = pair[0];
            let to = pair[1];
            let step = self
                .neighbors(from, movement, None)
                .into_iter()
                .find_map(|(p, c)| (p == to).then_some(c))?;
            cost += step;
        }
        Some(cost)
    }

    pub fn path_valid(&self, path: &[Point], movement: Movement) -> bool {
        !path.is_empty() && self.path_cost(path, movement).is_some()
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}
