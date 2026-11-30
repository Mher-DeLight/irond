pub struct Entity {
    pub id: u64,
}
impl Entity {
    pub fn new(id: u64) -> Self {
        Self { id: id }
    }
}

pub struct Scene {
    pub id: u64,
    pub children: Vec<Entity>,
    pub next_entity_id: u64,
}
impl Scene {
    pub fn new(id: u64) -> Self {
        Self {
            id: id,
            children: Vec::new(),
            next_entity_id: 0,
        }
    }

    pub fn spawn_entity(&mut self) -> u64 {
        let id = self.next_entity_id;
        self.children.push(Entity::new(id));
        self.next_entity_id += 1;
        id
    }
}
