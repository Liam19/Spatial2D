mod array;
mod dynamic;
mod grid2d;
mod grid_algorithm;
mod grid_debug;
mod grid_mut;
mod grid_parallel;
mod grid_rebind;
mod grid_unchecked;
mod selection;
// mod iterators;

pub use array::*;
pub use dynamic::*;
pub use grid_algorithm::*;
pub use grid_debug::*;
pub use grid_mut::*;
pub use grid_parallel::*;
pub use grid_rebind::*;
pub use grid_unchecked::*;
pub use grid2d::*;
pub use selection::*;
// pub use iterators::*;

use crate::*;

macro_rules! grid_construct {
    (Dyn, $w:expr, $h:expr, $t:ty, $($fill:tt)+) => {
        Grid::<$t>::from_fn(
            UVec2::new($w as u32, $h as u32),
            grid_construct!(@fill $t, $($fill)+),
        )
    };
    (Static, $w:expr, $h:expr, $t:ty, $($fill:tt)+) => {
        ArrayGrid::<$t, { $w }, { $h }>::from_fn(grid_construct!(@fill $t, $($fill)+))
    };

    (@fill $t:ty, Value($value:expr)) => {{
        let value: $t = $value;
        move |_: UVec2| value
    }};
    (@fill $t:ty, Random) => {{
        let rng: &mut Rng = Rng::new();
        move |_: UVec2| rng.gen_value::<$t>()
    }};
}

#[test]
fn test_construct() {
    let d_grid = grid_construct!(Dyn, 12, 12, bool, Random);
    let s_grid = grid_construct!(Static, 12, 12, bool, Random);

    // let d_grid = grid_construct!(Dyn, 12, 12, u32, Value(420));
    // let s_grid = grid_construct!(Static, 12, 12, u32, Value(69));

    d_grid.debug_console();
    s_grid.debug_console();
}
