use irond::{Vec2, comps, get_comp};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::RigidBody::default())
        .attach_comp(comps::RectRenderer::new(10.0, 10.0, irond::color::RED));
    obj.borrow_mut()
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .acceleration = Vec2 { x: 0.0, y: 9.81 };

    ctx.update(|_dt: irond::Float| {
        irond::borrow_mutably!(obj);

        let trfm = get_comp!(obj, Transform).unwrap();
        println!("x: {} y: {}", trfm.position.x, trfm.position.y);

        true
    })
    .await;
}
