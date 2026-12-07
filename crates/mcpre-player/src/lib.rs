#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerPosition {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl PlayerPosition {
    pub const SPAWN: Self = Self {
        x: 0.0,
        y: 64.0,
        z: 0.0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

pub struct Player {
    pub username: String,
    pub position: PlayerPosition,
    pub health: f32,
    pub hunger: u8,
    pub game_mode: GameMode,
    pub is_online: bool,
}

impl Player {
    pub fn new(username: &str) -> Self {
        Self {
            username: username.to_string(),
            position: PlayerPosition::SPAWN,
            health: 20.0,
            hunger: 20,
            game_mode: GameMode::Survival,
            is_online: false,
        }
    }

    pub fn teleport(&mut self, position: PlayerPosition) {
        self.position = position;
    }

    pub fn set_game_mode(&mut self, mode: GameMode) {
        self.game_mode = mode;
    }

    pub fn damage(&mut self, amount: f32) {
        if amount > 0.0 {
            self.health = (self.health - amount).max(0.0);
        }
    }

    pub fn is_alive(&self) -> bool {
        self.health > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_player() {
        let player = Player::new("Player1");
        assert_eq!(player.health, 20.0);
        assert_eq!(player.hunger, 20);
    }

    #[test]
    fn changes_game_mode() {
        let mut player = Player::new("Player1");
        player.set_game_mode(GameMode::Creative);

        assert_eq!(player.game_mode, GameMode::Creative);
    }
}
