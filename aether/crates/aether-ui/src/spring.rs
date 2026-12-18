#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f64,
    pub target: f64,
    pub velocity: f64,
    pub stiffness: f64,
    pub damping: f64,
}

impl Spring {
    pub const fn new(initial: f64, stiffness: f64, damping: f64) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    pub fn snap(&mut self, value: f64) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn set_tuning(&mut self, stiffness: f64, damping: f64) {
        self.stiffness = stiffness.clamp(60.0, 900.0);
        self.damping = damping.clamp(8.0, 90.0);
    }

    /// Advances the spring using semi-implicit Euler integration with clamped dt
    /// so resume-after-occluded frames remain strictly stable at 60Hz.
    pub fn step(&mut self, dt_seconds: f64) -> bool {
        let dt = dt_seconds.clamp(0.001, 0.033);
        let disp = self.value - self.target;
        let force = -self.stiffness * disp - self.damping * self.velocity;
        self.velocity += force * dt;
        self.value += self.velocity * dt;

        if disp.abs() < 0.08 && self.velocity.abs() < 0.08 {
            self.value = self.target;
            self.velocity = 0.0;
            return false;
        }
        true
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.08 && self.velocity.abs() < 0.08
    }
}
