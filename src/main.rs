#[macroquad::main("irond simulation")]
async fn main() {
    let mut ctx = irond::Context::new();
    let scn = ctx.new_scene();
    let obj = scn.borrow_mut().spawn_entity();

    ctx.update(|_dt: irond::Float| {
        let obj = obj.borrow_mut();
        println!("{}", obj.id);

        false
    })
    .await;
}
