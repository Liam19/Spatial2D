use crate::*;

/// MAYBE
pub trait Line {
    fn start(&self) -> UVec2;
    fn end(&self) -> UVec2;
    fn positions(&self) -> impl Iterator<Item = UVec2>;
    fn positions_inner(&self) -> impl Iterator<Item = UVec2>;

    fn length(&self) -> f32;
    fn length_manhattan(&self) -> u32;
    fn length_chebyshev(&self) -> u32;

    fn angle(&self) -> f32;

    fn bounding_rect(&self) -> Rect<u32>;
}

/// Allocation-free Bresenham (all octants)
struct Bresenham {
    p: IVec2,
    end: IVec2,
    dx: i32,
    dy: i32,
    sx: i32,
    sy: i32,
    err: i32,
    done: bool,
}

impl Bresenham {
    fn new(a: IVec2, b: IVec2) -> Self {
        let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
        Self {
            p: a,
            end: b,
            dx,
            dy,
            sx: if a.x < b.x { 1 } else { -1 },
            sy: if a.y < b.y { 1 } else { -1 },
            err: dx + dy,
            done: false,
        }
    }
}

impl Iterator for Bresenham {
    type Item = IVec2;
    #[inline]
    fn next(&mut self) -> Option<IVec2> {
        if self.done {
            return None;
        }
        let cur = self.p;
        if cur == self.end {
            self.done = true;
        } else {
            let e2 = 2 * self.err;
            if e2 >= self.dy {
                self.err += self.dy;
                self.p.x += self.sx;
            }
            if e2 <= self.dx {
                self.err += self.dx;
                self.p.y += self.sy;
            }
        }
        Some(cur)
    }
}

// /// Bresenham, lazily clipped to the grid (endpoints may be outside)
// fn line(&self, from: UVec2, to: UVec2) -> impl Iterator<Item = UVec2> {
//     let (w, h) = (self.size().x as i32, self.size().y as i32);
//     Bresenham::new(from.as_ivec2(), to.as_ivec2())
//         .filter_map(move |p| (p.x >= 0 && p.y >= 0 && p.x < w && p.y < h).then(|| p.as_uvec2()))
// }
