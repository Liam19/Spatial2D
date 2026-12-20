use crate::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ArrayGrid<T: Copy, const W: usize, const H: usize> {
    elements: [[T; W]; H],
}

impl<T: Copy, const W: usize, const H: usize> ArrayGrid<T, W, H> {
    pub fn new() -> Self
    where
        T: Default,
    {
        Self::splat(T::default())
    }

    pub fn splat(value: T) -> Self {
        const { assert!(W <= u32::MAX as usize && H <= u32::MAX as usize) };

        Self {
            elements: [[value; W]; H],
        }
    }

    pub fn from_fn(mut f: impl FnMut(UVec2) -> T) -> Self {
        const { assert!(W <= u32::MAX as usize && H <= u32::MAX as usize) };

        Self {
            elements: std::array::from_fn(|y| {
                std::array::from_fn(|x| f(UVec2::new(x as u32, y as u32)))
            }),
        }
    }
}

impl<T: Copy, const W: usize, const H: usize> Grid2D for ArrayGrid<T, W, H> {
    type Item = T;

    fn size(&self) -> UVec2 {
        UVec2::new(W as u32, H as u32)
    }

    fn as_slice(&self) -> &[Self::Item] {
        self.elements.as_flattened()
    }
}

impl<T: Copy, const W: usize, const H: usize> GridMut for ArrayGrid<T, W, H> {
    fn as_slice_mut(&mut self) -> &mut [Self::Item] {
        self.elements.as_flattened_mut()
    }
}
