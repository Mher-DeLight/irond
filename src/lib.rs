pub struct Context {
    running: bool,
}
impl Context {
    pub fn new() -> Self {
        Self { running: true }
    }
    pub fn running(&self) -> bool {
        self.running
    }
}
