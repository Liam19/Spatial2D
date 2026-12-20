use crate::*;

pub trait GridAlgorithm: Grid2D {
    fn bfs_iter(
        &self,
        start: UVec2,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> impl Iterator<Item = (UVec2, u32)>; // (pos, steps from start)

    fn find_nearest(
        &self,
        start: UVec2,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
        is_target: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Option<(UVec2, u32)>;

    fn flood_region(
        &self,
        start: UVec2,
        conn: Connectivity,
        in_region: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Vec<UVec2>;

    fn reachable(
        &self,
        from: UVec2,
        to: UVec2,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> bool;

    // --- Regions / connectivity ---

    fn connected_components(
        &self,
        conn: Connectivity,
        pred: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> (Grid<u32>, u32); // label grid, count

    fn is_connected(&self, conn: Connectivity, pred: impl Fn(&Self::Item, UVec2) -> bool) -> bool; // all matching cells form one region

    fn bounding_rect(&self, pred: impl Fn(&Self::Item, UVec2) -> bool) -> Option<Rect<u32>>;

    fn border_cells(
        &self,
        conn: Connectivity,
        pred: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> impl Iterator<Item = UVec2>; // outline of a region

    fn largest_rect(&self, pred: impl Fn(&Self::Item, UVec2) -> bool) -> Option<Rect<u32>>;

    // --- Distance fields ---

    fn distance_field(
        &self,
        sources: impl IntoIterator<Item = UVec2>,
        conn: Connectivity,
        passable: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Grid<u32>; // multi-source BFS

    fn dijkstra_map(
        &self,
        sources: impl IntoIterator<Item = UVec2>,
        conn: Connectivity,
        step_cost: impl Fn(UVec2, UVec2, &Self::Item) -> Option<f32>,
    ) -> Grid<f32>;

    fn voronoi(&self, seeds: &[UVec2], conn: Connectivity) -> Grid<u32>; // nearest-seed index

    // --- Pathfinding ---

    fn a_star(
        &self,
        start: UVec2,
        target: UVec2,
        opts: &PathOptions,
        step_cost: impl Fn(UVec2, UVec2, &Self::Item) -> Option<f32>,
    ) -> Result<Path, PathError>;

    fn smooth_path(&self, path: &Path, blocks: impl Fn(&Self::Item, UVec2) -> bool) -> Path; // string-pulling

    // --- Lines, shapes, visibility ---

    fn line(&self, from: UVec2, to: UVec2) -> impl Iterator<Item = UVec2>; // Bresenham, clipped

    fn line_of_sight(
        &self,
        from: UVec2,
        to: UVec2,
        blocks: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> bool;

    fn raycast(
        &self,
        from: UVec2,
        dir: Dir,
        max_len: u32,
        hit: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Option<UVec2>;

    fn disk(&self, centre: UVec2, radius: f32) -> impl Iterator<Item = UVec2>;

    fn disk_wrapping(&self, centre: UVec2, radius: f32) -> impl Iterator<Item = UVec2>; // clipped to bounds

    /// ?
    fn fov(
        &self,
        origin: UVec2,
        radius: u32,
        blocks: impl Fn(&Self::Item, UVec2) -> bool,
    ) -> Grid<bool>; // shadowcasting

    // --- Search / counting ---

    /// Row-major order
    fn find_first(&self, pred: impl Fn(&Self::Item, UVec2) -> bool)
    -> Option<(UVec2, &Self::Item)>;

    // fn histogram(&self) -> HashMap<Self::Item, usize>
    // where
    //     Self::Item: Hash + Eq + Clone;

    // --- Producing new grids ---

    fn crop(&self, rect: Rect<u32>) -> Option<Grid<Self::Item>>
    where
        Self::Item: Clone;

    fn rotated(&self, r: MatrixRotation) -> Grid<Self::Item>
    where
        Self::Item: Clone;

    fn flipped(&self, f: Flip) -> Grid<Self::Item>
    where
        Self::Item: Clone;

    /// ?
    fn transposed(&self) -> Grid<Self::Item>
    where
        Self::Item: Clone;

    /// ?
    fn stencil<R>(
        &self,
        conn: Connectivity,
        f: impl Fn(&Self::Item, UVec2, &mut dyn Iterator<Item = &Self::Item>) -> R,
    ) -> Grid<R>; // CA step, blur, etc.

    // /// ?
    // fn convolve(&self, kernel: &Grid<f32>, edge: EdgeMode) -> Grid<f32>
    // where
    //     Self::Item: Copy + Into<f32>;

    /// ?
    fn dilate(&self, conn: Connectivity) -> Grid<bool>
    where
        Self: Grid2D<Item = bool>;

    /// ?
    fn erode(&self, conn: Connectivity) -> Grid<bool>
    where
        Self: Grid2D<Item = bool>;
}

/// Clockwise rotations in 90 degree increments
#[derive(Clone, Copy)]
pub enum MatrixRotation {
    /// 90 degrees clockwise
    D90,
    /// 180 degrees clockwise
    D180,
    /// 270 degrees clockwise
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

pub struct PathOptions {
    pub connectivity: Connectivity,
    pub turn_penalty: f32,
    pub diagonal_cost: f32, // default SQRT_2
    pub forbid_corner_cutting: bool,
    pub max_expansions: Option<u32>,
}
