struct Entity {
    pub id: u64,
}
impl Entity {
    pub fn new(id: u64) -> Self {
        Self { id: id }
    }
}

struct Scene {
    pub id: u64,
    pub children: Vec<Entity>,
}
impl Scene {
    pub fn new(id: u64) -> Self {
        Self {
            id: id,
            children: Vec::new(),
        }
    }
}
