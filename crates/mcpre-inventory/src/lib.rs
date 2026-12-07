use mcpre_items::ItemStack;

pub struct Inventory {
    slots: Vec<Option<ItemStack>>,
}

impl Inventory {
    pub fn new(size: usize) -> Self {
        Self {
            slots: vec![None; size],
        }
    }

    pub fn size(&self) -> usize {
        self.slots.len()
    }

    pub fn get(&self, slot: usize) -> Option<&ItemStack> {
        self.slots.get(slot)?.as_ref()
    }

    pub fn set(
        &mut self,
        slot: usize,
        stack: Option<ItemStack>,
    ) -> bool {
        if let Some(target) = self.slots.get_mut(slot) {
            *target = stack;
            true
        } else {
            false
        }
    }

    pub fn remove(&mut self, slot: usize) -> Option<ItemStack> {
        self.slots.get_mut(slot)?.take()
    }

    pub fn clear(&mut self) {
        self.slots.fill(None);
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(36)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcpre_items::DIAMOND;

    #[test]
    fn stores_item() {
        let mut inventory = Inventory::new(36);
        let stack = ItemStack::new(DIAMOND, 5);

        assert!(inventory.set(0, Some(stack)));
        assert_eq!(inventory.get(0).unwrap().count, 5);
    }

    #[test]
    fn removes_item() {
        let mut inventory = Inventory::new(36);
        inventory.set(0, Some(ItemStack::new(DIAMOND, 5)));

        assert!(inventory.remove(0).is_some());
        assert!(inventory.get(0).is_none());
    }
  }
