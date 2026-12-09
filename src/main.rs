use irond::{Vec2, borrow_for_frame, comps};

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(comps::Metadata::new("obj1"))
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::CircleRenderer::new(0.5, irond::color::RED))
        .attach_comp(
            comps::RigidBody::new(1.0)
                .with_acceleration(Vec2::DOWN * 9.81)
                .with_velocity(Vec2::LEFT * 5.0),
        );

    obj.borrow_mut()
        .with_comp_mut(|comp: &mut comps::Transform| {
            comp.position = ctx.screen_center_m();
        });

    let scn2 = ctx.new_scene();
    let obj2 = scn2.borrow_mut().spawn_entity();
    obj2.borrow_mut()
        .attach_comp(comps::Metadata::new("obj2"))
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::CircleRenderer::new(1.0, irond::color::BLUE))
        .attach_comp(
            comps::RigidBody::new(1.0)
                .with_acceleration(Vec2::DOWN * 9.81)
                .with_velocity(Vec2::RIGHT * 5.0),
        );

    obj2.borrow_mut()
        .with_comp_mut(|comp: &mut comps::Transform| {
            comp.position = ctx.screen_center_m();
        });

    ctx.on_scene_change(|from, to| {
        println!("changed scene from scene id {} to scene id {}", from, to)
    });

    irond::mainloop!(ctx, {
        borrow_for_frame!(obj, obj2);

        if irond::input::is_key_pressed(irond::input::KeyCode::Space) {
            ctx.set_active_scene_id(1 - ctx.active_scene_id);
        }
    });
}
