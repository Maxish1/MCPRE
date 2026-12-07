use std::collections::HashMap;

pub type SoundId = u32;

#[derive(Debug, Clone)]
pub struct Sound {
    pub id: SoundId,
    pub name: String,
    pub volume: f32,
    pub looping: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct AudioSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub effects_volume: f32,
    pub enabled: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            music_volume: 0.8,
            effects_volume: 1.0,
            enabled: true,
        }
    }
}

pub struct AudioEngine {
    sounds: HashMap<SoundId, Sound>,
    next_id: SoundId,
    pub settings: AudioSettings,
    pub initialized: bool,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            sounds: HashMap::new(),
            next_id: 1,
            settings: AudioSettings::default(),
            initialized: false,
        }
    }

    pub fn initialize(&mut self) {
        self.initialized = true;
    }

    pub fn register_sound(
        &mut self,
        name: &str,
        volume: f32,
        looping: bool,
    ) -> SoundId {
        let id = self.next_id;
        self.next_id += 1;

        self.sounds.insert(
            id,
            Sound {
                id,
                name: name.to_string(),
                volume: volume.clamp(0.0, 1.0),
                looping,
            },
        );

        id
    }

    pub fn get_sound(&self, id: SoundId) -> Option<&Sound> {
        self.sounds.get(&id)
    }

    pub fn sound_count(&self) -> usize {
        self.sounds.len()
    }

    pub fn shutdown(&mut self) {
        self.initialized = false;
    }
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_sound() {
        let mut audio = AudioEngine::new();
        let id = audio.register_sound("block.break", 1.0, false);

        assert!(audio.get_sound(id).is_some());
    }

    #[test]
    fn default_audio_is_enabled() {
        assert!(AudioSettings::default().enabled);
    }
          }
