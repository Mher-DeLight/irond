use irond::{Vec2, comps};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(comps::Metadata::new("obj1"))
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::RigidBody::new(1.0))
        .attach_comp(comps::CircleRenderer::new(0.5, irond::color::RED))
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .acceleration = Vec2::DOWN * 9.81;
    obj.borrow()
        .get_comp::<comps::Metadata>()
        .unwrap()
        .print_name();

    ctx.update(|_dt| {
        irond::borrow_for_frame!(obj);

        if !irond::input::is_key_pressed(irond::input::KeyCode::Space) {
            return true;
        }

        obj.with_comp_mut(|comp: &mut comps::RigidBody| {
            comp.apply_impulse(Vec2 { x: 1.0, y: -3.0 })
        });
        true // keep going
    })
    .await;
}
