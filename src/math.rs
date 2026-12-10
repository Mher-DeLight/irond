pub use crate::types::Float;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

pub const DEF_PIXELS_PER_METER: Float = 64.0;

#[derive(Debug, Copy, Clone, PartialEq, Default)]
pub struct Vec2 {
    pub x: Float,
    pub y: Float,
}

impl Vec2 {
    pub fn new(x: Float, y: Float) -> Self {
        Self { x: x, y: y }
    }

    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const UP: Self = Self { x: 0.0, y: -1.0 };
    pub const DOWN: Self = Self { x: 0.0, y: 1.0 };
    pub const RIGHT: Self = Self { x: 1.0, y: 0.0 };
    pub const LEFT: Self = Self { x: -1.0, y: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0 };
}

macro_rules! impl_vec2_ops {
    ($($trait:ident, $method:ident, $assign_trait:ident, $assign_method:ident, $op:tt, $asop: tt);+) => {
        $(
            impl $trait for Vec2 {
                type Output = Self;
                fn $method(self, rhs: Self) -> Self {
                    Self { x: self.x $op rhs.x, y: self.y $op rhs.y }
                }
            }

            impl $assign_trait for Vec2 {
                fn $assign_method(&mut self, rhs: Self) {
                    self.x $asop rhs.x;
                    self.y $asop rhs.y;
                }
            }

            impl $trait<Float> for Vec2 {
                type Output = Self;
                fn $method(self, rhs: Float) -> Self {
                    Self { x: self.x $op rhs, y: self.y $op rhs }
                }
            }

            impl $assign_trait<Float> for Vec2 {
                fn $assign_method(&mut self, rhs: Float) {
                    self.x $asop rhs;
                    self.y $asop rhs;
                }
            }
        )+
    };
}

impl_vec2_ops!(
    Add, add, AddAssign, add_assign, +, +=;
    Sub, sub, SubAssign, sub_assign, -, -=;
    Mul, mul, MulAssign, mul_assign, *, *=;
    Div, div, DivAssign, div_assign, /, /=
);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_vec2_ops() {
        let a = Vec2 { x: 10.0, y: -3.0 };
        let b = Vec2 { x: 4.0, y: 2.0 };

        assert_eq!(a + b, Vec2 { x: 14.0, y: -1.0 });
        assert_eq!(a - b, Vec2 { x: 6.0, y: -5.0 });
        assert_eq!(b - a, Vec2 { x: -6.0, y: 5.0 });
        assert_eq!(a * b, Vec2 { x: 40.0, y: -6.0 });
        assert_eq!(a / b, Vec2 { x: 2.5, y: -1.5 })
    }

    #[test]
    fn test_vec2_scalar() {
        let a = Vec2 { x: 4.0, y: 7.0 };
        assert_eq!(a + 5.0, Vec2 { x: 9.0, y: 12.0 });
        assert_eq!(a - 5.0, Vec2 { x: -1.0, y: 2.0 });
        assert_eq!(a * 3.0, Vec2 { x: 12.0, y: 21.0 });
        assert_eq!(a / 2.0, Vec2 { x: 2.0, y: 3.5 });
    }
}
