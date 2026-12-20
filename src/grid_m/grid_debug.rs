use crate::*;

pub trait GridDebug: Grid2D
where
    Self::Item: GridStr,
{
    // fn colour_at_pos(&self, pos: UVec2, f: impl Fn(Self::Item, UVec2) -> &'a str) -> &str;

    fn str_at_pos(&self, pos: UVec2) -> String {
        self.get(pos).to_grid_str()
    }

    /// TODO - auto formatting for longer strings
    fn debug_str(&self) -> String {
        let last_col = self.size().x - 1;

        let mut s = String::new();

        for pos in self.size().positions() {
            s += &format!(
                "{}{}",
                self.str_at_pos(pos),
                if pos.x == last_col { "\n" } else { " " }
            );
        }

        s
    }

    fn debug_console(&self) {
        println!("{}", self.debug_str());
    }
}

pub trait GridStr {
    fn to_grid_str(&self) -> String;
}

macro_rules! impl_grid_str_int {
    ($($t:ty),*) => {
        $(
            impl GridStr for $t {
                #[inline]
                fn to_grid_str(&self) -> String {
                    self.to_string()
                }
            }
        )*
    };
}

macro_rules! impl_grid_str_float {
    ($($t:ty),*) => {
        $(
            impl GridStr for $t {
                #[inline]
                fn to_grid_str(&self) -> String {
                    format!("{:.1}", self)
                }
            }
        )*
    };
}

impl_grid_str_int!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

impl_grid_str_float!(f32, f64);

impl GridStr for bool {
    fn to_grid_str(&self) -> String {
        match self {
            true => String::from("#"),
            false => String::from("."),
        }
    }
}
