use mcpre_items::{ItemId, ItemStack};
use std::collections::HashMap;

pub type RecipeId = u32;

#[derive(Debug, Clone)]
pub struct Ingredient {
    pub item_id: ItemId,
    pub count: u8,
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub id: RecipeId,
    pub ingredients: Vec<Ingredient>,
    pub output: ItemStack,
}

pub struct RecipeRegistry {
    recipes: HashMap<RecipeId, Recipe>,
    next_id: RecipeId,
}

impl RecipeRegistry {
    pub fn new() -> Self {
        Self {
            recipes: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn register(
        &mut self,
        ingredients: Vec<Ingredient>,
        output: ItemStack,
    ) -> RecipeId {
        let id = self.next_id;
        self.next_id += 1;

        self.recipes.insert(
            id,
            Recipe {
                id,
                ingredients,
                output,
            },
        );

        id
    }

    pub fn get(&self, id: RecipeId) -> Option<&Recipe> {
        self.recipes.get(&id)
    }

    pub fn count(&self) -> usize {
        self.recipes.len()
    }
}

impl Default for RecipeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcpre_items::{DIAMOND, STICK};

    #[test]
    fn registers_recipe() {
        let mut registry = RecipeRegistry::new();

        let id = registry.register(
            vec![
                Ingredient {
                    item_id: DIAMOND,
                    count: 2,
                },
                Ingredient {
                    item_id: STICK,
                    count: 1,
                },
            ],
            ItemStack::new(DIAMOND, 1),
        );

        assert!(registry.get(id).is_some());
    }
      }
