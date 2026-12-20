use crate::*;
use std::{cmp::Reverse, collections::BinaryHeap, f32::consts::SQRT_2, hash::Hash};

/// Clockwise
#[derive(Clone, Copy)]
pub enum MatrixRotation {
    D90,
    D180,
    D270,
}

#[derive(Clone, Copy)]
pub enum Flip {
    Horizontal,
    Vertical,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Connectivity {
    Orth,
    Eight,
}

impl Connectivity {
    pub const fn offsets(self) -> &'static [IVec2] {
        match self {
            Self::Orth => &Dir::ALL_VECTORS_ORTH,
            Self::Eight => &Dir::ALL_VECTORS,
        }
    }
}

/// What `convolve` reads for taps that fall outside the grid
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EdgeMode {
    Clamp,
    Wrap,
    Zero,
}

pub struct PathOptions {
    pub connectivity: Connectivity,
    /// Added on direction changes (greedy: uses the best-known parent's direction)
    pub turn_penalty: f32,
    pub diagonal_cost: f32, // default SQRT_2
    pub forbid_corner_cutting: bool,
    pub max_expansions: Option<u32>,
    /// Lower bound on `step_cost`; scales the heuristic. Keep <= the true minimum for optimal paths
    pub min_step_cost: f32,
}

impl Default for PathOptions {
    fn default() -> Self {
        Self {
            connectivity: Connectivity::Eight,
            turn_penalty: 0.0,
            diagonal_cost: SQRT_2,
            forbid_corner_cutting: true,
            max_expansions: None,
            min_step_cost: 1.0,
        }
    }
}

/// Concrete neighbour iterator for `stencil` (no dyn dispatch)
pub struct StencilNeighbours<'a, T> {
    cells: &'a [T],
    idxs: [u32; 8],
    len: u8,
    i: u8,
}

impl<'a, T> Iterator for StencilNeighbours<'a, T> {
    type Item = &'a T;
    #[inline]
    fn next(&mut self) -> Option<&'a T> {
        if self.i < self.len {
            let t = &self.cells[self.idxs[self.i as usize] as usize];
            self.i += 1;
            Some(t)
        } else {
            None
        }
    }
}

// ---- private helpers ----

/// Visits in-bounds neighbours of a flat index. wrapping_add_signed turns negatives into huge
/// values, so a single `< w` / `< h` compare rejects both underflow and overflow.
#[inline(always)]
fn for_each_neighbour(w: u32, h: u32, idx: u32, offsets: &[IVec2], mut f: impl FnMut(u32, UVec2)) {
    let (x, y) = (idx % w, idx / w);
    for o in offsets {
        let (nx, ny) = (x.wrapping_add_signed(o.x), y.wrapping_add_signed(o.y));
        if nx < w && ny < h {
            f(ny * w + nx, UVec2::new(nx, ny));
        }
    }
}

/// Non-negative f32 bit patterns sort like integers, so (cost, idx) packs into one u64 heap key
#[inline(always)]
fn pack(cost: f32, idx: u32) -> u64 {
    ((cost.to_bits() as u64) << 32) | idx as u64
}
#[inline(always)]
fn unpack(key: u64) -> (f32, u32) {
    (f32::from_bits((key >> 32) as u32), key as u32)
}

fn to_grid<T>(v: Vec<T>, size: UVec2) -> Grid<T> {
    Grid::from_elements(v, size).expect("element count matches size")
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

/// Recursive shadowcasting state (one octant per `cast` call tree)
struct Fov<B: Fn(i32, i32) -> bool> {
    cx: i32,
    cy: i32,
    w: i32,
    h: i32,
    radius: i32,
    r2: i32,
    visible: Vec<bool>,
    blocked: B, // out-of-bounds counts as blocking
}

impl<B: Fn(i32, i32) -> bool> Fov<B> {
    fn cast(&mut self, row: i32, mut start: f32, end: f32, xx: i32, xy: i32, yx: i32, yy: i32) {
        if start < end {
            return;
        }
        let mut new_start = start;
        for j in row..=self.radius {
            let (mut dx, dy) = (-j - 1, -j);
            let mut blocked = false;
            while dx <= 0 {
                dx += 1;
                let (x, y) = (self.cx + dx * xx + dy * xy, self.cy + dx * yx + dy * yy);
                let l_slope = (dx as f32 - 0.5) / (dy as f32 + 0.5);
                let r_slope = (dx as f32 + 0.5) / (dy as f32 - 0.5);
                if start < r_slope {
                    continue;
                }
                if end > l_slope {
                    break;
                }
                if dx * dx + dy * dy <= self.r2 && x >= 0 && y >= 0 && x < self.w && y < self.h {
                    self.visible[(y * self.w + x) as usize] = true;
                }
                let is_blocked = (self.blocked)(x, y);
                if blocked {
                    if is_blocked {
                        new_start = r_slope;
                    } else {
                        blocked = false;
                        start = new_start;
                    }
                } else if is_blocked && j < self.radius {
                    blocked = true;
                    self.cast(j + 1, start, l_slope, xx, xy, yx, yy);
                    new_start = r_slope;
                }
            }
            if blocked {
                break;
            }
        }
    }
}

/// Cache-blocked gather: out[y * dw + x] = src[src_index(x, y)]. Tiling keeps strided reads in L1.
fn gather<T: Clone>(
    src: &[T],
    dw: usize,
    dh: usize,
    src_index: impl Fn(usize, usize) -> usize,
) -> Vec<T> {
    const TILE: usize = 32;
    let mut out = src.to_vec(); // pre-fill; every slot is overwritten below
    for ty in (0..dh).step_by(TILE) {
        for tx in (0..dw).step_by(TILE) {
            for y in ty..(ty + TILE).min(dh) {
                for x in tx..(tx + TILE).min(dw) {
                    out[y * dw + x].clone_from(&src[src_index(x, y)]);
                }
            }
        }
    }
    out
}

#[inline]
fn resolve(c: i32, n: i32, mode: EdgeMode) -> Option<usize> {
    match mode {
        EdgeMode::Clamp => Some(c.clamp(0, n - 1) as usize),
        EdgeMode::Wrap => Some(c.rem_euclid(n) as usize),
        EdgeMode::Zero => (c >= 0 && c < n).then_some(c as usize),
    }
}

/// Separable 3x3 / plus-shaped morphology on row slices (auto-vectorises). Out-of-bounds neighbours are skipped.
fn morph<const DILATE: bool>(src: &[bool], w: usize, h: usize, conn: Connectivity) -> Vec<bool> {
    #[inline(always)]
    fn op<const D: bool>(a: bool, b: bool) -> bool {
        if D { a | b } else { a & b }
    }

    if w == 0 || h == 0 {
        return src.to_vec();
    }

    // horizontal pass: combine with left/right neighbours
    let mut tmp = src.to_vec();
    for (orow, irow) in tmp.chunks_exact_mut(w).zip(src.chunks_exact(w)) {
        for (o, &i) in orow[..w - 1].iter_mut().zip(&irow[1..]) {
            *o = op::<DILATE>(*o, i);
        }
        for (o, &i) in orow[1..].iter_mut().zip(&irow[..w - 1]) {
            *o = op::<DILATE>(*o, i);
        }
    }

    // vertical pass: Eight chains off the horizontal result (full 3x3); Orth reads the original (plus shape)
    let vsrc: &[bool] = if conn == Connectivity::Eight {
        &tmp
    } else {
        src
    };
    let mut out = tmp.clone();
    for y in 0..h {
        let orow = &mut out[y * w..(y + 1) * w];
        if y > 0 {
            for (o, &i) in orow.iter_mut().zip(&vsrc[(y - 1) * w..y * w]) {
                *o = op::<DILATE>(*o, i);
            }
        }
        if y + 1 < h {
            for (o, &i) in orow.iter_mut().zip(&vsrc[(y + 1) * w..(y + 2) * w]) {
                *o = op::<DILATE>(*o, i);
            }
        }
    }
    out
}
