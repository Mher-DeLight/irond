#[macroquad::main("irond simulation")]
async fn main() {
    #[allow(unused_mut)]
    let mut ctx = irond::Context::new();
    while ctx.running() {
        ctx.tick().await;
    }
}
