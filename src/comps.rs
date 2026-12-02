use crate::entity::Entity;
use crate::math::Float;
use crate::math::Vec2;
use macroquad::color::Color;
use macroquad::math::Rect;
use macroquad::shapes::draw_rectangle;

pub trait Component: std::any::Any + 'static {
    fn on_update(&self, owner: &mut Entity, dt: Float);
    /*
     * it's okay for it to mutably borrow its own owner
     * since the owner will call on_update of each trait
     * in rapid succession, not in parallel. might be a
     * problem with multithreading, but who cares.
     */
}

// built-in components
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Transform {
    pub position: Vec2,
    pub scale: Vec2,
    pub rotation: Float,
}
impl Component for Transform {
    fn on_update(&self, _owner: &mut Entity, _dt: Float) {}
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RigidBody {
    pub velocity: Vec2,
}
impl Component for RigidBody {
    fn on_update(&self, owner: &mut Entity, dt: Float) {
        let trfm = owner.get_comp_mut::<Transform>();
        if trfm.is_none() {
            return;
        }

        let trfm = trfm.unwrap();

        trfm.position += self.velocity * dt;
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RectRenderer {
    pub width: Float,
    pub height: Float,
    pub color: Color,
}
impl RectRenderer {
    pub fn new(w: Float, h: Float, col: Color) -> Self {
        Self {
            width: w,
            height: h,
            color: col,
        }
    }
}
impl Component for RectRenderer {
    fn on_update(&self, owner: &mut Entity, _dt: Float) {
        let trfm = owner.get_comp_mut::<Transform>();
        if trfm.is_none() {
            return;
        }
        let trfm = trfm.unwrap();

        draw_rectangle(
            trfm.position.x as f32,
            trfm.position.y as f32,
            self.width as f32,
            self.height as f32,
            self.color,
        );
    }
}
