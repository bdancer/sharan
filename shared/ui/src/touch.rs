//! Fingers, and what they mean.
use crate::sys::ms;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Down,
    Move,
    Up,
    /// The system took the finger over, for a swipe from the edge: nothing was pressed.
    Cancel,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub id: i32,
    pub phase: Phase,
    /// In units, like everything that is drawn.
    pub x: f32,
    pub y: f32,
    /// CLOCK_MONOTONIC in ns, when the finger did it.
    pub at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    /// Comes at once, also as the first half of a double tap.
    Tap(f32, f32),
    DoubleTap(f32, f32),
    /// The finger rests; a drag may follow.
    Hold(f32, f32),
    /// One finger moved by dx, dy and is at x, y.
    Drag {
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
    },
    /// Two fingers: their middle, how far it moved, and how much they opened since the last time.
    Pinch {
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        by: f32,
    },
    /// The last finger left after a drag or pinch, with its speed in units per second.
    Fling(f32, f32),
}

const SLOP: f32 = 8.0;
const HOLD_MS: f64 = 380.0;
const DOUBLE_MS: f64 = 280.0;

#[derive(Default)]
pub struct Gestures {
    fingers: Vec<(i32, f32, f32)>,
    down: (f32, f32, i64),
    moving: bool,
    held: bool,
    last_tap: i64,
    speed: (f32, f32),
    moved_at: i64,
}
impl Gestures {
    pub fn touch(&mut self, t: &Touch) -> Option<Gesture> {
        let known = self.fingers.iter().position(|f| f.0 == t.id);
        match (t.phase, known) {
            (Phase::Down, _) => {
                self.fingers.retain(|f| f.0 != t.id);
                self.fingers.push((t.id, t.x, t.y));
                if self.fingers.len() == 1 {
                    let last_tap = self.last_tap;
                    *self = Gestures {
                        fingers: std::mem::take(&mut self.fingers),
                        down: (t.x, t.y, t.at),
                        last_tap,
                        moved_at: t.at,
                        ..Default::default()
                    };
                } else {
                    self.moving = true;
                }
                None
            }
            (Phase::Move, Some(i)) => {
                let (was, n) = (self.spread(), self.fingers.len());
                let old = self.fingers[i];
                if !self.moving && (t.x - self.down.0).hypot(t.y - self.down.1) < SLOP {
                    return None; // the finger only trembles; its way counts from here once it moves
                }
                self.moving = true;
                (self.fingers[i].1, self.fingers[i].2) = (t.x, t.y);
                let now = self.spread();
                let dt = ((t.at - self.moved_at) as f32 / 1e9).max(0.001);
                self.moved_at = t.at;
                let (dx, dy) = (now.0 - was.0, now.1 - was.1);
                let keep = (-dt / 0.03).exp(); // the speed of the last 30 ms
                self.speed = (self.speed.0 * keep + dx / dt * (1.0 - keep), self.speed.1 * keep + dy / dt * (1.0 - keep));
                if n >= 2 {
                    return Some(Gesture::Pinch { x: now.0, y: now.1, dx, dy, by: now.2 / was.2.max(1.0) });
                }
                Some(Gesture::Drag { x: t.x, y: t.y, dx: t.x - old.1, dy: t.y - old.2 })
            }
            (Phase::Up | Phase::Cancel, Some(i)) => {
                self.fingers.remove(i);
                if !self.fingers.is_empty() || t.phase == Phase::Cancel {
                    self.speed = (0.0, 0.0);
                    let over = self.fingers.is_empty() && self.moving;
                    return over.then_some(Gesture::Fling(0.0, 0.0));
                }
                if self.moving {
                    let rested = ms(t.at - self.moved_at) > 60.0;
                    return Some(if rested { Gesture::Fling(0.0, 0.0) } else { Gesture::Fling(self.speed.0, self.speed.1) });
                }
                if self.held {
                    return None;
                }
                if ms(t.at - self.last_tap) < DOUBLE_MS {
                    self.last_tap = 0;
                    return Some(Gesture::DoubleTap(t.x, t.y));
                }
                self.last_tap = t.at;
                Some(Gesture::Tap(t.x, t.y))
            }
            _ => None,
        }
    }
    /// Call it with every frame while a finger is down: a hold has no event of its own.
    pub fn tick(&mut self, now: i64) -> Option<Gesture> {
        if self.fingers.len() != 1 || self.moving || self.held || ms(now - self.down.2) < HOLD_MS {
            return None;
        }
        self.held = true;
        Some(Gesture::Hold(self.down.0, self.down.1))
    }
    /// The middle of the fingers and how far apart they are.
    fn spread(&self) -> (f32, f32, f32) {
        let (a, b) = (self.fingers[0], self.fingers[self.fingers.len().min(2) - 1]);
        ((a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0, (a.1 - b.1).hypot(a.2 - b.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Phase::*;
    fn f(g: &mut Gestures, id: i32, phase: Phase, x: f32, y: f32, ms: i64) -> Option<Gesture> {
        g.touch(&Touch { id, phase, x, y, at: (1000 + ms) * 1_000_000 })
    }
    #[test]
    fn taps_drags_and_pinches() {
        let g = &mut Gestures::default();
        assert_eq!(f(g, 0, Down, 10.0, 10.0, 0), None);
        assert_eq!(f(g, 0, Move, 12.0, 10.0, 10), None);
        assert_eq!(f(g, 0, Up, 12.0, 10.0, 50), Some(Gesture::Tap(12.0, 10.0)));
        f(g, 0, Down, 11.0, 10.0, 150);
        assert_eq!(f(g, 0, Up, 11.0, 10.0, 200), Some(Gesture::DoubleTap(11.0, 10.0)));
        // a third tap starts anew
        f(g, 0, Down, 11.0, 10.0, 300);
        assert_eq!(f(g, 0, Up, 11.0, 10.0, 350), Some(Gesture::Tap(11.0, 10.0)));
        // the finger rests: a hold, once, and no tap afterwards
        f(g, 0, Down, 50.0, 50.0, 1000);
        assert_eq!(g.tick(1200 * 1_000_000 + 1_000_000_000), None);
        assert_eq!(g.tick(1400 * 1_000_000 + 1_000_000_000), Some(Gesture::Hold(50.0, 50.0)));
        assert_eq!(g.tick(1500 * 1_000_000 + 1_000_000_000), None);
        assert_eq!(f(g, 0, Up, 50.0, 50.0, 1600), None);
        // 10 units every 10 ms is 1000 a second
        f(g, 0, Down, 0.0, 0.0, 2000);
        for i in 1..=20 {
            assert!(matches!(f(g, 0, Move, 10.0 * i as f32, 0.0, 2000 + 10 * i), Some(Gesture::Drag { .. })));
        }
        match f(g, 0, Up, 200.0, 0.0, 2205) {
            Some(Gesture::Fling(x, _)) => assert!((x - 1000.0).abs() < 20.0, "{x}"),
            x => panic!("{x:?}"),
        }
        // two fingers open from 100 to 200 units
        f(g, 0, Down, 100.0, 100.0, 3000);
        f(g, 1, Down, 200.0, 100.0, 3010);
        assert_eq!(f(g, 1, Move, 300.0, 100.0, 3020), Some(Gesture::Pinch { x: 200.0, y: 100.0, dx: 50.0, dy: 0.0, by: 2.0 }));
        assert_eq!(f(g, 1, Up, 300.0, 100.0, 3030), None);
        assert_eq!(f(g, 0, Up, 100.0, 100.0, 3040), Some(Gesture::Fling(0.0, 0.0)));
    }
}
