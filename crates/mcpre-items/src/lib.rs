use std::collections::HashMap;

pub type ItemId = u16;

pub const AIR: ItemId = 0;
pub const STONE: ItemId = 1;
pub const DIRT: ItemId = 2;
pub const GRASS_BLOCK: ItemId = 3;
pub const OAK_PLANKS: ItemId = 4;
pub const DIAMOND: ItemId = 5;
pub const IRON_INGOT: ItemId = 6;
pub const STICK: ItemId = 7;
pub const APPLE: ItemId = 8;

#[derive(Debug, Clone)]
pub struct ItemDefinition {
    pub id: ItemId,
    pub name: String,
    pub max_stack: u8,
    pub durable: bool,
}

pub struct ItemRegistry {
    items: HashMap<ItemId, ItemDefinition>,
}

impl ItemRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            items: HashMap::new(),
        };

        registry.register(AIR, "Air", 0, false);
        registry.register(STONE, "Stone", 64, false);
        registry.register(DIRT, "Dirt", 64, false);
        registry.register(GRASS_BLOCK, "Grass Block", 64, false);
        registry.register(OAK_PLANKS, "Oak Planks", 64, false);
        registry.register(DIAMOND, "Diamond", 64, false);
        registry.register(IRON_INGOT, "Iron Ingot", 64, false);
        registry.register(STICK, "Stick", 64, false);
        registry.register(APPLE, "Apple", 64, false);

        registry
    }

    pub fn register(
        &mut self,
        id: ItemId,
        name: &str,
        max_stack: u8,
        durable: bool,
    ) {
        self.items.insert(
            id,
            ItemDefinition {
                id,
                name: name.to_string(),
                max_stack,
                durable,
            },
        );
    }

    pub fn get(&self, id: ItemId) -> Option<&ItemDefinition> {
        self.items.get(&id)
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }
}

impl Default for ItemRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemStack {
    pub item_id: ItemId,
    pub count: u8,
}

impl ItemStack {
    pub fn new(item_id: ItemId, count: u8) -> Self {
        Self { item_id, count }
    }

    pub fn is_empty(&self) -> bool {
        self.item_id == AIR || self.count == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_contains_items() {
        let registry = ItemRegistry::new();
        assert!(registry.get(DIAMOND).is_some());
    }

    #[test]
    fn stack_can_be_empty() {
        let stack = ItemStack::new(AIR, 0);
        assert!(stack.is_empty());
    }
      }
