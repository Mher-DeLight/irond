use crate::comps::{Component, RectCollider, Transform};
use crate::types::{EntityId, SceneId};
use crate::{DEF_PIXELS_PER_METER, Float};
use std::collections::HashMap;

pub struct Entity {
    pub id: EntityId,
    pub comps: Vec<Box<dyn Component>>,
}
impl Entity {
    pub fn new(id: EntityId) -> Self {
        Self {
            id: id,
            comps: Vec::new(),
        }
    }

    pub fn has_comp<T: Component>(&self) -> bool {
        let type_id = std::any::TypeId::of::<T>();

        self.comps
            .iter()
            .any(|comp| comp.as_ref().type_id() == type_id)
    }

    pub fn get_comp<T: Component>(&self) -> Option<&T> {
        let type_id = std::any::TypeId::of::<T>();

        self.comps
            .iter()
            .find(|comp| comp.as_ref().type_id() == type_id)
            .and_then(|comp| (comp.as_ref() as &dyn std::any::Any).downcast_ref::<T>())
    }

    pub fn get_comp_mut<T: Component>(&mut self) -> Option<&mut T> {
        let type_id = std::any::TypeId::of::<T>();

        self.comps
            .iter_mut()
            .find(|comp| comp.as_ref().type_id() == type_id)
            .and_then(|comp| (comp.as_mut() as &mut dyn std::any::Any).downcast_mut::<T>())
    }

    pub fn attach_comp<T: Component>(&mut self, comp: T) -> &mut Self {
        let mut cmp = Box::new(comp);
        cmp.on_attach(self);
        self.comps.push(cmp);
        self // return self for chained attachments
    }

    pub fn with_comp_mut<T: Component, F: Fn(&mut T)>(&mut self, f: F) {
        if let Some(comp) = self.get_comp_mut::<T>() {
            f(comp);
        }
    }

    pub fn with_comp<T: Component, F: Fn(&T) -> ()>(&self, f: F) {
        if let Some(comp) = self.get_comp::<T>() {
            f(comp);
        }
    }

    fn tick(&mut self, dt: Float, pixels_per_meter: Float) {
        let component_count = self.comps.len();
        let mut index = 0;

        for _ in 0..component_count {
            let mut comp = self.comps.remove(index);
            comp.on_update_with_scale(self, dt, pixels_per_meter);
            self.comps.insert(index.min(self.comps.len()), comp);
            // is ordering at the end really necessary?
            index += 1;
        }
    }

    fn notify_collision_enter(&mut self, other: EntityId) {
        let component_count = self.comps.len();
        let mut index = 0;

        for _ in 0..component_count {
            let mut comp = self.comps.remove(index);
            comp.on_collision_enter(self, other);
            self.comps.insert(index.min(self.comps.len()), comp);
            index += 1;
        }
    }
}

pub struct Scene {
    pub id: SceneId,
    pub children: Vec<EntityRef>,
    pub next_entity_id: EntityId,
}
impl Scene {
    pub fn new(id: SceneId) -> Self {
        Self {
            id: id,
            children: Vec::new(),
            next_entity_id: 0,
        }
    }

    pub fn spawn_entity(&mut self) -> EntityRef {
        let id: EntityId = self.next_entity_id;
        let child: EntityRef = Rc::new(RefCell::new(Entity::new(id)));

        self.children.push(child.clone());
        self.next_entity_id += 1;
        child
    }

    pub fn tick(&mut self, dt: Float) {
        self.tick_with_scale(dt, DEF_PIXELS_PER_METER);
    }

    pub(crate) fn tick_with_scale(&mut self, dt: Float, pixels_per_meter: Float) {
        for child in &self.children {
            child.borrow_mut().tick(dt, pixels_per_meter);
        }

        self.update_collisions();
    }

    fn update_collisions(&mut self) {
        let colliders: Vec<(EntityId, (Float, Float, Float, Float))> = self
            .children
            .iter()
            .filter_map(|child| {
                let entity = child.borrow();
                let collider = entity.get_comp::<RectCollider>()?;
                let transform = entity.get_comp::<Transform>()?;
                Some((
                    entity.id,
                    collider.bounds(transform.position, transform.scale),
                ))
            })
            .collect();

        let mut collisions: HashMap<EntityId, Vec<EntityId>> = colliders
            .iter()
            .map(|(entity_id, _)| (*entity_id, Vec::new()))
            .collect();

        for first in 0..colliders.len() {
            for second in (first + 1)..colliders.len() {
                let (first_id, first_bounds) = colliders[first];
                let (second_id, second_bounds) = colliders[second];
                if RectCollider::bounds_overlap(first_bounds, second_bounds) {
                    collisions.get_mut(&first_id).unwrap().push(second_id);
                    collisions.get_mut(&second_id).unwrap().push(first_id);
                }
            }
        }

        for child in &self.children {
            let mut entity = child.borrow_mut();
            let entity_id = entity.id;
            let current_contacts = collisions.remove(&entity_id).unwrap_or_default();
            let previous_contacts = entity
                .get_comp::<RectCollider>()
                .map(|collider| collider.colliding_with.clone())
                .unwrap_or_default();

            if let Some(collider) = entity.get_comp_mut::<RectCollider>() {
                collider.colliding_with = current_contacts.clone();
            }

            for other in current_contacts {
                if !previous_contacts.contains(&other) {
                    entity.notify_collision_enter(other);
                }
            }
        }
    }
}

use std::cell::RefCell;
use std::rc::Rc;

pub type SceneRef = Rc<RefCell<Scene>>;
pub type EntityRef = Rc<RefCell<Entity>>;
