use crate::entity::Entity;
use crate::math::Float;
use crate::math::Vec2;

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
