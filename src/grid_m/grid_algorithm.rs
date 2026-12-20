use crate::*;

use std::{cmp::Reverse, collections::BinaryHeap, f32::consts::SQRT_2};

pub trait GridAlgorithm: Grid2D {
    // ---------------- Traversal ----------------

    /// Lazy BFS yielding (pos, steps). `start` is always yielded and expanded; only passable
    /// neighbours are queued, and `passable` is called at most once per cell.
    fn bfs_iter(
        &self,
        start: UVec2,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> impl Iterator<Item = (UVec2, u32)> {
        assert!(
            self.is_in_bounds(start),
            "{start} out of bounds for {}",
            self.size()
        );

        let (cells, size, offsets) = (self.as_slice(), self.size(), conn.offsets());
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

        self.bfs_iter(start, connectivity, passable)
            .find(|&(p, _)| is_target(&cells[self.pos_to_idx(p)], p))
    }

    /// Connected region around `start` (empty if `start` itself isn't in the region)
    fn flood_region(
        &self,
        start: UVec2,
        conn: Connectivity,
        in_region: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Vec<UVec2> {
        if !in_region(self.get(start), start) {
            return Vec::new();
        }
        self.bfs_iter(start, conn, &in_region)
            .map(|(p, _)| p)
            .collect()
    }

    fn reachable(
        &self,
        from: UVec2,
        to: UVec2,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> bool {
        self.bfs_iter(from, conn, passable).any(|(p, _)| p == to) // early exit
    }

    // ---------------- Regions ----------------

    /// Labels 1..=count (0 = not matching). Predicate runs once per cell; labelling uses one shared stack.
    fn connected_components(
        &self,
        conn: Connectivity,
        pred: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> (Grid<u32>, u32) {
        const UNLABELLED: u32 = u32::MAX;
        let (size, offsets) = (self.size(), conn.offsets());
        let (w, h) = (size.x, size.y);

        let mut labels: Vec<u32> = self
            .iter_with_pos()
            .map(|(v, p)| if pred(v, p) { UNLABELLED } else { 0 })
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

    /// True if all matching cells form one region (vacuously true when none match)
    fn is_connected(&self, conn: Connectivity, pred: impl Fn(&Self::Item, UVec2) -> bool) -> bool {
        let (mut total, mut first) = (0usize, None);
        for (v, p) in self.iter_with_pos() {
            if pred(v, p) {
                total += 1;
                first.get_or_insert(p);
            }
        }
        match first {
            None => true,
            Some(f) => self.bfs_iter(f, conn, &pred).count() == total,
        }
    }

    /// Half-open bounds of all matching cells
    fn bounding_rect(&self, pred: impl Fn(&Self::Item, UVec2) -> bool) -> Option<Rect<u32>> {
        let (mut min, mut max, mut any) = (UVec2::MAX, UVec2::ZERO, false);
        for (v, p) in self.iter_with_pos() {
            if pred(v, p) {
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
        conn: Connectivity,
        pred: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> impl Iterator<Item = UVec2> {
        let (size, offsets) = (self.size(), conn.offsets());
        let (w, h) = (size.x, size.y);
        // predicate evaluated once per cell
        let mask: Vec<bool> = self.iter_with_pos().map(|(v, p)| pred(v, p)).collect();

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

    /// Largest all-matching rectangle: O(W*H) histogram + monotonic stack
    fn largest_rect(&self, pred: impl Fn(&Self::Item, UVec2) -> bool) -> Option<Rect<u32>> {
        let size = self.size();
        let w = size.x as usize;
        if w == 0 || size.y == 0 {
            return None;
        }

        let mut heights = vec![0u32; w];
        let mut stack: Vec<(u32, u32)> = Vec::with_capacity(w + 1); // (start_x, height)
        let mut best = (0u32, UVec2::ZERO, UVec2::ZERO); // (area, top_left, bottom_right)

        for (y, row) in self.as_slice().chunks_exact(w).enumerate() {
            for (x, v) in row.iter().enumerate() {
                heights[x] = if pred(v, UVec2::new(x as u32, y as u32)) {
                    heights[x] + 1
                } else {
                    0
                };
            }
            stack.clear();
            for x in 0..=w {
                let cur = if x < w { heights[x] } else { 0 }; // sentinel flushes the stack
                let mut start = x as u32;
                while let Some(&(s, hgt)) = stack.last() {
                    if hgt <= cur {
                        break;
                    }
                    stack.pop();
                    let area = hgt * (x as u32 - s);
                    if area > best.0 {
                        best = (
                            area,
                            UVec2::new(s, y as u32 + 1 - hgt),
                            UVec2::new(x as u32, y as u32 + 1),
                        );
                    }
                    start = s;
                }
                stack.push((start, cur));
            }
        }
        (best.0 > 0).then(|| Rect::<u32> {
            top_left: best.1,
            bottom_right: best.2,
        })
    }

    // ---------------- Distance fields ----------------

    /// Multi-source BFS. Unreachable cells = u32::MAX. Sources need not be passable.
    fn distance_field(
        &self,
        sources: impl IntoIterator<Item = UVec2>,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Grid<u32> {
        let (cells, size, offsets) = (self.as_slice(), self.size(), conn.offsets());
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
        to_grid(dist, size)
    }

    /// Dijkstra from many sources. `step_cost(from, to, item_at_to)`: None = blocked.
    /// Diagonal steps are multiplied by sqrt(2). Unreachable = INFINITY. Costs must be >= 0.
    fn dijkstra_map(
        &self,
        sources: impl IntoIterator<Item = UVec2>,
        conn: Connectivity,
        step_cost: impl Fn(UVec2, UVec2, &Self::Item) -> Option<f32>,
    ) -> Grid<f32> {
        let (cells, size, offsets) = (self.as_slice(), self.size(), conn.offsets());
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
        to_grid(dist, size)
    }

    /// Index of the nearest seed per cell (ties: first reached). u32::MAX if no seeds.
    /// Distance is in steps for `conn` (Manhattan for Orth, Chebyshev for Eight).
    fn voronoi(&self, seeds: &[UVec2], conn: Connectivity) -> Grid<u32> {
        let (size, offsets) = (self.size(), conn.offsets());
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
        to_grid(label, size)
    }

    // ---------------- Pathfinding ----------------

    /// A*. Packed (f, h, idx) heap keys, flat g/parent/closed arrays, octile heuristic.
    /// `step_cost(from, to, item_at_to)` is the cost of entering `to` (None = blocked);
    /// diagonal moves are multiplied by `opts.diagonal_cost`.
    fn a_star(
        &self,
        start: UVec2,
        target: UVec2,
        opts: &PathOptions,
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

        let (cells, size, offsets) = (self.as_slice(), self.size(), opts.connectivity.offsets());
        let (w, h) = (size.x, size.y);
        let eight = opts.connectivity == Connectivity::Eight;
        let diag_cost = opts.diagonal_cost;
        let diag_saving = (diag_cost - 2.0).min(0.0); // octile: dx + dy + (D - 2) * min(dx, dy)

        let heuristic = |p: UVec2| -> f32 {
            let (dx, dy) = (p.x.abs_diff(target.x) as f32, p.y.abs_diff(target.y) as f32);
            let base = if eight {
                dx + dy + diag_saving * dx.min(dy)
            } else {
                dx + dy
            };
            base * opts.min_step_cost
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
            if opts.max_expansions.is_some_and(|max| expansions > max) {
                return Err(PathError::SearchLimit);
            }

            let gi = g[idx as usize];
            let pos = UVec2::new(idx % w, idx / w);

            // arrival direction, only computed when a turn penalty is in play
            let prev_dir =
                (opts.turn_penalty > 0.0 && parent[idx as usize] != u32::MAX).then(|| {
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

                if diagonal && opts.forbid_corner_cutting {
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
                    ng += opts.turn_penalty;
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

    /// Greedy string-pulling: keeps only waypoints needed for line of sight.
    /// `cells` becomes the waypoint list; `cost` is recomputed as its Euclidean length.
    fn smooth_path(&self, path: &Path, blocks: impl Fn(&Self::Item, UVec2) -> bool) -> Path {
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
            if !self.line_of_sight(c[anchor], c[i], &blocks) {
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

    /// Bresenham, lazily clipped to the grid (endpoints may be outside)
    fn line(&self, from: UVec2, to: UVec2) -> impl Iterator<Item = UVec2> {
        let (w, h) = (self.size().x as i32, self.size().y as i32);
        Bresenham::new(from.as_ivec2(), to.as_ivec2())
            .filter_map(move |p| (p.x >= 0 && p.y >= 0 && p.x < w && p.y < h).then(|| p.as_uvec2()))
    }

    /// Bresenham LOS: only cells strictly between the endpoints can block (not symmetric in general)
    fn line_of_sight(
        &self,
        from: UVec2,
        to: UVec2,
        blocks: impl Fn(&Self::Item, UVec2) -> bool,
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
            if blocks(&cells[(p.y * w + p.x) as usize], p) {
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
        hit: impl Fn(&Self::Item, UVec2) -> bool,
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
            if hit(&cells[(pos.y * size.x + pos.x) as usize], pos) {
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

    /// Recursive shadowcasting, 8 octants. Out-of-bounds blocks sight.
    fn fov(
        &self,
        origin: UVec2,
        radius: u32,
        blocks: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Grid<bool> {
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
        to_grid(ctx.visible, size)
    }

    // ---------------- Search / counting ----------------

    fn find_first(
        &self,
        pred: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Option<(UVec2, &Self::Item)> {
        self.iter_with_pos()
            .find(|&(v, p)| pred(v, p))
            .map(|(v, p)| (p, v))
    }

    /// Run-length counting: coherent grids hit the hash map once per run instead of once per cell
    fn histogram(&self) -> HashMap<Self::Item, usize>
    where
        Self::Item: Hash + Eq + Clone,
    {
        fn add<K: Hash + Eq + Clone>(map: &mut HashMap<K, usize>, k: &K, n: usize) {
            if let Some(c) = map.get_mut(k) {
                *c += n;
            } else {
                map.insert(k.clone(), n);
            } // clone only on first sight
        }

        let mut map = HashMap::new();
        let mut it = self.iter();
        let Some(mut run_val) = it.next() else {
            return map;
        };
        let mut run = 1;
        for v in it {
            if v == run_val {
                run += 1;
            } else {
                add(&mut map, run_val, run);
                run_val = v;
                run = 1;
            }
        }
        add(&mut map, run_val, run);
        map
    }

    // ---------------- Producing new grids ----------------

    /// Half-open rect; None if empty or not fully inside. Row-wise memcpy for Copy types.
    fn crop(&self, rect: Rect<u32>) -> Option<Grid<Self::Item>>
    where
        Self::Item: Clone,
    {
        let (tl, br, size) = (rect.top_left, rect.bottom_right, self.size());
        if tl.x >= br.x || tl.y >= br.y || br.x > size.x || br.y > size.y {
            return None;
        }

        let (w, cw) = (size.x as usize, (br.x - tl.x) as usize);
        let mut out = Vec::with_capacity(cw * (br.y - tl.y) as usize);
        for y in tl.y..br.y {
            let start = y as usize * w + tl.x as usize;
            out.extend_from_slice(&self.as_slice()[start..start + cw]);
        }
        Grid::from_elements(out, br - tl)
    }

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
}

// ===========================================================================
// Helpers
// ===========================================================================

/// Clockwise
#[derive(Clone, Copy)]
enum GridRotation {
    D90,
    D180,
    D270,
}

#[derive(Clone, Copy)]
enum Flip {
    Horizontal,
    Vertical,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Connectivity {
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
enum EdgeMode {
    Clamp,
    Wrap,
    Zero,
}

struct PathOptions {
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

/// Concrete neighbour iterator for `stencil` (no dyn dispatch)
struct StencilNeighbours<'a, T> {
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
