use irond::{Vec2, comps};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();

    irond::ready!(ctx, {
        irond::borrow_ready!(obj);

        obj.attach_comp(comps::Metadata::new("obj1"))
            .attach_comp(comps::Transform::new().with_position(ctx.screen_center_m()))
            .attach_comp(comps::CircleRenderer::new(0.5, irond::color::RED))
            .attach_comp(comps::RigidBody::new(1.0).with_acceleration(Vec2::DOWN * 9.81));
    });

    irond::mainloop!(ctx, {
        irond::borrow_for_frame!(obj);

        if irond::input::is_key_pressed(irond::input::KeyCode::Space) {
            obj.with_comp_mut(|comp: &mut comps::RigidBody| {
                comp.velocity.y = -5.0;
            });
        }
    });
}
