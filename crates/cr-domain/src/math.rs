//! cr-domain::math — vectores propios del dominio (sin depender de glam).

/// Vector de 3 componentes (posición, rotación, normal).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Vector de 2 componentes (UV).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub u: f32,
    pub v: f32,
}

impl Vec2 {
    pub const fn new(u: f32, v: f32) -> Self {
        Self { u, v }
    }
}
