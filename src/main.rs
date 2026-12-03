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
        .attach_comp(comps::CircleRenderer::new(10.0, irond::color::RED))
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .acceleration = Vec2 { x: 0.0, y: 13.1 };
    obj.borrow()
        .get_comp::<comps::Metadata>()
        .unwrap()
        .print_name();

    ctx.update(|dt: irond::Float| {
        irond::borrow_mutably!(obj);

        if irond::input::is_key_pressed(irond::input::KeyCode::Space) {
            let rgdby = obj.get_comp_mut::<comps::RigidBody>().unwrap();
            rgdby.apply_impulse(Vec2 { x: 50.0, y: -100.0 });
        }

        true // keep going
    })
    .await;
}
