use crate::*;

pub struct Path {
    pub cells: Vec<UVec2>,
    pub cost: f32,
}

pub struct PathError;
