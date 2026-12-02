use irond::Vec2;

#[macroquad::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(irond::comps::Transform::default());
    obj.borrow_mut()
        .attach_comp(irond::comps::RigidBody::default());
    obj.borrow_mut()
        .get_comp_mut::<irond::comps::RigidBody>()
        .unwrap()
        .velocity = Vec2 { x: 5.0, y: 2.0 };

    ctx.update(|_dt: irond::Float| {
        let obj = obj.borrow_mut();
        println!("{}", obj.id);

        false
    })
    .await;
}
