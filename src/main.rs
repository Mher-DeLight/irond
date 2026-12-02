use irond::Vec2;
use macroquad::color::RED;

// todo: actually implement scene and context updates
// making them call the update of every object and their
// components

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
        .attach_comp(irond::comps::RectRenderer::new(10.0, 10.0, RED));
    obj.borrow_mut()
        .get_comp_mut::<irond::comps::RigidBody>()
        .unwrap()
        .acceleration = Vec2 { x: 0.0, y: 9.81 };

    ctx.update(|_dt: irond::Float| {
        let obj = obj.borrow_mut();
        let trfm = obj.get_comp::<irond::comps::Transform>().unwrap();
        println!("x: {} y: {}", trfm.position.x, trfm.position.y);

        true
    })
    .await;
}
