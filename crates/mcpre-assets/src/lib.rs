use std::collections::HashMap;

pub type AssetId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetType {
    Texture,
    Model,
    Sound,
    Animation,
    Font,
    Other,
}

#[derive(Debug, Clone)]
pub struct Asset {
    pub id: AssetId,
    pub name: String,
    pub path: String,
    pub asset_type: AssetType,
}

pub struct AssetRegistry {
    assets: HashMap<AssetId, Asset>,
    next_id: AssetId,
}

impl AssetRegistry {
    pub fn new() -> Self {
        Self {
            assets: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn register(
        &mut self,
        name: &str,
        path: &str,
        asset_type: AssetType,
    ) -> AssetId {
        let id = self.next_id;
        self.next_id += 1;

        self.assets.insert(
            id,
            Asset {
                id,
                name: name.to_string(),
                path: path.to_string(),
                asset_type,
            },
        );

        id
    }

    pub fn get(&self, id: AssetId) -> Option<&Asset> {
        self.assets.get(&id)
    }

    pub fn find_by_name(&self, name: &str) -> Option<&Asset> {
        self.assets.values().find(|asset| asset.name == name)
    }

    pub fn count(&self) -> usize {
        self.assets.len()
    }
}

impl Default for AssetRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_texture() {
        let mut registry = AssetRegistry::new();

        let id = registry.register(
            "terrain",
            "textures/terrain.png",
            AssetType::Texture,
        );

        assert_eq!(
            registry.get(id).unwrap().asset_type,
            AssetType::Texture
        );
    }

    #[test]
    fn finds_asset_by_name() {
        let mut registry = AssetRegistry::new();
        registry.register("player", "models/player", AssetType::Model);

        assert!(registry.find_by_name("player").is_some());
    }
}
