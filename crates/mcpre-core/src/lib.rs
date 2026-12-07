
// MCPRE - Minecraft Bedrock 1.16 Reimplementation in Rust
// Core engine foundation

pub const MCPRE_NAME: &str = "MCPRE";
pub const MCPRE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod engine {
    /// Main game engine state.
    #[derive(Debug, Default)]
    pub struct McpreEngine {
        pub initialized: bool,
        pub running: bool,
        pub ticks: u64,
    }

    impl McpreEngine {
        /// Create a new engine instance.
        pub fn new() -> Self {
            Self::default()
        }

        /// Initialize the engine.
        pub fn initialize(&mut self) {
            self.initialized = true;
            self.running = false;
            self.ticks = 0;
        }

        /// Start the game loop.
        pub fn start(&mut self) {
            if self.initialized {
                self.running = true;
            }
        }

        /// Stop the game loop.
        pub fn stop(&mut self) {
            self.running = false;
        }

        /// Advance one game tick.
        pub fn tick(&mut self) {
            if self.running {
                self.ticks += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::engine::McpreEngine;

    #[test]
    fn engine_initializes() {
        let mut engine = McpreEngine::new();
        engine.initialize();

        assert!(engine.initialized);
        assert!(!engine.running);
    }

    #[test]
    fn engine_ticks_when_running() {
        let mut engine = McpreEngine::new();
        engine.initialize();
        engine.start();
        engine.tick();

        assert_eq!(engine.ticks, 1);
    }
}
