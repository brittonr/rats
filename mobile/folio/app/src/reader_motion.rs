//! Page motion is a presentation of two spreads, not a second reading cursor.

use folio_engine::library::TurnAnimation;
use std::time::{Duration, Instant};

pub(crate) const TOUCH_SLOP: f32 = 8.0;
const FLING: f32 = 0.4; // logical pixels per millisecond
const RECENT: Duration = Duration::from_millis(100);

#[derive(Clone, Copy)]
pub(crate) struct Slide {
    pub forward: bool,
}

impl Slide {
    pub(crate) fn fraction(self, dx: f32, width: f32, has_neighbor: bool) -> f32 {
        let distance = ((if self.forward { -dx } else { dx }) - TOUCH_SLOP).max(0.0);
        let fraction = distance / width.max(1.0);
        if has_neighbor { fraction.min(1.0) } else { (fraction / 3.0).min(0.12) }
    }

    pub(crate) fn commits(self, fraction: f32, velocity: f32) -> bool {
        let toward = if self.forward { -velocity } else { velocity };
        toward >= FLING || (fraction >= 0.3 && toward > -FLING)
    }
}

#[derive(Default)]
pub(crate) struct Velocity {
    samples: [Option<(Instant, f32)>; 16],
    next: usize,
}

impl Velocity {
    pub(crate) fn push(&mut self, now: Instant, x: f32) {
        self.samples[self.next] = Some((now, x));
        self.next = (self.next + 1) % self.samples.len();
    }

    pub(crate) fn at(&self, now: Instant) -> f32 {
        let (oldest, newest) = self.samples[self.next..].iter().chain(&self.samples[..self.next])
            .copied().flatten().filter(|&(time, _)| now.saturating_duration_since(time) <= RECENT)
            .fold((None, None), |(oldest, _), sample| (oldest.or(Some(sample)), Some(sample)));
        if let (Some((start, x)), Some((end, y))) = (oldest, newest) {
            let elapsed = end.duration_since(start).as_secs_f32() * 1000.0;
            if elapsed > 0.0 { return (y - x) / elapsed; }
        }
        0.0
    }
}

pub(crate) struct Motion {
    pub style: TurnAnimation,
    pub forward: bool,
    pub committed: bool,
    pub has_neighbor: bool,
    from: f32,
    duration: Duration,
    started: Option<Instant>,
}

impl Motion {
    pub(crate) fn new(style: TurnAnimation, forward: bool, from: f32, committed: bool, has_neighbor: bool)
        -> Option<Self>
    {
        let full_ms = match style {
            TurnAnimation::Slide => 280.0,
            TurnAnimation::Fade => 220.0,
            TurnAnimation::Instant => return None,
        };
        let distance = if committed { 1.0 - from } else { from };
        (distance > 0.0).then(|| Self {
            style, forward, committed, has_neighbor, from,
            duration: Duration::from_secs_f32((full_ms * distance).max(90.0) / 1000.0),
            started: None,
        })
    }

    /// The clock starts once both frames are ready, not while laying out an EPUB.
    pub(crate) fn sample(&mut self, now: Instant) -> Option<f32> {
        let elapsed = now.saturating_duration_since(*self.started.get_or_insert(now));
        if elapsed >= self.duration { return None; }
        let t = elapsed.as_secs_f32() / self.duration.as_secs_f32();
        let eased = if self.style == TurnAnimation::Fade { t * t * (3.0 - 2.0 * t) } else { 1.0 - (1.0 - t).powi(3) };
        let destination = if self.committed { 1.0 } else { 0.0 };
        Some(self.from + (destination - self.from) * eased)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn released_slide_starts_at_the_finger_and_finishes_in_the_right_direction() {
        let now = Instant::now();
        let drag = Slide { forward: true };
        let fraction = drag.fraction(-408.0, 800.0, true);
        assert_eq!(fraction, 0.5);
        for committed in [true, false] {
            let mut motion = Motion::new(TurnAnimation::Slide, drag.forward, fraction, committed, true).unwrap();
            assert!(motion.forward && motion.has_neighbor);
            assert_eq!(motion.sample(now), Some(fraction));
            let middle = motion.sample(now + Duration::from_millis(70)).unwrap();
            assert_eq!(middle > fraction, committed);
            assert_eq!(motion.sample(now + Duration::from_millis(281)), None);
        }
    }

    #[test]
    fn a_short_flick_turns_but_a_paused_or_reversed_drag_does_not() {
        let now = Instant::now();
        let drag = Slide { forward: false };
        let mut velocity = Velocity::default();
        velocity.push(now, 0.0);
        velocity.push(now + Duration::from_millis(20), 48.0);
        assert!(drag.commits(0.05, velocity.at(now + Duration::from_millis(20))));
        assert!(!drag.commits(0.05, velocity.at(now + Duration::from_millis(121))));
        assert!(!drag.commits(0.5, -0.5));
        assert!(drag.commits(0.5, 0.0));
        assert_eq!(drag.fraction(800.0, 800.0, false), 0.12);
    }

    #[test]
    fn fade_has_intermediate_opacity_while_instant_never_schedules_motion() {
        let now = Instant::now();
        assert!(Motion::new(TurnAnimation::Instant, true, 0.0, true, true).is_none());
        let mut fade = Motion::new(TurnAnimation::Fade, false, 0.0, true, true).unwrap();
        assert_eq!((fade.style, fade.forward), (TurnAnimation::Fade, false));
        assert_eq!(fade.sample(now), Some(0.0));
        assert!((fade.sample(now + Duration::from_millis(110)).unwrap() - 0.5).abs() < 0.001);
        assert_eq!(fade.sample(now + Duration::from_millis(221)), None);
    }
}
