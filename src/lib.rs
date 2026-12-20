// mod direction;
mod dir;
// mod matrix_module;
pub mod grid_m;
mod rect;
mod rect_scalar;
// mod rectangle;
mod vec2_traits;

// pub use direction::*;
pub use dir::*;
// pub use matrix_module::*;
pub use grid_m::*;
pub use rect::*;
pub use rect_scalar::*;
// pub use rectangle::*;
pub use vec2_traits::*;

pub(crate) use rng::*;

#[cfg(not(feature = "bevy"))]
pub use glam::{IVec2, UVec2, Vec2};
#[cfg(not(feature = "bevy"))]
pub use hashbrown::{HashMap, HashSet};

pub(crate) use itertools::Itertools;
pub(crate) use std::fmt::Debug;
pub(crate) use std::hint::unreachable_unchecked;

#[cfg(feature = "bevy")]
pub(crate) use bevy::prelude::Reflect;
#[cfg(feature = "bevy")]
pub use bevy::{
    math::{IVec2, UVec2, Vec2},
    platform::collections::{HashMap, HashSet},
};

//TEMP:
use core::ops::Range;
/// Wraps a value around a specified range.
///
/// Given a value and a range, this function ensures that the value wraps around
/// to stay within the range. For example, a value of -1 with a range of `0..32`
/// will wrap to `31`, and a value of `32` will wrap to `0`.
///
/// # Examples
/// ```
/// # use spatial2d::wrap_i32;
/// let result = wrap_i32(-1, 0..32);
/// assert_eq!(result, 31);
///
/// let result = wrap_i32(32, 0..32);
/// assert_eq!(result, 0);
/// ```
#[inline]
pub(crate) fn wrap_i32(value: i32, range: Range<i32>) -> i32 {
    let size = range.end - range.start;

    ((value - range.start) % size + size) % size + range.start
}
