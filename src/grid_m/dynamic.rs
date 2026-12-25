use crate::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    elements: Vec<T>,
    size: UVec2,
}

impl<T> Grid<T> {
    pub fn new(size: UVec2) -> Self
    where
        T: Default + Clone,
    {
        Self::splat(size, T::default())
    }

    pub fn splat(size: UVec2, value: T) -> Self
    where
        T: Clone,
    {
        Self {
            elements: vec![value; size.element_product() as usize],
            size,
        }
    }

    pub fn from_slice(elements: &[T], size: UVec2) -> Option<Self>
    where
        T: Clone,
    {
        //         assert!(
        //             elements.len() == size.element_product() as usize,
        //             "Number of elements does not match size"
        //         );
        //
        Some(Self {
            elements: elements.to_vec(),
            size,
        })
    }

    /// TODO - change to from_owned() ? (use iterator?)
    pub fn from_vec(elements: Vec<T>, size: UVec2) -> Option<Self> {
        //         assert!(
        //             elements.len() == size.element_product() as usize,
        //             "Number of elements does not match size"
        //         );
        //
        //         Self { elements, size }
        Some(Self { elements, size })
    }

    pub fn from_elements_2d(elements: Vec<Vec<T>>) -> Option<Self> {
        //         let size = UVec2::new(elements.len() as u32, elements[0].len() as u32);
        //         let elements = elements.into_iter().flatten().collect_vec();
        //
        //         debug_assert!(
        //             elements.len() == size.element_product() as usize,
        //             "Number of elements does not match size"
        //         );
        //
        //         Self { elements, size }
        todo!()
    }

    pub fn from_fn(size: UVec2, mut f: impl FnMut(UVec2) -> T) -> Self {
        // assert!(size.x <= u32::MAX as usize && size.y <= u32::MAX as usize);

        Self {
            elements: size.positions().into_iter().map(|p| f(p)).collect_vec(),
            size,
        }
    }

    // TODO - change to return a "snapshot" grid
    // pub fn from_selection<'a>(selection: GridSelection<T>) -> Grid<&'a T> {
    //     todo!()
    // }

    // TODO - change to return a "snapshot" grid
    // pub fn from_selection_owned(selection: GridSelection<T>) -> Grid<T>
    // where
    //     T: Clone,
    // {
    //     todo!()
    // }

    //     /// Half-open rect; None if empty or not fully inside. Row-wise memcpy for Copy types.
    //     fn crop(&self, rect: Rect<u32>) -> Option<Self>
    //     where
    //         T: Clone,
    //     {
    //         let (tl, br, size) = (rect.top_left, rect.bottom_right, self.size());
    //         if tl.x >= br.x || tl.y >= br.y || br.x > size.x || br.y > size.y {
    //             return None;
    //         }
    //
    //         let (w, cw) = (size.x as usize, (br.x - tl.x) as usize);
    //         let mut out = Vec::with_capacity(cw * (br.y - tl.y) as usize);
    //         for y in tl.y..br.y {
    //             let start = y as usize * w + tl.x as usize;
    //             out.extend_from_slice(&self.as_slice()[start..start + cw]);
    //         }
    //
    //         Grid::from_vec(out, br - tl)
    //     }
}

impl<T> Grid2D for Grid<T> {
    type Item = T;

    fn size(&self) -> UVec2 {
        self.size
    }

    fn as_slice(&self) -> &[T] {
        &self.elements
    }
}

impl<T> GridMut for Grid<T> {
    fn as_slice_mut(&mut self) -> &mut [T] {
        &mut self.elements
    }
}

impl<T: GridStr> GridDebug for Grid<T> {}

impl<T> GridAlgo for Grid<T> {}
impl<T> GridAnalysis for Grid<T> {}

impl<T, V> GridRebind<V> for Grid<T> {
    type Output = Grid<V>;

    fn transmute(&self, elements: &[V]) -> Self::Output
    where
        V: Clone,
        Self::Output: Grid2D<Item = V>,
    {
        assert_eq!(elements.len(), self.element_count());

        Grid {
            elements: elements.to_vec(),
            size: self.size,
        }
    }

    fn map(&self, f: impl Fn(&Self::Item) -> V) -> Self::Output
    where
        Self::Output: Grid2D<Item = V>,
    {
        Grid {
            elements: self.elements.iter().map(f).collect_vec(),
            size: self.size,
        }
    }

    fn map_with_pos(&self, f: impl Fn(&Self::Item, UVec2) -> V) -> Self::Output {
        let mut elements = Vec::with_capacity(self.elements.len());
        // max(1): chunks_exact(0) panics
        let w = self.size.x.max(1) as usize;

        for (y, row) in self.elements.chunks_exact(w).enumerate() {
            elements.extend(
                row.iter()
                    .enumerate()
                    .map(|(x, v)| f(v, UVec2::new(x as u32, y as u32))),
            );
        }

        Grid {
            elements,
            size: self.size,
        }
    }
}

impl<T> GridParallel for Grid<T> {}

#[cfg(test)]
mod tests {
    use crate::*;

    fn bool_grid() -> Grid<bool> {
        let vec = BOOL_GRID
            .into_iter()
            .map(|n| {
                if n == 0 {
                    false
                } else if n == 1 {
                    true
                } else {
                    panic!()
                }
            })
            .collect_vec();

        Grid::from_vec(vec, UVec2::splat(4)).unwrap()
    }

    fn int_grid() -> Grid<u32> {
        Grid::from_slice(&INT_GRID, UVec2::splat(4)).unwrap()
    }

    fn f_grid() -> Grid<f32> {
        Grid::from_slice(&F_GRID, UVec2::splat(4)).unwrap()
    }

    #[rustfmt::skip]
    const BOOL_GRID: [u32; 16] = [
        0, 0, 0, 0,
        0, 1, 1, 0,
        0, 0, 1, 1,
        0, 0, 1, 1,
    ];

    #[rustfmt::skip]
    const INT_GRID: [u32; 16] = [
        0, 1, 9, 8,
        6, 4, 3, 1,
        0, 6, 4, 2,
        9, 5, 6, 0,
    ];

    #[rustfmt::skip]
    const F_GRID: [f32; 16] = [
        0.1, 1.0, 9.3, 8.7,
        6.2, 4.9, 3.6, 1.4,
        0.5, 6.8, 4.7, 2.0,
        9.9, 5.6, 6.1, 0.2,
    ];

    #[test]
    fn t_debug() {
        bool_grid().debug_console();
        int_grid().debug_console();
        f_grid().debug_console();
    }
}
