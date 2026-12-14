//! Fingers for tests and pictures of an app: `tap 60 300; wait 400; shot viewer.ppm`. Places are in units (387 across the
//! upright screen), times in milliseconds.
//!
//!   wait MS                     tap X Y                    drag X Y X Y MS     lets go while moving
//!   turn N                      as if the phone was held like this: 0 upright, 1 its left side up, 3 its right side up
//!   shot FILE.ppm               the next frame, exactly as the screen gets it
//!   measure                     times of all frames from now on, printed at the end
//!   close
//! Every other line is `Act::Other`, for the app itself.
use crate::sys::now;
use crate::{Phase, Touch};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Touch(Touch),
    Turn(usize),
    Shot(PathBuf),
    Measure,
    Other(String),
    Close,
}
/// After so many milliseconds, perhaps nothing.
type Step = (u64, Option<Act>);

fn finger(phase: Phase, x: f32, y: f32) -> Option<Act> {
    Some(Act::Touch(Touch { id: 0, phase, x, y, at: 0 }))
}
fn parse(text: &str) -> Vec<Step> {
    use Phase::*;
    let mut steps: Vec<Step> = vec![];
    for line in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let n: Vec<f32> = rest.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        match (word, n.as_slice()) {
            ("wait", [ms]) => steps.push((*ms as u64, None)),
            // long enough for the next one not to be the second half of a double tap
            ("tap", &[x, y]) => steps.extend([(0, finger(Down, x, y)), (40, finger(Up, x, y)), (300, None)]),
            ("drag", &[x, y, x2, y2, ms]) => {
                steps.push((0, finger(Down, x, y)));
                let count = (ms / 8.0).max(1.0) as usize;
                for k in (1..=count).map(|i| i as f32 / count as f32) {
                    steps.push((8, finger(Move, x + (x2 - x) * k, y + (y2 - y) * k)));
                }
                steps.push((1, finger(Up, x2, y2)));
            }
            ("turn", &[by]) => steps.push((0, Some(Act::Turn(by as usize % 4)))),
            ("shot", _) if !rest.is_empty() => steps.extend([(0, Some(Act::Shot(rest.into()))), (150, None)]),
            ("measure", _) => steps.push((0, Some(Act::Measure))),
            ("close", _) => steps.push((0, Some(Act::Close))),
            _ => steps.push((0, Some(Act::Other(line.into())))),
        }
    }
    steps
}
/// Plays them on a thread of its own, so that the app sleeps between them as it does for real fingers.
pub fn play(text: &str) -> Receiver<Act> {
    let (steps, (tell, acts)) = (parse(text), channel());
    std::thread::spawn(move || {
        for (ms, act) in steps {
            std::thread::sleep(Duration::from_millis(ms));
            let act = match act {
                None => continue,
                Some(Act::Touch(t)) => Act::Touch(Touch { at: now(), ..t }),
                Some(a) => a,
            };
            if tell.send(act).is_err() {
                return;
            }
            crate::wake();
        }
    });
    acts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps() {
        let s = parse("tap 10 20; drag 0 0 80 0 80; shot a b.ppm;page wifi; close");
        assert_eq!(s.iter().filter(|s| matches!(s.1, Some(Act::Touch(_)))).count(), 2 + 12);
        let rest: Vec<_> = s[s.len() - 4..].iter().filter_map(|s| s.1.clone()).collect();
        assert_eq!(rest, [Act::Shot("a b.ppm".into()), Act::Other("page wifi".into()), Act::Close]);
    }
}
