use std::collections::HashMap;

pub type EntityId = u64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityType {
    Player,
    Zombie,
    Skeleton,
    Creeper,
    Spider,
    Cow,
    Pig,
    Sheep,
    Chicken,
    Villager,
    Item,
}

#[derive(Debug, Clone)]
pub struct Entity {
    pub id: EntityId,
    pub entity_type: EntityType,
    pub position: Vec3,
    pub velocity: Vec3,
    pub health: f32,
    pub alive: bool,
}

impl Entity {
    pub fn new(id: EntityId, entity_type: EntityType, position: Vec3) -> Self {
        Self {
            id,
            entity_type,
            position,
            velocity: Vec3::zero(),
            health: 20.0,
            alive: true,
        }
    }

    pub fn set_position(&mut self, position: Vec3) {
        self.position = position;
    }

    pub fn damage(&mut self, amount: f32) {
        if amount <= 0.0 || !self.alive {
            return;
        }

        self.health = (self.health - amount).max(0.0);

        if self.health == 0.0 {
            self.alive = false;
        }
    }

    pub fn is_alive(&self) -> bool {
        self.alive
    }
}

pub struct EntityManager {
    entities: HashMap<EntityId, Entity>,
    next_id: EntityId,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn spawn(
        &mut self,
        entity_type: EntityType,
        position: Vec3,
    ) -> EntityId {
        let id = self.next_id;
        self.next_id += 1;

        let entity = Entity::new(id, entity_type, position);
        self.entities.insert(id, entity);

        id
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(&id)
    }

    pub fn remove(&mut self, id: EntityId) -> Option<Entity> {
        self.entities.remove(&id)
    }

    pub fn count(&self) -> usize {
        self.entities.len()
    }
}

impl Default for EntityManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_entity() {
        let mut manager = EntityManager::new();

        let id = manager.spawn(
            EntityType::Zombie,
            Vec3::new(10.0, 64.0, 10.0),
        );

        assert_eq!(manager.get(id).unwrap().entity_type, EntityType::Zombie);
    }

    #[test]
    fn damage_entity() {
        let mut entity = Entity::new(
            1,
            EntityType::Cow,
            Vec3::zero(),
        );

        entity.damage(5.0);

        assert_eq!(entity.health, 15.0);
        assert!(entity.is_alive());
    }
               }
