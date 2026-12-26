use crate::*;

use std::iter::{FusedIterator, StepBy};

#[derive(Clone, Debug)]
pub struct OffsetPositions<'a> {
    offsets: std::slice::Iter<'a, IVec2>,
    pos: UVec2,
    size: UVec2,
}

impl<'a> OffsetPositions<'a> {
    pub(crate) fn new(pos: UVec2, size: UVec2, offsets: &'a [IVec2]) -> Self {
        Self {
            offsets: offsets.iter(),
            pos,
            size,
        }
    }
}

#[inline]
fn offset_in(size: UVec2, pos: UVec2, o: IVec2) -> Option<UVec2> {
    let p = UVec2::new(
        pos.x.checked_add_signed(o.x)?,
        pos.y.checked_add_signed(o.y)?,
    );

    (p.x < size.x && p.y < size.y).then_some(p)
}

impl Iterator for OffsetPositions<'_> {
    type Item = UVec2;

    #[inline]
    fn next(&mut self) -> Option<UVec2> {
        let (size, pos) = (self.size, self.pos);

        self.offsets.find_map(|&o| offset_in(size, pos, o))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.offsets.len()))
    }

    // Keeps for_each, sum, count etc. as a tight loop over the slice
    #[inline]
    fn fold<B, F: FnMut(B, UVec2) -> B>(self, init: B, mut f: F) -> B {
        let Self { offsets, pos, size } = self;

        offsets.fold(init, |acc, &o| match offset_in(size, pos, o) {
            Some(p) => f(acc, p),
            None => acc,
        })
    }
}

impl FusedIterator for OffsetPositions<'_> {}

#[derive(Clone, Debug)]
pub struct WrappingPositions<'a> {
    offsets: std::slice::Iter<'a, IVec2>,
    pos: IVec2,
    size: IVec2,
}

impl<'a> WrappingPositions<'a> {
    pub(crate) fn new(pos: UVec2, size: UVec2, offsets: &'a [IVec2]) -> Self {
        Self {
            offsets: offsets.iter(),
            pos: pos.as_ivec2(),
            size: size.as_ivec2(),
        }
    }
}

impl Iterator for WrappingPositions<'_> {
    type Item = UVec2;

    #[inline]
    fn next(&mut self) -> Option<UVec2> {
        let &o = self.offsets.next()?;

        Some((self.pos + o).rem_euclid(self.size).as_uvec2())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.offsets.size_hint()
    }

    #[inline]
    fn fold<B, F: FnMut(B, UVec2) -> B>(self, init: B, mut f: F) -> B {
        let Self { offsets, pos, size } = self;

        offsets.fold(init, |acc, &o| {
            f(acc, (pos + o).rem_euclid(size).as_uvec2())
        })
    }
}

impl ExactSizeIterator for WrappingPositions<'_> {}
impl FusedIterator for WrappingPositions<'_> {}

// ---- Radius ----

/// Row-major walk over a rectangle, shared by both radius iterators
#[derive(Clone, Debug)]
struct Block {
    x: Range<i32>,
    full_x: Range<i32>,
    y: Range<i32>,
    row: i32,
}

impl Block {
    fn new(full_x: Range<i32>, y: Range<i32>) -> Self {
        Self {
            x: 0..0,
            full_x,
            y,
            row: 0,
        }
    }
}

impl Iterator for Block {
    type Item = IVec2;

    #[inline]
    fn next(&mut self) -> Option<IVec2> {
        loop {
            if let Some(x) = self.x.next() {
                return Some(IVec2::new(x, self.row));
            }

            self.row = self.y.next()?;
            self.x = self.full_x.clone();
        }
    }

    #[inline]
    fn fold<B, F: FnMut(B, IVec2) -> B>(self, init: B, mut f: F) -> B {
        let Self { x, full_x, y, row } = self;
        let mut acc = x.fold(init, |acc, x| f(acc, IVec2::new(x, row)));

        for row in y {
            acc = full_x
                .clone()
                .fold(acc, |acc, x| f(acc, IVec2::new(x, row)));
        }
        acc
    }
}

#[inline]
fn in_circle(d: IVec2, r_sq: f32) -> bool {
    d != IVec2::ZERO && ((d.x * d.x + d.y * d.y) as f32) <= r_sq
}

#[derive(Clone, Debug)]
pub struct RadiusPositions {
    cells: Block,
    center: IVec2,
    r_sq: f32,
}

impl RadiusPositions {
    pub(crate) fn new(pos: UVec2, size: UVec2, radius: f32) -> Self {
        let (p, s, r) = (pos.as_ivec2(), size.as_ivec2(), radius as i32);
        let span = |c: i32, len: i32| {
            c.saturating_sub(r).max(0)..c.saturating_add(r).saturating_add(1).min(len)
        };

        Self {
            cells: Block::new(span(p.x, s.x), span(p.y, s.y)),
            center: p,
            r_sq: radius * radius,
        }
    }
}

impl Iterator for RadiusPositions {
    type Item = UVec2;

    #[inline]
    fn next(&mut self) -> Option<UVec2> {
        let (center, r_sq) = (self.center, self.r_sq);

        self.cells
            .find(|&p| in_circle(p - center, r_sq))
            .map(|p| p.as_uvec2())
    }

    #[inline]
    fn fold<B, F: FnMut(B, UVec2) -> B>(self, init: B, mut f: F) -> B {
        let Self {
            cells,
            center,
            r_sq,
        } = self;

        cells.fold(init, |acc, p| {
            if in_circle(p - center, r_sq) {
                f(acc, p.as_uvec2())
            } else {
                acc
            }
        })
    }
}

impl FusedIterator for RadiusPositions {}

#[derive(Clone, Debug)]
pub struct RadiusWrappingPositions {
    offsets: Block,
    pos: IVec2,
    size: IVec2,
    r_sq: f32,
}

impl RadiusWrappingPositions {
    pub(crate) fn new(pos: UVec2, size: UVec2, radius: f32) -> Self {
        let size = size.as_ivec2();
        let r = IVec2::splat(radius as i32);

        // Each axis spans at most one full width/height, so no duplicates
        let lo = -r.min((size - IVec2::ONE) / 2);
        let hi = r.min(size / 2);

        Self {
            offsets: Block::new(lo.x..hi.x + 1, lo.y..hi.y + 1),
            pos: pos.as_ivec2(),
            size,
            r_sq: radius * radius,
        }
    }
}

impl Iterator for RadiusWrappingPositions {
    type Item = UVec2;

    #[inline]
    fn next(&mut self) -> Option<UVec2> {
        let r_sq = self.r_sq;
        let o = self.offsets.find(|&o| in_circle(o, r_sq))?;
        Some((self.pos + o).rem_euclid(self.size).as_uvec2())
    }

    #[inline]
    fn fold<B, F: FnMut(B, UVec2) -> B>(self, init: B, mut f: F) -> B {
        let Self {
            offsets,
            pos,
            size,
            r_sq,
        } = self;
        offsets.fold(init, |acc, o| {
            if in_circle(o, r_sq) {
                f(acc, (pos + o).rem_euclid(size).as_uvec2())
            } else {
                acc
            }
        })
    }
}

impl FusedIterator for RadiusWrappingPositions {}

// ---- Values with positions ----

macro_rules! pos_iter {
    ($name:ident, $iter:ident, $into_slice:ident, $split:ident, $chunks:ident $(, $m:tt)?) => {
        #[derive(Debug)]
        pub struct $name<'a, T> {
            elements: std::slice::$iter<'a, T>,
            width: u32,
            x: u32,
            y: u32,
        }

        impl<'a, T> $name<'a, T> {
            pub(crate) fn new(elements: &'a $($m)? [T], width: u32) -> Self {
                Self { elements: elements.into_iter(), width, x: 0, y: 0 }
            }
        }

        impl<'a, T> Iterator for $name<'a, T> {
            type Item = (&'a $($m)? T, UVec2);

            #[inline]
            fn next(&mut self) -> Option<Self::Item> {
                let v = self.elements.next()?;
                let pos = UVec2::new(self.x, self.y);

                self.x += 1;
                if self.x == self.width {
                    self.x = 0;
                    self.y += 1;
                }

                Some((v, pos))
            }

            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                self.elements.size_hint()
            }

            #[inline]
            fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
                let Self { elements, width, x, mut y } = self;
                let rest = elements.$into_slice();
                let w = width.max(1) as usize;

                // Finish a partially consumed row first
                let head_len = if x == 0 { 0 } else { (w - x as usize).min(rest.len()) };
                let (head, tail) = rest.$split(head_len);
                let mut acc = init;

                for (i, v) in head.into_iter().enumerate() {
                    acc = f(acc, (v, UVec2::new(x + i as u32, y)));
                }
                if head_len > 0 {
                    y += 1;
                }

                for row in tail.$chunks(w) {
                    for (i, v) in row.into_iter().enumerate() {
                        acc = f(acc, (v, UVec2::new(i as u32, y)));
                    }
                    y += 1;
                }

                acc
            }
        }

        impl<T> ExactSizeIterator for $name<'_, T> {}
        impl<T> FusedIterator for $name<'_, T> {}
    };
}

pos_iter!(PosIter, Iter, as_slice, split_at, chunks_exact);
pos_iter!(
    PosIterMut,
    IterMut,
    into_slice,
    split_at_mut,
    chunks_exact_mut,
    mut
);

// ---- Columns ----

#[derive(Clone, Debug)]
pub struct Cols<'a, T> {
    elements: &'a [T],
    xs: Range<u32>,
    width: u32,
}

impl<'a, T> Cols<'a, T> {
    pub(crate) fn new(elements: &'a [T], width: u32) -> Self {
        Self {
            elements,
            xs: 0..width,
            width,
        }
    }
}

impl<'a, T> Iterator for Cols<'a, T> {
    type Item = StepBy<std::slice::Iter<'a, T>>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let x = self.xs.next()?;
        // get() so a zero-height grid doesn't panic
        let tail = self.elements.get(x as usize..).unwrap_or(&[]);
        Some(tail.iter().step_by(self.width as usize))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.xs.size_hint()
    }
}

impl<T> ExactSizeIterator for Cols<'_, T> {}
impl<T> FusedIterator for Cols<'_, T> {}

// ---- Directions ----

#[derive(Clone, Debug)]
pub struct ValidDirs {
    dirs: std::array::IntoIter<Dir, 8>,
    pos: UVec2,
    size: UVec2,
}

impl ValidDirs {
    pub(crate) fn new(pos: UVec2, size: UVec2) -> Self {
        Self {
            dirs: Dir::ALL.into_iter(),
            pos,
            size,
        }
    }
}

impl Iterator for ValidDirs {
    type Item = Dir;

    #[inline]
    fn next(&mut self) -> Option<Dir> {
        let (pos, size) = (self.pos, self.size);
        self.dirs
            .find(|d| offset_in(size, pos, d.to_vector()).is_some())
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.dirs.len()))
    }
}

impl FusedIterator for ValidDirs {}
