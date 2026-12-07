use mcpre_blocks::{
    BlockId, AIR, DIRT, GRASS_BLOCK, STONE,
};

pub const CHUNK_SIZE: usize = 16;

#[derive(Debug, Clone)]
pub struct GeneratedColumn {
    pub x: usize,
    pub z: usize,
    pub blocks: Vec<BlockId>,
}

pub struct WorldGenerator {
    pub seed: u64,
    pub base_height: usize,
}

impl WorldGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            base_height: 64,
        }
    }

    pub fn generate_height(&self, x: usize, z: usize) -> usize {
        let noise = self.seed
            .wrapping_add((x as u64).wrapping_mul(341873128712))
            .wrapping_add((z as u64).wrapping_mul(132897987541));

        let variation = (noise % 7) as usize;
        self.base_height.saturating_sub(3) + variation
    }

    pub fn generate_column(
        &self,
        x: usize,
        z: usize,
        world_height: usize,
    ) -> GeneratedColumn {
        let height = self.generate_height(x, z).min(world_height);

        let mut blocks = vec![AIR; world_height];

        for y in 0..height {
            blocks[y] = if y == height - 1 {
                GRASS_BLOCK
            } else if y >= height.saturating_sub(4) {
                DIRT
            } else {
                STONE
            };
        }

        GeneratedColumn { x, z, blocks }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_column() {
        let generator = WorldGenerator::new(12345);
        let column = generator.generate_column(0, 0, 128);

        assert_eq!(column.blocks.len(), 128);
        assert_ne!(column.blocks[0], AIR);
    }

    #[test]
    fn same_seed_is_repeatable() {
        let generator = WorldGenerator::new(12345);

        let first = generator.generate_height(5, 8);
        let second = generator.generate_height(5, 8);

        assert_eq!(first, second);
    }
          }
