#[derive(Debug, Clone, Copy, PartialEq)]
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

    pub fn add(self, other: Self) -> Self {
        Self::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
        )
    }

    pub fn scale(self, amount: f32) -> Self {
        Self::new(
            self.x * amount,
            self.y * amount,
            self.z * amount,
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PhysicsBody {
    pub position: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
    pub gravity_enabled: bool,
}

impl PhysicsBody {
    pub fn new(position: Vec3) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            on_ground: false,
            gravity_enabled: true,
        }
    }

    pub fn apply_force(&mut self, force: Vec3) {
        self.velocity = self.velocity.add(force);
    }

    pub fn update(&mut self, delta_time: f32) {
        if delta_time <= 0.0 {
            return;
        }

        if self.gravity_enabled && !self.on_ground {
            self.velocity.y -= 32.0 * delta_time;
        }

        self.position = self.position.add(
            self.velocity.scale(delta_time)
        );
    }

    pub fn land(&mut self, ground_y: f32) {
        if self.position.y <= ground_y {
            self.position.y = ground_y;
            self.velocity.y = 0.0;
            self.on_ground = true;
        }
    }

    pub fn jump(&mut self, strength: f32) {
        if self.on_ground && strength > 0.0 {
            self.velocity.y = strength;
            self.on_ground = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_moves() {
        let mut body = PhysicsBody::new(Vec3::ZERO);
        body.apply_force(Vec3::new(1.0, 0.0, 0.0));
        body.update(1.0);

        assert_eq!(body.position.x, 1.0);
    }

    #[test]
    fn body_can_jump() {
        let mut body = PhysicsBody::new(Vec3::ZERO);
        body.on_ground = true;
        body.jump(8.0);

        assert_eq!(body.velocity.y, 8.0);
    }
}
