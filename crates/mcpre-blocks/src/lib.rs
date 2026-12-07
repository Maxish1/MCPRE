// MCPRE - Block Registry
// Initial block definitions and lookup system.

use std::collections::HashMap;

pub type BlockId = u16;

pub const AIR: BlockId = 0;
pub const STONE: BlockId = 1;
pub const GRASS_BLOCK: BlockId = 2;
pub const DIRT: BlockId = 3;
pub const COBBLESTONE: BlockId = 4;
pub const OAK_PLANKS: BlockId = 5;
pub const BEDROCK: BlockId = 7;
pub const WATER: BlockId = 8;
pub const SAND: BlockId = 12;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockDefinition {
    pub id: BlockId,
    pub name: String,
    pub solid: bool,
    pub transparent: bool,
    pub hardness: u16,
}

impl BlockDefinition {
    pub fn new(
        id: BlockId,
        name: impl Into<String>,
        solid: bool,
        transparent: bool,
        hardness: u16,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            solid,
            transparent,
            hardness,
        }
    }
}

#[derive(Debug, Default)]
pub struct BlockRegistry {
    blocks: HashMap<BlockId, BlockDefinition>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        let mut registry = Self::default();

        registry.register(BlockDefinition::new(
            AIR, "air", false, true, 0,
        ));
        registry.register(BlockDefinition::new(
            STONE, "stone", true, false, 15,
        ));
        registry.register(BlockDefinition::new(
            GRASS_BLOCK, "grass_block", true, false, 3,
        ));
        registry.register(BlockDefinition::new(
            DIRT, "dirt", true, false, 3,
        ));
        registry.register(BlockDefinition::new(
            COBBLESTONE, "cobblestone", true, false, 20,
        ));
        registry.register(BlockDefinition::new(
            OAK_PLANKS, "oak_planks", true, false, 15,
        ));
        registry.register(BlockDefinition::new(
            BEDROCK, "bedrock", true, false, u16::MAX,
        ));
        registry.register(BlockDefinition::new(
            WATER, "water", false, true, 100,
        ));
        registry.register(BlockDefinition::new(
            SAND, "sand", true, false, 3,
        ));

        registry
    }

    pub fn register(&mut self, block: BlockDefinition) {
        self.blocks.insert(block.id, block);
    }

    pub fn get(&self, id: BlockId) -> Option<&BlockDefinition> {
        self.blocks.get(&id)
    }

    pub fn count(&self) -> usize {
        self.blocks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_registry_contains_stone() {
        let registry = BlockRegistry::new();

        assert_eq!(
            registry.get(STONE).unwrap().name,
            "stone"
        );
    }

    #[test]
    fn registry_contains_air() {
        let registry = BlockRegistry::new();

        assert!(!registry.get(AIR).unwrap().solid);
    }
                    }
