use irond::{Vec2, comps};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::RigidBody::default())
        .attach_comp(comps::CircleRenderer::new(10.0, irond::color::RED))
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .acceleration = Vec2 { x: 0.0, y: 9.81 };

    ctx.update(|_dt: irond::Float| true).await;
}
