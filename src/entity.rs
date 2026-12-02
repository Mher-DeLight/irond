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
    pub children: Vec<EntityRef>,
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

    pub fn spawn_entity(&mut self) -> EntityRef {
        let id = self.next_entity_id;
        let child: EntityRef = Rc::new(RefCell::new(Entity::new(id)));

        self.children.push(child.clone());
        self.next_entity_id += 1;
        child
    }
}

use std::cell::RefCell;
use std::rc::Rc;

pub type SceneRef = Rc<RefCell<Scene>>;
pub type EntityRef = Rc<RefCell<Entity>>;
