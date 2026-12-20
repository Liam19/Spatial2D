use crate::*;

use std::{error::Error, fmt::Display};

pub struct Path {
    pub cells: Vec<UVec2>,
    pub cost: f32, // TEMP
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PathError {
    OutOfBounds,
    NoPath,
    SearchLimit,
}

impl Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Error for PathError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}
