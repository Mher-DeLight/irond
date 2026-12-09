use irond::comps;

#[irond::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();
    obj.borrow_mut()
        .attach_comp(comps::Metadata::new("obj1"))
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::CircleRenderer::new(0.5, irond::color::RED));

    obj.borrow_mut()
        .with_comp_mut(|comp: &mut comps::Transform| {
            comp.position = ctx.screen_center_m();
        });

    let scn2 = ctx.new_scene();
    let obj2 = scn2.borrow_mut().spawn_entity();
    obj2.borrow_mut()
        .attach_comp(comps::Metadata::new("obj2"))
        .attach_comp(comps::Transform::default())
        .attach_comp(comps::CircleRenderer::new(1.0, irond::color::BLUE));

    obj.borrow_mut()
        .with_comp_mut(|comp: &mut comps::Transform| {
            comp.position = ctx.screen_center_m();
        });
}
