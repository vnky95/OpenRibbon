/// Damped harmonic oscillator used to smoothly slide and resize columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringAxis {
    pub value: f64,
    pub velocity: f64,
    pub target: f64,
}

impl SpringAxis {
    pub fn new(initial: f64) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    pub fn snap_to(&mut self, pos: f64) {
        self.value = pos;
        self.target = pos;
        self.velocity = 0.0;
    }

    /// Advances the spring by `dt` seconds.
    pub fn step(&mut self, dt: f64, duration_ms: f64, damping: f64) -> f64 {
        let dt = dt.min(1.0 / 30.0).max(0.0);
        let duration_s = (duration_ms / 1000.0).clamp(0.05, 2.0);
        let zeta = damping.clamp(0.2, 2.0);
        let omega = 4.0 / duration_s;
        let displacement = self.value - self.target;
        let acceleration = -2.0 * zeta * omega * self.velocity - (omega * omega * displacement);
        self.velocity += acceleration * dt;
        self.value += self.velocity * dt;
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.value
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.5 && self.velocity.abs() < 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut s = SpringAxis::new(0.0);
        s.target = 500.0;
        for _ in 0..240 {
            s.step(1.0 / 60.0, 250.0, 1.0);
        }
        assert!(s.is_settled());
        assert!((s.value - 500.0).abs() < 0.5);
    }
}
