use crate::entity::Entity;
use crate::math::Float;
use crate::math::Vec2;
use crate::types::EntityId;
use macroquad::color::Color;
use macroquad::shapes::draw_circle;
use macroquad::shapes::draw_rectangle;

pub trait Component: std::any::Any + 'static {
    fn on_attach(&mut self, _owner: &mut Entity) {}
    fn on_update(&mut self, _owner: &mut Entity, _dt: Float) {}
    fn on_collision_enter(&mut self, _owner: &mut Entity, _other: EntityId) {}
    fn on_update_with_scale(&mut self, owner: &mut Entity, dt: Float, _pixels_per_meter: Float) {
        self.on_update(owner, dt);
    }
    /*
     * it's okay for it to mutably borrow its own owner
     * since the owner will call on_update of each trait
     * in rapid succession, not in parallel. might be a
     * problem with multithreading, but who cares.
     */
}

// built-in components
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Metadata {
    pub name: String,
}
impl Metadata {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }

    pub fn print_name(&self) {
        // mainly for debugging
        println!("{}", self.name);
    }
}
impl Component for Metadata {}

#[derive(Debug, Clone, PartialEq)]
pub struct Transform {
    pub position: Vec2,
    pub scale: Vec2,
    pub rotation: Float,
}
impl Transform {
    pub fn new() -> Self {
        Self {
            position: Vec2 { x: 0.0, y: 0.0 },
            scale: Vec2 { x: 1.0, y: 1.0 },
            rotation: 0.0,
        }
    }

    pub fn with_position(mut self, pos: Vec2) -> Self {
        self.position = pos;
        self
    }
    pub fn with_scale(mut self, scale: Vec2) -> Self {
        self.scale = scale;
        self
    }
    pub fn with_rotation(mut self, rot: Float) -> Self {
        self.rotation = rot;
        self
    }
}
impl Component for Transform {}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RectCollider {
    pub width: Float,
    pub height: Float,
    pub colliding_with: Vec<EntityId>,
}
impl RectCollider {
    pub fn new(width: Float, height: Float) -> Self {
        Self {
            width,
            height,
            colliding_with: Vec::new(),
        }
    }

    pub(crate) fn bounds(&self, position: Vec2, scale: Vec2) -> (Float, Float, Float, Float) {
        let width = self.width * scale.x.abs();
        let height = self.height * scale.y.abs();
        (
            position.x,
            position.y,
            position.x + width,
            position.y + height,
        )
    }

    pub(crate) fn bounds_overlap(
        first: (Float, Float, Float, Float),
        second: (Float, Float, Float, Float),
    ) -> bool {
        first.0 < second.2 && first.2 > second.0 && first.1 < second.3 && first.3 > second.1
    }
}
impl Component for RectCollider {}

#[derive(Debug, Clone, PartialEq)]
pub struct RigidBody {
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub inv_mass: Float,
}
impl RigidBody {
    pub fn new(mass: Float) -> Self {
        Self {
            velocity: Vec2 { x: 0.0, y: 0.0 },
            acceleration: Vec2 { x: 0.0, y: 0.0 },
            inv_mass: if mass == 0.0 { 0.0 } else { 1.0 / mass },
        }
    }

    // with- methods
    pub fn with_velocity(mut self, v: Vec2) -> Self {
        self.velocity = v;
        self
    }
    pub fn with_acceleration(mut self, a: Vec2) -> Self {
        self.acceleration = a;
        self
    }
    pub fn with_mass(mut self, m: Float) -> Self {
        if m == 0.0 {
            self.inv_mass = 0.0;
        } else {
            self.inv_mass = 1.0 / m;
        }
        self
    }

    // physics
    pub fn mass(&self) -> Float {
        1.0 / self.inv_mass
    }

    pub fn apply_force(&mut self, force: Vec2) {
        self.acceleration += force * self.inv_mass;
    }
    pub fn apply_impulse(&mut self, impulse: Vec2) {
        self.velocity += impulse * self.inv_mass;
    }
}
impl Component for RigidBody {
    fn on_update(&mut self, owner: &mut Entity, dt: Float) {
        let Some(trfm) = owner.get_comp_mut::<Transform>() else {
            return;
        };

        // semi-implicit Euler integration
        self.velocity += self.acceleration * dt;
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
    fn on_update_with_scale(&mut self, owner: &mut Entity, _dt: Float, pixels_per_meter: Float) {
        let Some(trfm) = owner.get_comp_mut::<Transform>() else {
            return;
        };
        let pos = trfm.position;

        draw_rectangle(
            (pos.x * pixels_per_meter) as f32,
            (pos.y * pixels_per_meter) as f32,
            (self.width * pixels_per_meter) as f32,
            (self.height * pixels_per_meter) as f32,
            self.color,
        );
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CircleRenderer {
    pub radius: Float,
    pub color: Color,
}
impl CircleRenderer {
    pub fn new(r: Float, col: Color) -> Self {
        Self {
            radius: r,
            color: col,
        }
    }
}
impl Component for CircleRenderer {
    fn on_update_with_scale(&mut self, owner: &mut Entity, _dt: Float, pixels_per_meter: Float) {
        let Some(trfm) = owner.get_comp_mut::<Transform>() else {
            return;
        };
        let pos = trfm.position;

        draw_circle(
            (pos.x * pixels_per_meter) as f32,
            (pos.y * pixels_per_meter) as f32,
            (self.radius * pixels_per_meter) as f32,
            self.color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_collider_detects_area_overlap_but_not_edge_contact() {
        let collider = RectCollider::new(2.0, 3.0);
        let first = collider.bounds(Vec2::new(1.0, 1.0), Vec2::ONE);
        let overlapping = RectCollider::new(1.0, 1.0).bounds(Vec2::new(2.0, 2.0), Vec2::ONE);
        let touching = RectCollider::new(1.0, 1.0).bounds(Vec2::new(3.0, 1.0), Vec2::ONE);

        assert!(RectCollider::bounds_overlap(first, overlapping));
        assert!(!RectCollider::bounds_overlap(first, touching));
    }
}
