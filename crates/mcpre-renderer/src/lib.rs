// MCPRE - Renderer
// Initial graphics engine foundation.

use std::f32::consts::PI;

/// Three-dimensional vector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalized(&self) -> Self {
        let length = self.length();

        if length == 0.0 {
            return Self::ZERO;
        }

        Self::new(
            self.x / length,
            self.y / length,
            self.z / length,
        )
    }
}

/// Camera used to view the game world.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub field_of_view: f32,
    pub near_plane: f32,
    pub far_plane: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            field_of_view: 70.0,
            near_plane: 0.05,
            far_plane: 512.0,
        }
    }
}

impl Camera {
    pub fn new(position: Vec3) -> Self {
        Self {
            position,
            ..Self::default()
        }
    }

    pub fn rotate(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.yaw = (self.yaw + yaw_delta) % (2.0 * PI);
        self.pitch = (self.pitch + pitch_delta)
            .clamp(-PI / 2.0, PI / 2.0);
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();

        Vec3::new(
            -sin_yaw * cos_pitch,
            sin_pitch,
            cos_yaw * cos_pitch,
        )
    }
}

/// Screen dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

impl Viewport {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn aspect_ratio(&self) -> Option<f32> {
        if self.height == 0 {
            return None;
        }

        Some(self.width as f32 / self.height as f32)
    }
}

/// Graphics configuration.
#[derive(Debug, Clone)]
pub struct RenderConfig {
    pub viewport: Viewport,
    pub vsync: bool,
    pub max_render_distance: u32,
    pub field_of_view: f32,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            viewport: Viewport::new(1280, 720),
            vsync: true,
            max_render_distance: 12,
            field_of_view: 70.0,
        }
    }
}

/// Renderer state.
#[derive(Debug, Default)]
pub struct Renderer {
    pub initialized: bool,
    pub config: Option<RenderConfig>,
    pub frames_rendered: u64,
}

impl Renderer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(&mut self, config: RenderConfig) {
        self.config = Some(config);
        self.initialized = true;
    }

    pub fn record_frame(&mut self) {
        if self.initialized {
            self.frames_rendered += 1;
        }
    }

    pub fn shutdown(&mut self) {
        self.initialized = false;
        self.config = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_normalization() {
        let vector = Vec3::new(3.0, 0.0, 4.0).normalized();
        assert!((vector.length() - 1.0).abs() < 0.0001);
    }

    #[test]
    fn camera_rotation_is_limited() {
        let mut camera = Camera::default();
        camera.rotate(0.5, 10.0);

        assert!(camera.pitch <= PI / 2.0);
    }

    #[test]
    fn renderer_initializes() {
        let mut renderer = Renderer::new();
        renderer.initialize(RenderConfig::default());

        assert!(renderer.initialized);
    }
               }
