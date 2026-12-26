//! Specialised functionality for grids of a certain type

use crate::*;

pub trait GridFloat: Copy + PartialEq + PartialOrd + std::ops::Div<Output = Self> {
    const ZERO: Self;
}

impl GridFloat for f32 {
    const ZERO: Self = 0.0;
}
impl GridFloat for f64 {
    const ZERO: Self = 0.0;
}
