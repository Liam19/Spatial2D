// size
// as_slice
// element_count
// is_in_bounds
// pos_to_idx
// idx_to_pos
// try_get
// get
// iter
// row
// rows
// col
// cols
// iter_with_pos
// offset
// offset_positions
// offset_positions_wrapping
// neighbours
// neighbours_wrapping
// neighbours_orth
// neighbours_orth_wrapping
// neighbours_diag
// neighbours_diag_wrapping
// neighbours_radius
// neighbours_radius_wrapping
// valid_dirs
// max_value
// min_value
// mean_value
// as_slice_mut
// try_get_mut
// get_mut
// row_mut
// rows_mut
// col_mut
// set
// set_all
// iter_mut
// iter_with_pos_mut

use spatial2d::*;

/// Cheap deterministic scramble. Values are in 0..1000
#[inline(always)]
fn cell_value(x: u32, y: u32) -> u32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(2_654_435_761) % 1000
}

fn dyn_grid(side: u32) -> Grid<u32> {
    Grid::from_fn(UVec2::splat(side), |p| cell_value(p.x, p.y))
}

fn array_grid() -> ArrayGrid<u32, 32, 32> {
    ArrayGrid::from_fn(|p| cell_value(p.x, p.y))
}

fn random_positions(size: UVec2, count: usize) -> Vec<UVec2> {
    let mut state = 0x9E37_79B9_u32; // xorshift32
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    (0..count)
        .map(|_| UVec2::new(next() % size.x, next() % size.y))
        .collect()
}

