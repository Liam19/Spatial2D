use crate::*;

use std::{mem::MaybeUninit, ptr};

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

    fn as_slice(&self) -> &[T] {
        self.elements.as_flattened()
    }
}

impl<T: Copy, const W: usize, const H: usize> GridMut for ArrayGrid<T, W, H> {
    fn as_slice_mut(&mut self) -> &mut [Self::Item] {
        self.elements.as_flattened_mut()
    }
}

impl<T: Copy, const W: usize, const H: usize> GridAlgo for ArrayGrid<T, W, H> {}
impl<T: Copy, const W: usize, const H: usize> GridAnalysis for ArrayGrid<T, W, H> {}

impl<T: Copy, V: Copy, const W: usize, const H: usize> GridRebind<V> for ArrayGrid<T, W, H> {
    type Output = ArrayGrid<V, W, H>;

    fn transmute(&self, elements: &[V]) -> Self::Output
    where
        V: Clone,
        Self::Output: Grid2D<Item = V>,
    {
        let total = W * H;

        assert_eq!(elements.len(), total);

        // SAFETY: [[V; W]; H] has the same layout as [V; W*H]
        let mut buf = MaybeUninit::<[[V; W]; H]>::uninit();

        unsafe {
            ptr::copy_nonoverlapping(elements.as_ptr(), buf.as_mut_ptr().cast::<V>(), total);

            ArrayGrid {
                elements: buf.assume_init(),
            }
        }
    }

    fn map(&self, f: impl Fn(&Self::Item) -> V) -> Self::Output
    where
        Self::Output: Grid2D<Item = V>,
    {
        ArrayGrid {
            elements: std::array::from_fn(|y| std::array::from_fn(|x| f(&self.elements[y][x]))),
        }
    }

    fn map_with_pos(&self, f: impl Fn(&Self::Item, UVec2) -> V) -> Self::Output {
        ArrayGrid {
            elements: std::array::from_fn(|y| {
                std::array::from_fn(|x| f(&self.elements[y][x], UVec2::new(x as u32, y as u32)))
            }),
        }
    }
}

impl<T: GridStr + Copy, const W: usize, const H: usize> GridDebug for ArrayGrid<T, W, H> {}
