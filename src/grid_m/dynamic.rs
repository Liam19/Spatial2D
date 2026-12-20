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

    pub fn from_elements(elements: Vec<T>, size: UVec2) -> Option<Self> {
        //         assert!(
        //             elements.len() == size.element_product() as usize,
        //             "Number of elements does not match size"
        //         );
        //
        //         Self { elements, size }
        todo!()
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
        // const { assert!(size.x <= u32::MAX as usize && size.y <= u32::MAX as usize) };

        Self {
            elements: size.positions().into_iter().map(|p| f(p)).collect_vec(),
            size,
        }
    }
}

impl<T> super::r#trait::Grid2D for Grid<T> {
    type Item = T;

    fn size(&self) -> UVec2 {
        self.size
    }

    fn as_slice(&self) -> &[Self::Item] {
        &self.elements
    }
}

impl<T> super::r#trait::GridMut for Grid<T> {
    fn as_slice_mut(&mut self) -> &mut [Self::Item] {
        &mut self.elements
    }
}
