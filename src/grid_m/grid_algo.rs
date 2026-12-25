use crate::*;

use std::{cmp::Reverse, collections::BinaryHeap, f32::consts::SQRT_2};

pub trait GridAlgo: Grid2D {
    // ---------------- Traversal ----------------

    /// Lazy BFS yielding (pos, steps). `start` is always yielded and expanded; only passable
    /// neighbours are queued, and `passable` is called at most once per cell.
    fn bfs(
        &self,
        start: UVec2,
        connectivity: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> impl Iterator<Item = (UVec2, u32)> {
        assert!(
            self.is_in_bounds(start),
            "{start} out of bounds for {}",
            self.size()
        );

        let (cells, size, offsets) = (self.as_slice(), self.size(), connectivity.offsets());
        let (w, h) = (size.x, size.y);
        let start_idx = start.y * w + start.x;

        let mut seen = vec![false; cells.len()];
        seen[start_idx as usize] = true;
        let mut queue = vec![start_idx]; // plain Vec as FIFO: each cell is pushed at most once
        let (mut head, mut level_end, mut depth) = (0usize, 1usize, 0u32);

        std::iter::from_fn(move || {
            if head == queue.len() {
                return None;
            }
            if head == level_end {
                depth += 1;
                level_end = queue.len();
            } // depth via level boundaries
            let idx = queue[head];
            head += 1;
            for_each_neighbour(w, h, idx, offsets, |n, npos| {
                if !seen[n as usize] {
                    seen[n as usize] = true;
                    if passable(&cells[n as usize], npos) {
                        queue.push(n);
                    }
                }
            });
            Some((UVec2::new(idx % w, idx / w), depth))
        })
    }

    /// Nearest cell satisfying `is_target` (the target itself must be passable)
    fn find_nearest(
        &self,
        start: UVec2,
        connectivity: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
        is_target: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Option<(UVec2, u32)> {
        let cells = self.as_slice();

        self.bfs(start, connectivity, passable)
            .find(|&(p, _)| is_target(&cells[self.pos_to_idx(p)], p))
    }

    /// Connected region around `start` (empty if `start` itself isn't in the region)
    fn flood_region(
        &self,
        start: UVec2,
        connectivity: Connectivity,
        match_fn: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Vec<UVec2> {
        if !match_fn(self.get(start), start) {
            return Vec::new();
        }
        self.bfs(start, connectivity, &match_fn)
            .map(|(p, _)| p)
            .collect()
    }

    fn is_reachable(
        &self,
        from: UVec2,
        to: UVec2,
        connectivity: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> bool {
        self.bfs(from, connectivity, passable).any(|(p, _)| p == to) // early exit
    }

    // ---------------- Distance fields ----------------

    /// Multi-source BFS. Unreachable cells = u32::MAX. Sources need not be passable.
    fn distance_field(
        &self,
        sources: impl IntoIterator<Item = UVec2>,
        connectivity: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> <Self as GridRebind<u32>>::Output
    where
        Self: GridRebind<u32>,
    {
        let (cells, size, offsets) = (self.as_slice(), self.size(), connectivity.offsets());
        let (w, h) = (size.x, size.y);
        let mut dist = vec![u32::MAX; cells.len()];
        let mut queue: Vec<u32> = Vec::new();

        for s in sources {
            assert!(self.is_in_bounds(s), "{s} out of bounds for {size}");
            let i = s.y * w + s.x;
            if dist[i as usize] == u32::MAX {
                dist[i as usize] = 0;
                queue.push(i);
            }
        }

        let mut head = 0;
        while head < queue.len() {
            let idx = queue[head];
            head += 1;
            let d = dist[idx as usize] + 1;
            for_each_neighbour(w, h, idx, offsets, |n, npos| {
                if dist[n as usize] == u32::MAX && passable(&cells[n as usize], npos) {
                    dist[n as usize] = d;
                    queue.push(n);
                }
            });
        }

        self.transmute(&dist)
    }

    /// Dijkstra from many sources. `step_cost(from, to, item_at_to)`: None = blocked.
    /// Diagonal steps are multiplied by sqrt(2). Unreachable = INFINITY. Costs must be >= 0.
    fn dijkstra_map(
        &self,
        sources: impl IntoIterator<Item = UVec2>,
        connectivity: Connectivity,
        step_cost: impl Fn(UVec2, UVec2, &Self::Item) -> Option<f32>,
    ) -> <Self as GridRebind<f32>>::Output
    where
        Self: GridRebind<f32>,
    {
        let (cells, size, offsets) = (self.as_slice(), self.size(), connectivity.offsets());
        let (w, h) = (size.x, size.y);
        let mut dist = vec![f32::INFINITY; cells.len()];
        let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::new();

        for s in sources {
            assert!(self.is_in_bounds(s), "{s} out of bounds for {size}");
            let i = s.y * w + s.x;
            dist[i as usize] = 0.0;
            heap.push(Reverse(pack(0.0, i)));
        }

        while let Some(Reverse(key)) = heap.pop() {
            let (d, idx) = unpack(key);
            if d > dist[idx as usize] {
                continue;
            } // stale entry (lazy deletion)
            let pos = UVec2::new(idx % w, idx / w);

            for_each_neighbour(w, h, idx, offsets, |n, npos| {
                let Some(c) = step_cost(pos, npos, &cells[n as usize]) else {
                    return;
                };
                debug_assert!(c >= 0.0, "negative step cost breaks the packed heap key");
                let diag = if npos.x != pos.x && npos.y != pos.y {
                    SQRT_2
                } else {
                    1.0
                };
                let nd = d + c * diag;
                if nd < dist[n as usize] {
                    dist[n as usize] = nd;
                    heap.push(Reverse(pack(nd, n)));
                }
            });
        }

        self.transmute(&dist)
    }

    // ---------------- Pathfinding ----------------

    /// A*. Packed (f, h, idx) heap keys, flat g/parent/closed arrays, octile heuristic.
    /// `step_cost(from, to, item_at_to)` is the cost of entering `to` (None = blocked);
    /// diagonal moves are multiplied by `opts.diagonal_cost`.
    fn a_star(
        &self,
        start: UVec2,
        target: UVec2,
        options: &PathOptions,
        step_cost: impl Fn(UVec2, UVec2, &Self::Item) -> Option<f32>,
    ) -> Result<Path, PathError> {
        if !self.is_in_bounds(start) || !self.is_in_bounds(target) {
            return Err(PathError::OutOfBounds);
        }
        if start == target {
            return Ok(Path {
                cells: vec![start],
                cost: 0.0,
            });
        }

        let (cells, size, offsets) = (self.as_slice(), self.size(), options.connectivity.offsets());
        let (w, h) = (size.x, size.y);
        let eight = options.connectivity == Connectivity::Eight;
        let diag_cost = options.diagonal_cost;
        let diag_saving = (diag_cost - 2.0).min(0.0); // octile: dx + dy + (D - 2) * min(dx, dy)

        let heuristic = |p: UVec2| -> f32 {
            let (dx, dy) = (p.x.abs_diff(target.x) as f32, p.y.abs_diff(target.y) as f32);
            let base = if eight {
                dx + dy + diag_saving * dx.min(dy)
            } else {
                dx + dy
            };
            base * options.min_step_cost
        };

        let n = cells.len();
        let mut g = vec![f32::INFINITY; n];
        let mut parent = vec![u32::MAX; n];
        let mut closed = vec![false; n];
        // key: (f, h, idx). Ties on f prefer lower h (deeper nodes), which cuts expansions on open grids
        let mut heap: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new();

        let (s_idx, t_idx) = (start.y * w + start.x, target.y * w + target.x);
        g[s_idx as usize] = 0.0;
        let h0 = heuristic(start).to_bits();
        heap.push(Reverse((h0, h0, s_idx)));
        let mut expansions = 0u32;

        while let Some(Reverse((_, _, idx))) = heap.pop() {
            if closed[idx as usize] {
                continue;
            } // already expanded via a cheaper entry
            closed[idx as usize] = true;

            if idx == t_idx {
                let mut path_cells = Vec::new();
                let mut cur = t_idx;
                loop {
                    path_cells.push(UVec2::new(cur % w, cur / w));
                    if cur == s_idx {
                        break;
                    }
                    cur = parent[cur as usize];
                }
                path_cells.reverse();
                return Ok(Path {
                    cells: path_cells,
                    cost: g[t_idx as usize],
                });
            }

            expansions += 1;
            if options.max_expansions.is_some_and(|max| expansions > max) {
                return Err(PathError::SearchLimit);
            }

            let gi = g[idx as usize];
            let pos = UVec2::new(idx % w, idx / w);

            // arrival direction, only computed when a turn penalty is in play
            let prev_dir =
                (options.turn_penalty > 0.0 && parent[idx as usize] != u32::MAX).then(|| {
                    let p = parent[idx as usize];
                    IVec2::new(pos.x as i32 - (p % w) as i32, pos.y as i32 - (p / w) as i32)
                });

            for_each_neighbour(w, h, idx, offsets, |nb, npos| {
                if closed[nb as usize] {
                    return;
                }
                let Some(c) = step_cost(pos, npos, &cells[nb as usize]) else {
                    return;
                };

                let dir = IVec2::new(npos.x as i32 - pos.x as i32, npos.y as i32 - pos.y as i32);
                let diagonal = dir.x != 0 && dir.y != 0;

                if diagonal && options.forbid_corner_cutting {
                    // both orthogonal cells beside the diagonal step must be passable
                    let (a, b) = (UVec2::new(npos.x, pos.y), UVec2::new(pos.x, npos.y));
                    if step_cost(pos, a, &cells[(a.y * w + a.x) as usize]).is_none()
                        || step_cost(pos, b, &cells[(b.y * w + b.x) as usize]).is_none()
                    {
                        return;
                    }
                }

                let mut ng = gi + c * if diagonal { diag_cost } else { 1.0 };
                if prev_dir.is_some_and(|pd| pd != dir) {
                    ng += options.turn_penalty;
                }

                if ng < g[nb as usize] {
                    g[nb as usize] = ng;
                    parent[nb as usize] = idx;
                    let hn = heuristic(npos);
                    heap.push(Reverse(((ng + hn).to_bits(), hn.to_bits(), nb)));
                }
            });
        }

        Err(PathError::NoPath)
    }

    // ---------------- Search / counting ----------------

    fn find_first(
        &self,
        match_fn: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Option<(UVec2, &Self::Item)> {
        self.iter_with_pos()
            .find(|&(v, p)| match_fn(v, p))
            .map(|(v, p)| (p, v))
    }

    fn count_matches(&self, match_fn: impl Fn(&Self::Item, UVec2) -> bool) -> usize {
        let w = self.size().x as usize;
        let mut total = 0usize;

        // max(1): chunks_exact(0) panics, and a zero-width grid has no elements anyway
        for (y, row) in self.as_slice().chunks_exact(w.max(1)).enumerate() {
            let y = y as u32;
            let mut row_count = 0u32; // u32 lanes: twice as many per SIMD register as u64
            for (x, v) in row.iter().enumerate() {
                row_count += match_fn(v, UVec2::new(x as u32, y)) as u32;
            }
            total += row_count as usize; // a row has at most u32::MAX cells, so no overflow
        }

        total
    }

    /// All cells satisfying `match_fn`, in row-major order
    fn extract_matches(
        &self,
        match_fn: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Vec<(&Self::Item, UVec2)> {
        // max(1): chunks_exact(0) panics, and a zero-width grid has no elements anyway
        let w = self.size().x.max(1) as usize;
        let mut out = Vec::new();

        for (y, row) in self.as_slice().chunks_exact(w).enumerate() {
            let y = y as u32;

            // one capacity check per row instead of one per match
            out.reserve(row.len());
            let spare = out.spare_capacity_mut();
            let mut found = 0;

            for (x, v) in row.iter().enumerate() {
                let pos = UVec2::new(x as u32, y);

                // SAFETY: found <= x < row.len() <= spare.len()
                unsafe { spare.get_unchecked_mut(found) }.write((v, pos));

                // always write, only advance on a match (no branch to mispredict)
                found += match_fn(v, pos) as usize;
            }

            // SAFETY: the first `found` spare slots were initialised above
            unsafe { out.set_len(out.len() + found) };
        }

        out
    }

    /// Run-length counting: coherent grids hit the hash map once per run instead of once per cell
    fn histogram(&self) -> HashMap<Self::Item, usize>
    where
        Self::Item: Hash + Eq + Clone,
    {
        let mut map = HashMap::new();
        let mut iter = self.iter();

        let Some(mut run_val) = iter.next() else {
            return map;
        };

        let mut run = 1;
        for v in iter {
            if v == run_val {
                run += 1;
            } else {
                map.increment_or_insert(run_val.clone(), run);
                run_val = v;
                run = 1;
            }
        }

        map.increment_or_insert(run_val.clone(), run);

        map
    }
}

// ===========================================================================
// Helpers
// ===========================================================================

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Connectivity {
    Orth,
    Eight,
}

impl Connectivity {
    const fn offsets(self) -> &'static [IVec2] {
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
    connectivity: Connectivity,
    /// Added on direction changes (greedy: uses the best-known parent's direction)
    turn_penalty: f32,
    diagonal_cost: f32, // default SQRT_2
    forbid_corner_cutting: bool,
    max_expansions: Option<u32>,
    /// Lower bound on `step_cost`; scales the heuristic. Keep <= the true minimum for optimal paths
    min_step_cost: f32,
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
