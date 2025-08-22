use std::ops::{Add, AddAssign, Div, Mul, Sub, SubAssign};
use raylib::ffi::Vector2;

#[derive(Debug, Copy, Clone)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self { x: self.x - other.x, y: self.y - other.y }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self { x: self.x * rhs, y: self.y * rhs }
    }
}

impl Mul for Vec2 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self {x: self.x * other.x, y: self.y * other.y}
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Self { x: self.x / rhs, y: self.y / rhs }
    }
}

impl Div for Vec2 {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Self {x: self.x / other.x, y: self.y / other.y}
    }
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Vec2 {
        return Vec2 {x: x, y: y};
    }

    pub fn toVector2(&self) -> Vector2 {
        return Vector2{x: self.x, y: self.y};
    }

    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(&self) -> Vec2 {
        let len = self.length();
        if len == 0.0 {
            Vec2 {x:0.0, y:0.0}
        } else {
            self.clone() / len
        }
    }

    pub fn zero() -> Vec2 {
        Vec2 {x: 0.0, y: 0.0}
    }
    pub fn right() -> Vec2 {
        Vec2 {x: 1.0, y: 0.0}
    }
    pub fn left() -> Vec2 {
        Vec2 {x: -1.0, y: 0.0}
    }
    pub fn down() -> Vec2 {
        Vec2 {x: 0.0, y: 1.0}
    }
    pub fn up() -> Vec2 {
        Vec2 {x: 0.0, y: -1.0}
    }

    pub fn distance(&self, other: Vec2) -> f32 {
        let this = self.clone();
        (this - other).length()
    }
}
