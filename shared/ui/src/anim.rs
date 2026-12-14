//! Movement over time.
use crate::sys::ms;

/// The curve of all our movements, cubic-bezier(.2,.8,.2,1): fast at once, soft at the end.
pub fn ease(k: f32) -> f32 {
    if k <= 0.0 || k >= 1.0 {
        return k.clamp(0.0, 1.0);
    }
    let at = |a: f32, b: f32, t: f32| 3.0 * (1.0 - t) * (1.0 - t) * t * a + 3.0 * (1.0 - t) * t * t * b + t * t * t;
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..14 {
        let t = (lo + hi) / 2.0;
        if at(0.2, 0.2, t) < k {
            lo = t
        } else {
            hi = t
        }
    }
    at(0.8, 1.0, lo)
}

/// A value on its way from one number to another.
#[derive(Clone, Copy, Debug, Default)]
pub struct Anim {
    from: f32,
    pub to: f32,
    start: i64,
    ms: f32,
}
impl Anim {
    pub fn at(v: f32) -> Anim {
        Anim { from: v, to: v, start: 0, ms: 0.0 }
    }
    /// Turns to a new goal from wherever it is.
    pub fn go(&mut self, to: f32, ms: f32, now: i64) {
        *self = Anim { from: self.value(now), to, start: now, ms };
    }
    pub fn value(&self, now: i64) -> f32 {
        if !self.moving(now) {
            return self.to;
        }
        self.from + (self.to - self.from) * ease(ms(now - self.start) as f32 / self.ms)
    }
    pub fn moving(&self, now: i64) -> bool {
        (ms(now - self.start) as f32) < self.ms
    }
}

/// Scrolling on after the finger left: how far it goes in `dt` seconds, and the speed that is left.
pub fn glide(speed: f32, dt: f32) -> (f32, f32) {
    const K: f32 = 2.0; // per second
    let left = speed * (-K * dt).exp();
    ((speed - left) / K, if left.abs() < 8.0 { 0.0 } else { left })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves() {
        assert_eq!((ease(0.0), ease(1.0)), (0.0, 1.0));
        assert!(ease(0.5) > 0.9 && ease(0.2) < ease(0.3));
        let mut a = Anim::at(1.0);
        a.go(3.0, 100.0, 1_000_000_000);
        assert!(a.moving(1_050_000_000) && a.value(1_050_000_000) > 2.0);
        assert_eq!(a.value(1_100_000_000), 3.0);
        // gliding in one step or in many comes to the same place
        let one = glide(1000.0, 0.5).0;
        let (mut v, mut x) = (1000.0, 0.0);
        for _ in 0..50 {
            let (d, n) = glide(v, 0.01);
            x += d;
            v = n;
        }
        assert!((one - x).abs() < 0.5, "{one} {x}");
    }
}
