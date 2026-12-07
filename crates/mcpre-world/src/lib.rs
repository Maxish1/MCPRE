// MCPRE - World and Chunk System
// Initial world engine foundation.

use std::collections::HashMap;

pub const CHUNK_WIDTH: usize = 16;
pub const CHUNK_HEIGHT: usize = 384;
pub const CHUNK_VOLUME: usize = CHUNK_WIDTH * CHUNK_WIDTH * CHUNK_HEIGHT;

/// Basic block identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BlockId(pub u16);

pub const AIR: BlockId = BlockId(0);
pub const STONE: BlockId = BlockId(1);
pub const DIRT: BlockId = BlockId(2);
pub const GRASS_BLOCK: BlockId = BlockId(3);

/// A position in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// A 16 × 384 × 16 world chunk.
#[derive(Debug, Clone)]
pub struct Chunk {
    pub blocks: Vec<BlockId>,
}

impl Default for Chunk {
    fn default() -> Self {
        Self {
            blocks: vec![AIR; CHUNK_VOLUME],
        }
    }
}

impl Chunk {
    fn index(x: usize, y: usize, z: usize) -> Option<usize> {
        if x >= CHUNK_WIDTH || z >= CHUNK_WIDTH || y >= CHUNK_HEIGHT {
            return None;
        }

        Some((y * CHUNK_WIDTH + z) * CHUNK_WIDTH + x)
    }

    pub fn get_block(
        &self,
        x: usize,
        y: usize,
        z: usize,
    ) -> Option<BlockId> {
        let index = Self::index(x, y, z)?;
        self.blocks.get(index).copied()
    }

    pub fn set_block(
        &mut self,
        x: usize,
        y: usize,
        z: usize,
        block: BlockId,
    ) -> bool {
        let Some(index) = Self::index(x, y, z) else {
            return false;
        };

        self.blocks[index] = block;
        true
    }
}

/// Coordinates identifying a chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

/// World containing loaded chunks.
#[derive(Debug, Default)]
pub struct World {
    pub chunks: HashMap<ChunkPos, Chunk>,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_chunk(&mut self, position: ChunkPos) {
        self.chunks.entry(position).or_default();
    }

    pub fn get_chunk(&self, position: &ChunkPos) -> Option<&Chunk> {
        self.chunks.get(position)
    }

    pub fn get_chunk_mut(
        &mut self,
        position: &ChunkPos,
    ) -> Option<&mut Chunk> {
        self.chunks.get_mut(position)
    }

    pub fn unload_chunk(&mut self, position: &ChunkPos) -> bool {
        self.chunks.remove(position).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_starts_with_air() {
        let chunk = Chunk::default();
        assert_eq!(chunk.get_block(0, 0, 0), Some(AIR));
    }

    #[test]
    fn chunk_can_set_and_get_block() {
        let mut chunk = Chunk::default();

        assert!(chunk.set_block(2, 10, 3, STONE));
        assert_eq!(chunk.get_block(2, 10, 3), Some(STONE));
    }

    #[test]
    fn world_can_load_chunk() {
        let mut world = World::new();
        let position = ChunkPos { x: 0, z: 0 };

        world.load_chunk(position);

        assert!(world.get_chunk(&position).is_some());
    }
          }
