#[macro_export]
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

#[macro_export]
macro_rules! for_each_grid {
    // Type and fill. This arm must stay last
    ($t:ty, $kind:ident $(($value:expr))?, |$name:ident, $dims:ident, $grid:ident| $body:block) => {{
        macro_rules! run {
            ($label:literal, $gridtype:ident, $side:ident) => {{
                let $name = $label;
                let $dims = dims($side);
                #[allow(unused_mut)]
                let mut $grid = grid_construct!(
                    $gridtype, $side, $side, $t,
                    $kind $(($value))?
                );
                $body
            }};
        }

        run!("Grid", Dyn, SMALL);
        run!("_ArrayGrid", Static, SMALL);
        run!("Grid", Dyn, MED);
        run!("_ArrayGrid", Static, MED);
        run!("Grid", Dyn, LARGE);
    }};
}

// #[macro_export]
// macro_rules! for_each_grid {
//     ($kind:ident $(($value:expr))?, |$name:ident, $dims:ident, $grid:ident| $body:block) => {{
//         // Builds one grid and runs the body against it
//         macro_rules! run {
//             ($label:literal, $gridtype:ident, $side:ident) => {{
//                 let $name = $label;
//                 let $dims = dims($side);
//
//                 #[allow(unused_mut)]
//                 let mut $grid = grid_construct!(
//                     $gridtype, $side, $side, u32,
//                     $kind $(($value))?
//                 );
//                 $body
//             }};
//         }
//
//         run!("Grid", Dyn, SMALL);
//         run!("ArrayGrid", Static, SMALL);
//         run!("Grid", Dyn, MED);
//         run!("ArrayGrid", Static, MED);
//         run!("Grid", Dyn, LARGE);
//     }};
// }
