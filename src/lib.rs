mod dir;
pub mod grid_m;
mod line;
mod path;
mod rect;
mod rect_scalar;
mod vec2_traits;

pub use dir::*;
pub use grid_m::*;
pub use line::*;
pub(crate) use path::*;
pub use rect::*;
pub use rect_scalar::*;
pub use vec2_traits::*;

pub(crate) use rng::*;
pub(crate) use utils::*;

#[cfg(not(feature = "bevy"))]
pub use glam::{IVec2, UVec2, Vec2, Vec2Swizzles};
#[cfg(not(feature = "bevy"))]
pub use hashbrown::{HashMap, HashSet};

// pub(crate) use core::fmt;
pub(crate) use itertools::Itertools;
pub(crate) use rayon::prelude::*;
pub(crate) use std::{
    fmt::{Debug, Display},
    hash::Hash,
    hint::unreachable_unchecked,
};

#[cfg(feature = "bevy")]
pub(crate) use bevy::prelude::Reflect;
#[cfg(feature = "bevy")]
pub use bevy::{
    math::{IVec2, UVec2, Vec2}, // Vec2Swizzles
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
