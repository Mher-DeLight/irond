use irond::{Vec2, comps};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    ctx.bg_color = irond::color::WHITE;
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
    obj.borrow_mut()
        .get_comp_mut::<comps::RigidBody>()
        .unwrap()
        .velocity += Vec2::RIGHT * 5.0;
    obj.borrow()
        .get_comp::<comps::Metadata>()
        .unwrap()
        .print_name();

    obj.borrow_mut()
        .with_comp_mut(|comp: &mut comps::Transform| {
            comp.position = ctx.screen_center_m();
        });

    let screen_dim = ctx.screen_dimensions_m();
    const RADIUS: irond::Float = 0.5;

    ctx.update(|_dt| {
        irond::borrow_for_frame!(obj);

        let pos = obj.get_comp::<comps::Transform>().unwrap().position;
        obj.with_comp_mut(|comp: &mut comps::RigidBody| {
            if pos.y + RADIUS >= screen_dim.y {
                comp.velocity.y = comp.velocity.y.abs() * -1.0;
            }
            if pos.x + RADIUS >= screen_dim.x {
                comp.velocity.x = comp.velocity.x.abs() * -1.0;
            }
            if pos.y - RADIUS <= 0.0 {
                comp.velocity.y = comp.velocity.y.abs() * 1.0;
            }
            if pos.x - RADIUS <= 0.0 {
                comp.velocity.x = comp.velocity.x.abs() * 1.0;
            }
        });
        true // keep going
    })
    .await;
}
