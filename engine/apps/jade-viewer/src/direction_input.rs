//! Held directional keys for the opt-in actor preview; menu input stays separate.
use winit::keyboard::{Key, NamedKey};
#[derive(Default)]
pub struct DirectionInput {
    keys: [bool; 4],
}
impl DirectionInput {
    fn index(key: &Key) -> Option<usize> {
        match key {
            Key::Named(NamedKey::ArrowUp) => Some(0),
            Key::Named(NamedKey::ArrowDown) => Some(1),
            Key::Named(NamedKey::ArrowLeft) => Some(2),
            Key::Named(NamedKey::ArrowRight) => Some(3),
            _ => None,
        }
    }
    pub fn accepts(key: &Key) -> bool {
        Self::index(key).is_some()
    }
    pub fn set(&mut self, key: &Key, held: bool) {
        if let Some(i) = Self::index(key) {
            self.keys[i] = held;
        }
    }
    pub fn clear(&mut self) {
        self.keys = [false; 4];
    }
    pub fn axis(&self) -> [f32; 2] {
        let x = i32::from(self.keys[3]) - i32::from(self.keys[2]);
        let y = i32::from(self.keys[0]) - i32::from(self.keys[1]);
        let n = (x as f32).hypot(y as f32);
        if n == 0. {
            [0.; 2]
        } else {
            [x as f32 / n, y as f32 / n]
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simultaneous_release_opposition_and_focus_reset() {
        let mut input = DirectionInput::default();
        input.set(&Key::Named(NamedKey::ArrowUp), true);
        input.set(&Key::Named(NamedKey::ArrowRight), true);
        assert!((input.axis()[0].hypot(input.axis()[1]) - 1.).abs() < 1e-6);
        input.set(&Key::Named(NamedKey::ArrowRight), false);
        assert_eq!(input.axis(), [0., 1.]);
        input.set(&Key::Named(NamedKey::ArrowDown), true);
        assert_eq!(input.axis(), [0., 0.]);
        input.set(&Key::Named(NamedKey::ArrowLeft), true);
        assert_eq!(input.axis(), [-1., 0.]);
        input.clear();
        assert_eq!(input.axis(), [0., 0.]);
    }
}
