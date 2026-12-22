/// Recursive shadowcasting, 8 octants. Out-of-bounds blocks sight.
fn fov(
    &self,
    origin: UVec2,
    radius: u32,
    blocks: impl Fn(&Self::Item, UVec2) -> bool,
) -> <Self as GridRebind<bool>>::Output
where
    Self: GridRebind<bool>,
{
    assert!(
        self.is_in_bounds(origin),
        "{origin} out of bounds for {}",
        self.size()
    );
    // (xx, xy, yx, yy) transform per octant
    const OCTANTS: [[i32; 4]; 8] = [
        [1, 0, 0, 1],
        [0, 1, 1, 0],
        [0, -1, 1, 0],
        [-1, 0, 0, 1],
        [-1, 0, 0, -1],
        [0, -1, -1, 0],
        [0, 1, -1, 0],
        [1, 0, 0, -1],
    ];

    let (cells, size) = (self.as_slice(), self.size());
    let (w, h) = (size.x as i32, size.y as i32);
    let r = radius as i32;

    let mut ctx = Fov {
        cx: origin.x as i32,
        cy: origin.y as i32,
        w,
        h,
        radius: r,
        r2: r * r,
        visible: vec![false; cells.len()],
        blocked: |x: i32, y: i32| {
            x < 0
                || y < 0
                || x >= w
                || y >= h
                || blocks(&cells[(y * w + x) as usize], UVec2::new(x as u32, y as u32))
        },
    };
    ctx.visible[(origin.y * size.x + origin.x) as usize] = true;
    for [xx, xy, yx, yy] in OCTANTS {
        ctx.cast(1, 1.0, 0.0, xx, xy, yx, yy);
    }

    self.transmute(&ctx.visible)
}

/// Per-cell map over a cell and its in-bounds neighbours (CA step, blur, ...)
fn stencil<R>(
    &self,
    conn: Connectivity,
    mut f: impl FnMut(&Self::Item, UVec2, StencilNeighbours<'_, Self::Item>) -> R,
) -> Grid<R> {
    let (cells, size, offsets) = (self.as_slice(), self.size(), conn.offsets());
    let (w, h) = (size.x, size.y);
    let mut out = Vec::with_capacity(cells.len());

    for y in 0..h {
        for x in 0..w {
            let (mut idxs, mut len) = ([0u32; 8], 0u8);
            for o in offsets {
                let (nx, ny) = (x.wrapping_add_signed(o.x), y.wrapping_add_signed(o.y));
                if nx < w && ny < h {
                    idxs[len as usize] = ny * w + nx;
                    len += 1;
                }
            }
            out.push(f(
                &cells[(y * w + x) as usize],
                UVec2::new(x, y),
                StencilNeighbours {
                    cells,
                    idxs,
                    len,
                    i: 0,
                },
            ));
        }
    }
    to_grid(out, size)
}

/// Cross-correlation (kernel not flipped), anchor at kernel centre (kw/2, kh/2).
/// Interior cells use contiguous row dot-products; only border cells pay for edge handling.
fn convolve(&self, kernel: &Grid<f32>, edge: EdgeMode) -> Grid<f32>
where
    Self::Item: Copy + Into<f32>,
{
    let size = self.size();
    let (w, h) = (size.x as i32, size.y as i32);
    let (kw, kh) = (kernel.size().x as i32, kernel.size().y as i32);
    assert!(kw > 0 && kh > 0, "kernel must be non-empty");
    let (cx, cy) = (kw / 2, kh / 2);
    let (rx, ry) = (kw - 1 - cx, kh - 1 - cy);
    let kern = kernel.as_slice();
    let wu = w as usize;

    // convert once so the hot loops are pure f32
    let src: Vec<f32> = self.iter().map(|&v| v.into()).collect();
    let mut out = vec![0.0f32; src.len()];

    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0f32;
            if x >= cx && x < w - rx && y >= cy && y < h - ry {
                for ky in 0..kh {
                    let row = ((y + ky - cy) * w + (x - cx)) as usize;
                    let krow = (ky * kw) as usize;
                    acc += src[row..row + kw as usize]
                        .iter()
                        .zip(&kern[krow..krow + kw as usize])
                        .map(|(a, b)| a * b)
                        .sum::<f32>();
                }
            } else {
                for ky in 0..kh {
                    for kx in 0..kw {
                        if let (Some(sx), Some(sy)) =
                            (resolve(x + kx - cx, w, edge), resolve(y + ky - cy, h, edge))
                        {
                            acc += src[sy * wu + sx] * kern[(ky * kw + kx) as usize];
                        }
                    }
                }
            }
            out[(y * w + x) as usize] = acc;
        }
    }
    to_grid(out, size)
}

/// true if the cell or any neighbour is true
fn dilate(&self, conn: Connectivity) -> Grid<bool>
where
    Self: Grid2D<Item = bool>,
{
    let s = self.size();
    to_grid(
        morph::<true>(self.as_slice(), s.x as usize, s.y as usize, conn),
        s,
    )
}

/// true only if the cell and all in-bounds neighbours are true (the grid edge doesn't erode)
fn erode(&self, conn: Connectivity) -> Grid<bool>
where
    Self: Grid2D<Item = bool>,
{
    let s = self.size();
    to_grid(
        morph::<false>(self.as_slice(), s.x as usize, s.y as usize, conn),
        s,
    )
}

/// Index of the nearest seed per cell (ties: first reached). u32::MAX if no seeds.
/// Distance is in steps for `conn` (Manhattan for Orth, Chebyshev for Eight).
fn voronoi(&self, seeds: &[UVec2], connectivity: Connectivity) -> <Self as GridRebind<u32>>::Output
where
    Self: GridRebind<u32>,
{
    let (size, offsets) = (self.size(), connectivity.offsets());
    let (w, h) = (size.x, size.y);
    let mut label = vec![u32::MAX; self.element_count()];
    let mut queue: Vec<u32> = Vec::new();

    for (i, &s) in seeds.iter().enumerate() {
        assert!(self.is_in_bounds(s), "{s} out of bounds for {size}");
        let idx = s.y * w + s.x;
        if label[idx as usize] == u32::MAX {
            label[idx as usize] = i as u32;
            queue.push(idx);
        }
    }

    let mut head = 0;
    while head < queue.len() {
        let idx = queue[head];
        head += 1;
        let l = label[idx as usize];
        for_each_neighbour(w, h, idx, offsets, |n, _| {
            if label[n as usize] == u32::MAX {
                label[n as usize] = l;
                queue.push(n);
            }
        });
    }

    self.transmute(&label)
}

/// Labels 1..=count (0 = not matching). Predicate runs once per cell; labelling uses one shared stack.
fn connected_components(
    &self,
    connectivity: Connectivity,
    match_fn: impl Fn(&Self::Item, UVec2) -> bool,
) -> (Grid<u32>, u32) {
    const UNLABELLED: u32 = u32::MAX;
    let (size, offsets) = (self.size(), connectivity.offsets());
    let (w, h) = (size.x, size.y);

    let mut labels: Vec<u32> = self
        .iter_with_pos()
        .map(|(v, p)| if match_fn(v, p) { UNLABELLED } else { 0 })
        .collect();

    let mut stack: Vec<u32> = Vec::new();
    let mut count = 0u32;
    for i in 0..labels.len() {
        if labels[i] != UNLABELLED {
            continue;
        }
        count += 1;
        labels[i] = count;
        stack.push(i as u32);
        while let Some(idx) = stack.pop() {
            for_each_neighbour(w, h, idx, offsets, |n, _| {
                if labels[n as usize] == UNLABELLED {
                    labels[n as usize] = count;
                    stack.push(n);
                }
            });
        }
    }
    (to_grid(labels, size), count)
}

/// Greedy string-pulling: keeps only waypoints needed for line of sight.
/// `cells` becomes the waypoint list; `cost` is recomputed as its Euclidean length.
fn smooth_path(&self, path: &Path, block_fn: impl Fn(&Self::Item, UVec2) -> bool) -> Path {
    let c = &path.cells;
    if c.len() < 3 {
        return Path {
            cells: c.clone(),
            cost: path.cost,
        };
    }

    let mut out = vec![c[0]];
    let mut anchor = 0;
    for i in 2..c.len() {
        if !self.line_of_sight(c[anchor], c[i], &block_fn) {
            anchor = i - 1;
            out.push(c[anchor]);
        }
    }
    out.push(c[c.len() - 1]);

    let cost = out
        .windows(2)
        .map(|p| p[0].as_vec2().distance(p[1].as_vec2()))
        .sum();
    Path { cells: out, cost }
}

// ---------------- Lines, shapes, visibility ----------------

/// Bresenham LOS: only cells strictly between the endpoints can block (not symmetric in general)
fn line_of_sight(
    &self,
    from: UVec2,
    to: UVec2,
    block_fn: impl Fn(&Self::Item, UVec2) -> bool,
) -> bool {
    if !self.is_in_bounds(from) || !self.is_in_bounds(to) {
        return false;
    }
    let (cells, w) = (self.as_slice(), self.size().x);
    for p in Bresenham::new(from.as_ivec2(), to.as_ivec2()) {
        let p = p.as_uvec2();
        if p == from || p == to {
            continue;
        }
        if block_fn(&cells[(p.y * w + p.x) as usize], p) {
            return false;
        }
    }
    true
}

/// First cell (excluding `from`) within `max_len` steps where `hit` is true
fn raycast(
    &self,
    from: UVec2,
    dir: Dir,
    max_len: u32,
    hit_fn: impl Fn(&Self::Item, UVec2) -> bool,
) -> Option<UVec2> {
    let size = self.size();
    let (w, h) = (size.x as i32, size.y as i32);
    let (cells, step) = (self.as_slice(), dir.to_vector());
    let mut p = from.as_ivec2();
    for _ in 0..max_len {
        p += step;
        if p.x < 0 || p.y < 0 || p.x >= w || p.y >= h {
            return None;
        }
        let pos = p.as_uvec2();
        if hit_fn(&cells[(pos.y * size.x + pos.x) as usize], pos) {
            return Some(pos);
        }
    }
    None
}

/// Scanline disk (includes centre), clipped. One sqrt per row instead of a distance test per cell;
/// the fix-up loops make it match the exact `dx² + dy² <= r²` test.
fn disk(&self, centre: UVec2, radius: f32) -> impl Iterator<Item = UVec2> {
    let (w, h) = (self.size().x as i32, self.size().y as i32);
    let (cx, cy) = (centre.x as i32, centre.y as i32);
    let (r2, ri) = (radius * radius, radius as i32);
    let (y_lo, y_hi) = ((cy - ri).max(0), (cy + ri).min(h - 1));

    (y_lo..=y_hi).flat_map(move |y| {
        let dy = y - cy;
        let mut dx = (r2 - (dy * dy) as f32).max(0.0).sqrt() as i32;
        while (((dx + 1) * (dx + 1) + dy * dy) as f32) <= r2 {
            dx += 1;
        }
        while dx >= 0 && ((dx * dx + dy * dy) as f32) > r2 {
            dx -= 1;
        } // dx < 0 => empty row
        let (x_lo, x_hi) = ((cx - dx).max(0), (cx + dx).min(w - 1));
        (x_lo..=x_hi).map(move |x| UVec2::new(x as u32, y as u32))
    })
}

// ---------------- Producing new grids ----------------

fn rotated(&self, r: GridRotation) -> Grid<Self::Item>
where
    Self::Item: Clone,
{
    let (size, cells) = (self.size(), self.as_slice());
    let (sw, sh) = (size.x as usize, size.y as usize);
    match r {
        // 180° is just the flat order reversed
        GridRotation::D180 => to_grid(cells.iter().rev().cloned().collect(), size),
        GridRotation::D90 => to_grid(
            gather(cells, sh, sw, |x, y| (sh - 1 - x) * sw + y),
            size.yx(),
        ),
        GridRotation::D270 => to_grid(
            gather(cells, sh, sw, |x, y| x * sw + (sw - 1 - y)),
            size.yx(),
        ),
    }
}

fn flipped(&self, f: Flip) -> Grid<Self::Item>
where
    Self::Item: Clone,
{
    let (size, cells) = (self.size(), self.as_slice());
    let w = size.x as usize;
    let mut out = Vec::with_capacity(cells.len());
    if w > 0 {
        match f {
            Flip::Horizontal => {
                for row in cells.chunks_exact(w) {
                    out.extend(row.iter().rev().cloned());
                }
            }
            Flip::Vertical => {
                for row in cells.chunks_exact(w).rev() {
                    out.extend_from_slice(row);
                }
            }
        }
    }

    to_grid(out, size)
}

fn transposed(&self) -> Grid<Self::Item>
where
    Self::Item: Clone,
{
    let (size, cells) = (self.size(), self.as_slice());
    let (sw, sh) = (size.x as usize, size.y as usize);

    to_grid(gather(cells, sh, sw, |x, y| x * sw + y), size.yx())
}

// ---------------- Regions ----------------

/// True if all matching cells form one region (vacuously true when none match)
fn is_connected(
    &self,
    connectivity: Connectivity,
    match_fn: impl Fn(&Self::Item, UVec2) -> bool,
) -> bool {
    let (mut total, mut first) = (0usize, None);
    for (v, p) in self.iter_with_pos() {
        if match_fn(v, p) {
            total += 1;
            first.get_or_insert(p);
        }
    }
    match first {
        None => true,
        Some(f) => self.bfs(f, connectivity, &match_fn).count() == total,
    }
}

/// Half-open bounds of all matching cells
fn bounding_rect(&self, match_fn: impl Fn(&Self::Item, UVec2) -> bool) -> Option<Rect<u32>> {
    let (mut min, mut max, mut any) = (UVec2::MAX, UVec2::ZERO, false);
    for (v, p) in self.iter_with_pos() {
        if match_fn(v, p) {
            min = min.min(p);
            max = max.max(p);
            any = true;
        }
    }
    any.then(|| Rect::<u32> {
        top_left: min,
        bottom_right: max + UVec2::ONE,
    })
}

/// Matching cells touching a non-matching neighbour or the grid edge
fn border_cells(
    &self,
    connectivity: Connectivity,
    match_fn: impl Fn(&Self::Item, UVec2) -> bool,
) -> impl Iterator<Item = UVec2> {
    let (size, offsets) = (self.size(), connectivity.offsets());
    let (w, h) = (size.x, size.y);
    // predicate evaluated once per cell
    let mask: Vec<bool> = self.iter_with_pos().map(|(v, p)| match_fn(v, p)).collect();

    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if !mask[(y * w + x) as usize] {
                continue;
            }
            let on_border = offsets.iter().any(|o| {
                let (nx, ny) = (x.wrapping_add_signed(o.x), y.wrapping_add_signed(o.y));
                nx >= w || ny >= h || !mask[(ny * w + nx) as usize]
            });
            if on_border {
                out.push(UVec2::new(x, y));
            }
        }
    }

    out.into_iter()
}

/// Clockwise
#[derive(Clone, Copy)]
pub enum GridRotation {
    D90,
    D180,
    D270,
}

#[derive(Clone, Copy)]
pub enum Flip {
    Horizontal,
    Vertical,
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
