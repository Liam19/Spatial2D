// #![allow(missing_docs, reason = "benchmarks")]
//
// use std::hint::black_box;
// use std::time::Duration;
//
// use criterion::measurement::WallTime;
// use criterion::{
//     BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
// };
//
// use spatial2d::*;
//
// type Group<'a> = BenchmarkGroup<'a, WallTime>;
//
// const SMALL: usize = 32;
// const MED: usize = 128;
// /// Dynamic Grids only
// const LARGE: usize = 1024;
//
// /// Number of random positions used by the per-cell benchmarks.
// const POINTS: usize = 1024;
//
// // ---------------------------------------------------------------------------
// // Fixtures (identical values to the Grid2D file)
// // ---------------------------------------------------------------------------
//
// // Cheap deterministic scramble. Values are in 0..1000.
// #[inline(always)]
// fn cell_value(x: u32, y: u32) -> u32 {
//     (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) % 1000
// }
//
// fn matrix(side: usize) -> Matrix<u32> {
//     let size = UVec2::splat(side as u32);
//
//     // Matrix has no `from_fn`. positions() is row-major, which matches the flat layout.
//     let elements = size
//         .positions()
//         .into_iter()
//         .map(|p| cell_value(p.x, p.y))
//         .collect();
//
//     Matrix::from_elements(elements, size)
// }
//
// fn dims(side: usize) -> String {
//     format!("{side}x{side}")
// }
//
// /// Deterministic xorshift32 positions, all in bounds.
// fn random_positions(size: UVec2, count: usize) -> Vec<UVec2> {
//     let mut state = 0x9E37_79B9_u32;
//     let mut next = || {
//         state ^= state << 13;
//         state ^= state >> 17;
//         state ^= state << 5;
//         state
//     };
//
//     (0..count)
//         .map(|_| UVec2::new(next() % size.x, next() % size.y))
//         .collect()
// }
//
// /// Generates random positions and sets the group's throughput to one element per position.
// fn points(group: &mut Group<'_>, size: UVec2) -> Vec<UVec2> {
//     let positions = random_positions(size, POINTS);
//     group.throughput(Throughput::Elements(positions.len() as u64));
//     positions
// }
//
// /// Sets the group's throughput to one element per grid cell.
// fn whole_grid(group: &mut Group<'_>, grid: &Matrix<u32>) {
//     group.throughput(Throughput::Elements(grid.element_count() as u64));
// }
//
// /// Calls `f` on every position and folds the results into a checksum.
// #[inline(always)]
// fn over(positions: &[UVec2], mut f: impl FnMut(UVec2) -> u32) -> u32 {
//     positions
//         .iter()
//         .fold(0u32, |acc, &p| acc.wrapping_add(f(p)))
// }
//
// /// Folds positions into a checksum. Takes `IntoIterator` because Matrix returns `Vec`s.
// #[inline(always)]
// fn sum_positions(iter: impl IntoIterator<Item = UVec2>) -> u32 {
//     iter.into_iter()
//         .fold(0u32, |acc, p| acc.wrapping_add(p.x ^ p.y))
// }
//
// #[inline(always)]
// fn mix(acc: u32, v: u32, pos: UVec2) -> u32 {
//     acc.wrapping_add(v ^ pos.x ^ pos.y)
// }
//
// /// EMULATED: Matrix has no `offset`. Same logic as the `Grid2D::offset` default.
// #[inline(always)]
// fn offset(grid: &Matrix<u32>, pos: UVec2, delta: IVec2) -> Option<UVec2> {
//     let p = UVec2::new(
//         pos.x.checked_add_signed(delta.x)?,
//         pos.y.checked_add_signed(delta.y)?,
//     );
//
//     grid.is_in_bounds(p).then_some(p)
// }
//
// /// EMULATED: same logic as the `Grid2D::offset_positions` default.
// fn offset_positions<'a>(
//     grid: &'a Matrix<u32>,
//     pos: UVec2,
//     offsets: &'a [IVec2],
// ) -> impl Iterator<Item = UVec2> + 'a {
//     offsets.iter().filter_map(move |&o| offset(grid, pos, o))
// }
//
// /// EMULATED: same logic as the `Grid2D::offset_positions_wrapping` default.
// fn offset_positions_wrapping<'a>(
//     grid: &Matrix<u32>,
//     pos: UVec2,
//     offsets: &'a [IVec2],
// ) -> impl Iterator<Item = UVec2> + 'a {
//     let size = grid.size().as_ivec2();
//     let pos = pos.as_ivec2();
//
//     offsets
//         .iter()
//         .map(move |&o| (pos + o).rem_euclid(size).as_uvec2())
// }
//
// /// Runs `$body` once for every (type, size) combination.
// ///
// /// Same macro name and shape as the Grid2D file. Only Matrix exists here, at both sizes.
// macro_rules! for_each_grid {
//     (|$name:ident, $dims:ident, $grid:ident| $body:block) => {{
//         {
//             let $name = "Matrix";
//             let $dims = dims(SMALL);
//             #[allow(unused_mut)]
//             let mut $grid = matrix(SMALL);
//             $body
//         }
//         {
//             let $name = "Matrix";
//             let $dims = dims(MED);
//             #[allow(unused_mut)]
//             let mut $grid = matrix(MED);
//             $body
//         }
//         {
//             let $name = "Matrix";
//             let $dims = dims(LARGE);
//             #[allow(unused_mut)]
//             let mut $grid = matrix(LARGE);
//             $body
//         }
//     }};
// }
//
// // ===========================================================================
// // Grid2D: required methods
// // ===========================================================================
//
// fn bench_size(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/size");
//
//     for_each_grid!(|name, dims, grid| {
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&grid).size())
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_as_slice(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/as_slice");
//
//     for_each_grid!(|name, dims, grid| {
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&grid).flat_vec())
//         });
//     });
//
//     group.finish();
// }
//
// // ===========================================================================
// // Grid2D: indexing and bounds
// // ===========================================================================
//
// fn bench_element_count(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/element_count");
//
//     for_each_grid!(|name, dims, grid| {
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&grid).element_count())
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_is_in_bounds(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/is_in_bounds");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| g.is_in_bounds(p) as u32)
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_pos_to_idx(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/pos_to_idx");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| g.pos_to_idx(p))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_idx_to_pos(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/idx_to_pos");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//         // Matrix indices are u32, Grid2D's are usize
//         let indices: Vec<u32> = positions.iter().map(|&p| grid.pos_to_idx(p)).collect();
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 indices.iter().fold(0u32, |acc, &i| {
//                     let p = g.idx_to_pos(i);
//                     acc.wrapping_add(p.x ^ p.y)
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `try_get`.
// fn bench_try_get(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/try_get");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| {
//                     g.is_in_bounds(p).then(|| *g.get(p)).unwrap_or(0)
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_get(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/get");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| *g.get(p))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// // ===========================================================================
// // Grid2D: iteration, rows and columns
// // ===========================================================================
//
// fn bench_iter(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/iter");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 black_box(&grid)
//                     .iter()
//                     .fold(0u32, |acc, &v| acc.wrapping_add(v))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_iter_with_pos(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/iter_with_pos");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 black_box(&grid)
//                     .iter_with_pos()
//                     .fold(0u32, |acc, (&v, pos)| mix(acc, v, pos))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_row(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/row");
//
//     for_each_grid!(|name, dims, grid| {
//         group.throughput(Throughput::Elements(grid.size().x as u64));
//         let y = grid.size().y / 2;
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 black_box(&grid)
//                     .row(black_box(y))
//                     .iter()
//                     .fold(0u32, |acc, &v| acc.wrapping_add(v))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_rows(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/rows");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 black_box(&grid).rows().fold(0u32, |acc, row| {
//                     row.iter().fold(acc, |a, &v| a.wrapping_add(v))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `col`. Walks the column with `get`.
// fn bench_col(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/col");
//
//     for_each_grid!(|name, dims, grid| {
//         group.throughput(Throughput::Elements(grid.size().y as u64));
//         let x = grid.size().x / 2;
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 let x = black_box(x);
//
//                 (0..g.size().y).fold(0u32, |acc, y| acc.wrapping_add(*g.get(UVec2::new(x, y))))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `cols`. Walks every column with `get`.
// fn bench_cols(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/cols");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 let size = g.size();
//
//                 (0..size.x).fold(0u32, |acc, x| {
//                     (0..size.y).fold(acc, |a, y| a.wrapping_add(*g.get(UVec2::new(x, y))))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// // ===========================================================================
// // Grid2D: offsets and neighbours (one call per random position)
// // ===========================================================================
//
// /// EMULATED: Matrix has no `offset`.
// fn bench_offset(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/offset");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 positions.iter().enumerate().fold(0u32, |acc, (i, &p)| {
//                     let delta = Dir::ALL_VECTORS[i & 7];
//                     acc.wrapping_add(offset(g, p, delta).map_or(0, |q| q.x ^ q.y))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `offset_positions`.
// fn bench_offset_positions(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/offset_positions");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| {
//                     sum_positions(offset_positions(g, p, &Dir::ALL_VECTORS))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `offset_positions_wrapping`.
// fn bench_offset_positions_wrapping(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/offset_positions_wrapping");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| {
//                     sum_positions(offset_positions_wrapping(g, p, &Dir::ALL_VECTORS))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_neighbours(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/neighbours");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| sum_positions(g.neighbours(p)))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_neighbours_wrapping(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/neighbours_wrapping");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| sum_positions(g.neighbours_wrapping(p)))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// Matrix name: `neighbours_no_diag`
// fn bench_neighbours_orth(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/neighbours_orth");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| sum_positions(g.neighbours_no_diag(p)))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// Matrix name: `neighbours_no_diag_wrapping`
// fn bench_neighbours_orth_wrapping(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/neighbours_orth_wrapping");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| {
//                     sum_positions(g.neighbours_no_diag_wrapping(p))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// Matrix name: `neighbours_diag_only`
// fn bench_neighbours_diag(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/neighbours_diag");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| sum_positions(g.neighbours_diag_only(p)))
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// Matrix name: `neighbours_diag_only_wrapping`
// fn bench_neighbours_diag_wrapping(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/neighbours_diag_wrapping");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| {
//                     sum_positions(g.neighbours_diag_only_wrapping(p))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// One group per radius so each radius compares the types directly.
// fn bench_neighbours_radius(c: &mut Criterion) {
//     for radius in [1.0f32, 2.0, 4.0] {
//         let mut group = c.benchmark_group(format!("Grid2D/neighbours_radius/r{radius}"));
//
//         for_each_grid!(|name, dims, grid| {
//             let positions = points(&mut group, grid.size());
//
//             group.bench_function(BenchmarkId::new(name, &dims), |b| {
//                 b.iter(|| {
//                     let g = black_box(&grid);
//                     over(&positions, |p| {
//                         sum_positions(g.neighbours_radius(p, black_box(radius)))
//                     })
//                 })
//             });
//         });
//
//         group.finish();
//     }
// }
//
// fn bench_valid_dirs(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/valid_dirs");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&grid);
//                 over(&positions, |p| {
//                     g.valid_dirs(p)
//                         .into_iter()
//                         .fold(0u32, |acc, d| acc.wrapping_add(d as u32))
//                 })
//             })
//         });
//     });
//
//     group.finish();
// }
//
// // ===========================================================================
// // Grid2D: aggregates
// // ===========================================================================
//
// fn bench_max_value(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/max_value");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&grid).max_value())
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_min_value(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/min_value");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&grid).min_value())
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_mean_value(c: &mut Criterion) {
//     let mut group = c.benchmark_group("Grid2D/mean_value");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&grid).mean_value())
//         });
//     });
//
//     group.finish();
// }
//
// // ===========================================================================
// // GridMut
// // ===========================================================================
//
// // as_slice_mut: SKIPPED, Matrix has no public mutable slice accessor (`inner_mut` is private)
//
// /// EMULATED: Matrix has no `try_get_mut`.
// fn bench_try_get_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/try_get_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&mut grid);
//                 for &p in &positions {
//                     if g.is_in_bounds(p) {
//                         let v = g.get_mut(p);
//                         *v = v.wrapping_add(1);
//                     }
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_get_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/get_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&mut grid);
//                 for &p in &positions {
//                     let v = g.get_mut(p);
//                     *v = v.wrapping_add(1);
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// Note the argument order: Matrix is `set(pos, value)`, GridMut is `set(value, pos)`.
// fn bench_set(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/set");
//
//     for_each_grid!(|name, dims, grid| {
//         let positions = points(&mut group, grid.size());
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&mut grid);
//                 for &p in &positions {
//                     g.set(p, p.x ^ p.y);
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_set_all(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/set_all");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| black_box(&mut grid).set_all(black_box(7)))
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_iter_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/iter_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 for v in black_box(&mut grid).iter_mut() {
//                     *v = v.wrapping_add(1);
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_iter_with_pos_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/iter_with_pos_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 for (v, pos) in black_box(&mut grid).iter_with_pos_mut() {
//                     *v = pos.x ^ pos.y;
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `row_mut`. Takes the y-th chunk of `rows_mut`.
// fn bench_row_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/row_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         group.throughput(Throughput::Elements(grid.size().x as u64));
//         let y = grid.size().y / 2;
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 if let Some(row) = black_box(&mut grid).rows_mut().nth(black_box(y) as usize) {
//                     for v in row {
//                         *v = v.wrapping_add(1);
//                     }
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// fn bench_rows_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/rows_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         whole_grid(&mut group, &grid);
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 for (y, row) in black_box(&mut grid).rows_mut().enumerate() {
//                     row.fill(y as u32);
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// /// EMULATED: Matrix has no `col_mut`. Walks the column with `get_mut`.
// fn bench_col_mut(c: &mut Criterion) {
//     let mut group = c.benchmark_group("GridMut/col_mut");
//
//     for_each_grid!(|name, dims, grid| {
//         group.throughput(Throughput::Elements(grid.size().y as u64));
//         let x = grid.size().x / 2;
//
//         group.bench_function(BenchmarkId::new(name, &dims), |b| {
//             b.iter(|| {
//                 let g = black_box(&mut grid);
//                 let x = black_box(x);
//
//                 for y in 0..g.size().y {
//                     let v = g.get_mut(UVec2::new(x, y));
//                     *v = v.wrapping_add(1);
//                 }
//             })
//         });
//     });
//
//     group.finish();
// }
//
// // ===========================================================================
// // Registration (same settings as the Grid2D file)
// // ===========================================================================
//
// criterion_group!(
//     name = benches;
//     config = Criterion::default()
// .sample_size(SAMPLE_SIZE)
// .warm_up_time(Duration::from_secs(WARM_UP_TIME))
// .measurement_time(Duration::from_secs(MEASUREMENT_TIME));
//     targets =
//         // Grid2D: required
//         bench_size,
//         bench_as_slice,
//         // Grid2D: indexing and bounds
//         bench_element_count,
//         bench_is_in_bounds,
//         bench_pos_to_idx,
//         bench_idx_to_pos,
//         bench_try_get,
//         bench_get,
//         // Grid2D: iteration, rows and columns
//         bench_iter,
//         bench_iter_with_pos,
//         bench_row,
//         bench_rows,
//         bench_col,
//         bench_cols,
//         // Grid2D: offsets and neighbours
//         bench_offset,
//         bench_offset_positions,
//         bench_offset_positions_wrapping,
//         bench_neighbours,
//         bench_neighbours_wrapping,
//         bench_neighbours_orth,
//         bench_neighbours_orth_wrapping,
//         bench_neighbours_diag,
//         bench_neighbours_diag_wrapping,
//         bench_neighbours_radius,
//         bench_valid_dirs,
//         // Grid2D: aggregates
//         bench_max_value,
//         bench_min_value,
//         bench_mean_value,
//         // GridMut (as_slice_mut skipped)
//         bench_try_get_mut,
//         bench_get_mut,
//         bench_set,
//         bench_set_all,
//         bench_iter_mut,
//         bench_iter_with_pos_mut,
//         bench_row_mut,
//         bench_rows_mut,
//         bench_col_mut,
// );
// criterion_main!(benches);
