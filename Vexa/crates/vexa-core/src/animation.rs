use std::cell::RefCell;
use std::rc::Rc;

use crate::color::Color;
use crate::geometry::{Point, Rect, Size};
use crate::paint::Transform2D;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Easing
{
    #[default]
    Linear,
    QuadIn,
    QuadOut,
    QuadInOut,
    CubicIn,
    CubicOut,
    CubicInOut,
    ExpoOut,
    BackOut,
    ElasticOut,
}

impl Easing
{
    pub fn apply(self, t: f32) -> f32
    {
        let t = t.clamp(0.0, 1.0);
        match self
        {
            Self::Linear => t,
            Self::QuadIn => t * t,
            Self::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Self::QuadInOut => {
                if t < 0.5
                {
                    2.0 * t * t
                }
                else
                {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Self::CubicIn => t * t * t,
            Self::CubicOut => 1.0 - (1.0 - t).powi(3),
            Self::CubicInOut => {
                if t < 0.5
                {
                    4.0 * t * t * t
                }
                else
                {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::ExpoOut => {
                if t >= 1.0
                {
                    1.0
                }
                else
                {
                    1.0 - 2f32.powf(-10.0 * t)
                }
            }
            Self::BackOut => {
                const C1: f32 = 1.701_58;
                const C3: f32 = C1 + 1.0;
                1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
            }
            Self::ElasticOut => {
                if t <= 0.0
                {
                    0.0
                }
                else if t >= 1.0
                {
                    1.0
                }
                else
                {
                    const C4: f32 = std::f32::consts::PI * 2.0 / 3.0;
                    2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * C4).sin() + 1.0
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tween
{
    from: f32,
    to: f32,
    duration: f32,
    elapsed: f32,
    easing: Easing,
    active: bool,
}

impl Tween
{
    pub fn new(value: f32) -> Self
    {
        Self {
            from: value,
            to: value,
            duration: 0.0,
            elapsed: 0.0,
            easing: Easing::Linear,
            active: false,
        }
    }

    pub fn value(&self) -> f32
    {
        if !self.active || self.duration <= 0.0
        {
            return self.to;
        }
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * self.easing.apply(progress)
    }

    pub fn target(&self) -> f32
    {
        self.to
    }

    pub fn is_animating(&self) -> bool
    {
        self.active
    }

    pub fn set(&mut self, value: f32)
    {
        self.from = value;
        self.to = value;
        self.elapsed = 0.0;
        self.active = false;
    }

    pub fn to(&mut self, target: f32, duration: f32, easing: Easing)
    {
        if self.active && (self.to - target).abs() <= f32::EPSILON
        {
            return;
        }
        self.from = self.value();
        self.to = target;
        self.duration = duration.max(0.0);
        self.elapsed = 0.0;
        self.easing = easing;
        self.active = self.duration > 0.0 && (self.to - self.from).abs() > f32::EPSILON;
    }

    pub fn tick(&mut self, dt: f32) -> bool
    {
        if !self.active
        {
            return false;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed >= self.duration
        {
            self.elapsed = self.duration;
            self.active = false;
            return false;
        }
        true
    }
}

pub trait Animatable: Copy + PartialEq
{
    fn lerp(self, other: Self, t: f32) -> Self;
}

impl Animatable for f32
{
    fn lerp(self, other: Self, t: f32) -> Self
    {
        self + (other - self) * t
    }
}

impl Animatable for Color
{
    fn lerp(self, other: Self, t: f32) -> Self
    {
        Color::lerp(self, other, t)
    }
}

impl Animatable for Point
{
    fn lerp(self, other: Self, t: f32) -> Self
    {
        Point::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
        )
    }
}

impl Animatable for Size
{
    fn lerp(self, other: Self, t: f32) -> Self
    {
        Size::new(
            self.width + (other.width - self.width) * t,
            self.height + (other.height - self.height) * t,
        )
    }
}

impl Animatable for Rect
{
    fn lerp(self, other: Self, t: f32) -> Self
    {
        Self {
            min: self.min.lerp(other.min, t),
            max: self.max.lerp(other.max, t),
        }
    }
}

impl Animatable for Transform2D
{
    fn lerp(self, other: Self, t: f32) -> Self
    {
        Self {
            a: self.a + (other.a - self.a) * t,
            b: self.b + (other.b - self.b) * t,
            c: self.c + (other.c - self.c) * t,
            d: self.d + (other.d - self.d) * t,
            tx: self.tx + (other.tx - self.tx) * t,
            ty: self.ty + (other.ty - self.ty) * t,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Animated<T: Animatable>
{
    from: T,
    to: T,
    duration: f32,
    elapsed: f32,
    easing: Easing,
    active: bool,
}

impl<T: Animatable> Animated<T>
{
    pub fn new(value: T) -> Self
    {
        Self {
            from: value,
            to: value,
            duration: 0.0,
            elapsed: 0.0,
            easing: Easing::Linear,
            active: false,
        }
    }

    pub fn value(&self) -> T
    {
        if !self.active || self.duration <= 0.0
        {
            return self.to;
        }
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        self.from.lerp(self.to, self.easing.apply(progress))
    }

    pub fn target(&self) -> T
    {
        self.to
    }

    pub fn is_animating(&self) -> bool
    {
        self.active
    }

    pub fn set(&mut self, value: T)
    {
        self.from = value;
        self.to = value;
        self.elapsed = 0.0;
        self.active = false;
    }

    pub fn to(&mut self, target: T, duration: f32, easing: Easing)
    {
        if self.active && self.to == target
        {
            return;
        }
        self.from = self.value();
        self.to = target;
        self.duration = duration.max(0.0);
        self.elapsed = 0.0;
        self.easing = easing;
        self.active = self.duration > 0.0 && self.from != self.to;
    }

    pub fn tick(&mut self, dt: f32) -> bool
    {
        if !self.active
        {
            return false;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed >= self.duration
        {
            self.elapsed = self.duration;
            self.active = false;
            return false;
        }
        true
    }

    pub fn sample(&self, progress: f32) -> T
    {
        self.from
            .lerp(self.to, self.easing.apply(progress.clamp(0.0, 1.0)))
    }
}

#[derive(Clone, Debug)]
pub struct Keyframe<T: Animatable>
{
    pub time: f32,
    pub value: T,
    pub easing: Easing,
}

#[derive(Clone, Debug)]
pub struct Timeline<T: Animatable>
{
    initial: T,
    keyframes: Vec<Keyframe<T>>,
    duration: f32,
    elapsed: f32,
    looping: bool,
    active: bool,
}

impl<T: Animatable> Timeline<T>
{
    pub fn new(initial: T, duration: f32) -> Self
    {
        Self {
            initial,
            keyframes: Vec::new(),
            duration: duration.max(0.0),
            elapsed: 0.0,
            looping: false,
            active: duration > 0.0,
        }
    }

    pub fn keyframe(mut self, time: f32, value: T, easing: Easing) -> Self
    {
        self.keyframes.push(Keyframe {
            time: time.max(0.0),
            value,
            easing,
        });
        self.keyframes
            .sort_by(|left, right| left.time.total_cmp(&right.time));
        self
    }

    pub fn looping(mut self, looping: bool) -> Self
    {
        self.looping = looping;
        self
    }

    pub fn value(&self) -> T
    {
        if self.keyframes.is_empty()
        {
            return self.initial;
        }
        let time = self.elapsed.clamp(0.0, self.duration);
        let mut previous_time = 0.0;
        let mut previous_value = self.initial;
        for keyframe in &self.keyframes
        {
            if time <= keyframe.time
            {
                let span = (keyframe.time - previous_time).max(f32::EPSILON);
                let progress = ((time - previous_time) / span).clamp(0.0, 1.0);
                return previous_value.lerp(keyframe.value, keyframe.easing.apply(progress));
            }
            previous_time = keyframe.time;
            previous_value = keyframe.value;
        }
        previous_value
    }

    pub fn progress(&self) -> f32
    {
        if self.duration <= 0.0
        {
            return 0.0;
        }
        (self.elapsed / self.duration).clamp(0.0, 1.0)
    }

    pub fn is_animating(&self) -> bool
    {
        self.active
    }

    pub fn restart(&mut self)
    {
        self.elapsed = 0.0;
        self.active = self.duration > 0.0;
    }

    pub fn tick(&mut self, dt: f32) -> bool
    {
        if !self.active || self.duration <= 0.0
        {
            return false;
        }
        self.elapsed += dt.max(0.0);
        if self.elapsed >= self.duration
        {
            if self.looping
            {
                self.elapsed %= self.duration;
                return true;
            }
            self.elapsed = self.duration;
            self.active = false;
            return false;
        }
        true
    }
}

pub trait AnimationTrack
{
    fn tick(&mut self, dt: f32) -> bool;
    fn restart(&mut self);
    fn duration(&self) -> f32;
    fn is_animating(&self) -> bool;
}

impl<T: Animatable + 'static> AnimationTrack for Timeline<T>
{
    fn tick(&mut self, dt: f32) -> bool
    {
        Timeline::tick(self, dt)
    }

    fn restart(&mut self)
    {
        Timeline::restart(self);
    }

    fn duration(&self) -> f32
    {
        self.duration
    }

    fn is_animating(&self) -> bool
    {
        self.active
    }
}

impl<T: Animatable + 'static> AnimationTrack for Animated<T>
{
    fn tick(&mut self, dt: f32) -> bool
    {
        Animated::tick(self, dt)
    }

    fn restart(&mut self)
    {
        self.elapsed = 0.0;
        self.active = self.duration > 0.0 && self.from != self.to;
    }

    fn duration(&self) -> f32
    {
        self.duration
    }

    fn is_animating(&self) -> bool
    {
        self.active
    }
}

impl<T: Animatable + 'static> AnimationTrack for Rc<RefCell<Timeline<T>>>
{
    fn tick(&mut self, dt: f32) -> bool
    {
        self.borrow_mut().tick(dt)
    }

    fn restart(&mut self)
    {
        self.borrow_mut().restart();
    }

    fn duration(&self) -> f32
    {
        self.borrow().duration
    }

    fn is_animating(&self) -> bool
    {
        self.borrow().active
    }
}

struct TrackEntry
{
    track: Box<dyn AnimationTrack>,
    delay: f32,
    remaining_delay: f32,
}

pub struct AnimationAsset
{
    tracks: Vec<TrackEntry>,
    duration: f32,
    elapsed: f32,
    looping: bool,
    active: bool,
    on_complete: Option<Box<dyn FnMut()>>,
}

impl Default for AnimationAsset
{
    fn default() -> Self
    {
        Self::new()
    }
}

impl AnimationAsset
{
    pub fn new() -> Self
    {
        Self {
            tracks: Vec::new(),
            duration: 0.0,
            elapsed: 0.0,
            looping: false,
            active: false,
            on_complete: None,
        }
    }

    pub fn add<T: AnimationTrack + 'static>(&mut self, track: T, delay: f32) -> &mut Self
    {
        let delay = delay.max(0.0);
        self.duration = self.duration.max(delay + track.duration());
        self.tracks.push(TrackEntry {
            track: Box::new(track),
            delay,
            remaining_delay: delay,
        });
        self.active = self.duration > 0.0;
        self
    }

    pub fn add_staggered<T, I>(&mut self, tracks: I, spacing: f32) -> &mut Self
    where
        T: AnimationTrack + 'static,
        I: IntoIterator<Item = T>,
    {
        for (index, track) in tracks.into_iter().enumerate()
        {
            self.add(track, index as f32 * spacing.max(0.0));
        }
        self
    }

    pub fn looping(mut self, looping: bool) -> Self
    {
        self.looping = looping;
        self
    }

    pub fn on_complete(mut self, callback: impl FnMut() + 'static) -> Self
    {
        self.on_complete = Some(Box::new(callback));
        self
    }

    pub fn duration(&self) -> f32
    {
        self.duration
    }

    pub fn is_animating(&self) -> bool
    {
        self.active
    }

    pub fn restart(&mut self)
    {
        self.elapsed = 0.0;
        self.active = self.duration > 0.0;
        self.restart_tracks();
    }

    pub fn tick(&mut self, dt: f32) -> bool
    {
        if !self.active || self.duration <= 0.0
        {
            return false;
        }
        let dt = dt.max(0.0);
        self.elapsed += dt;

        for entry in &mut self.tracks
        {
            let mut local_dt = dt;
            if entry.remaining_delay > 0.0
            {
                let consumed = local_dt.min(entry.remaining_delay);
                entry.remaining_delay -= consumed;
                local_dt -= consumed;
            }
            if local_dt > 0.0
            {
                entry.track.tick(local_dt);
            }
        }

        if self.elapsed >= self.duration
        {
            if let Some(callback) = &mut self.on_complete
            {
                callback();
            }
            if self.looping
            {
                self.elapsed %= self.duration;
                self.restart_tracks();
                return true;
            }
            self.elapsed = self.duration;
            self.active = false;
            return false;
        }
        true
    }

    fn restart_tracks(&mut self)
    {
        for entry in &mut self.tracks
        {
            entry.track.restart();
            entry.remaining_delay = entry.delay;
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn easing_endpoints_are_stable()
    {
        let curves = [
            Easing::Linear,
            Easing::QuadIn,
            Easing::QuadOut,
            Easing::QuadInOut,
            Easing::CubicIn,
            Easing::CubicOut,
            Easing::CubicInOut,
            Easing::ExpoOut,
            Easing::BackOut,
            Easing::ElasticOut,
        ];
        for easing in curves
        {
            assert!((easing.apply(0.0) - 0.0).abs() < 1e-5, "{easing:?}");
            assert!((easing.apply(1.0) - 1.0).abs() < 1e-5, "{easing:?}");
        }
    }

    #[test]
    fn quad_out_midpoint()
    {
        assert!((Easing::QuadOut.apply(0.5) - 0.75).abs() < 1e-5);
    }

    #[test]
    fn tween_interpolates_and_finishes()
    {
        let mut tween = Tween::new(0.0);
        tween.to(100.0, 1.0, Easing::Linear);
        assert!(tween.is_animating());
        assert!(tween.tick(0.5));
        assert!((tween.value() - 50.0).abs() < 1e-4);
        assert!(!tween.tick(0.5));
        assert!((tween.value() - 100.0).abs() < 1e-5);
        assert!(!tween.is_animating());
    }

    #[test]
    fn tween_retarget_starts_from_current_value()
    {
        let mut tween = Tween::new(0.0);
        tween.to(100.0, 1.0, Easing::Linear);
        tween.tick(0.25);
        tween.to(200.0, 1.0, Easing::Linear);
        assert!((tween.value() - 25.0).abs() < 1e-4);
    }

    #[test]
    fn zero_duration_jumps_to_target()
    {
        let mut tween = Tween::new(5.0);
        tween.to(10.0, 0.0, Easing::Linear);
        assert!(!tween.is_animating());
        assert!((tween.value() - 10.0).abs() < 1e-5);
    }

    #[test]
    fn animated_color_interpolates()
    {
        let mut color = Animated::new(Color::BLACK);
        color.to(Color::WHITE, 1.0, Easing::Linear);
        assert!(color.tick(0.5));
        let value = color.value();
        assert!((value.r - 0.5).abs() < 1e-5);
        assert!((value.g - 0.5).abs() < 1e-5);
        assert!((value.b - 0.5).abs() < 1e-5);
    }

    #[test]
    fn animated_point_size_and_transform_interpolate()
    {
        let point = Point::new(0.0, 0.0).lerp(Point::new(10.0, 20.0), 0.25);
        assert_eq!(point, Point::new(2.5, 5.0));

        let size = Size::new(10.0, 20.0).lerp(Size::new(20.0, 40.0), 0.5);
        assert_eq!(size, Size::new(15.0, 30.0));

        let transform = Transform2D::translate(0.0, 0.0)
            .lerp(Transform2D::translate(10.0, 20.0), 0.5);
        assert_eq!(transform, Transform2D::translate(5.0, 10.0));
    }

    #[test]
    fn timeline_sequences_keyframes()
    {
        let mut timeline = Timeline::new(0.0, 1.0)
            .keyframe(0.5, 10.0, Easing::Linear)
            .keyframe(1.0, 20.0, Easing::Linear);

        timeline.tick(0.25);
        assert!((timeline.value() - 5.0).abs() < 1e-5);
        timeline.tick(0.25);
        assert!((timeline.value() - 10.0).abs() < 1e-5);
        timeline.tick(0.25);
        assert!((timeline.value() - 15.0).abs() < 1e-5);
    }

    #[test]
    fn animation_asset_delays_tracks_and_fires_complete()
    {
        let first = Rc::new(RefCell::new(
            Timeline::new(0.0, 1.0).keyframe(1.0, 10.0, Easing::Linear),
        ));
        let second = Rc::new(RefCell::new(
            Timeline::new(0.0, 1.0).keyframe(1.0, 20.0, Easing::Linear),
        ));
        let completed = Rc::new(std::cell::Cell::new(0));
        let completed_callback = completed.clone();

        let mut asset = AnimationAsset::new();
        asset
            .add(first.clone(), 0.0)
            .add(second.clone(), 0.5);
        let mut asset = asset.on_complete(move || {
            completed_callback.set(completed_callback.get() + 1);
        });

        asset.tick(0.25);
        assert!((first.borrow().value() - 2.5).abs() < 1e-5);
        assert!((second.borrow().value() - 0.0).abs() < 1e-5);

        asset.tick(0.5);
        assert!((second.borrow().value() - 5.0).abs() < 1e-5);
        assert_eq!(completed.get(), 0);

        asset.tick(0.75);
        assert_eq!(completed.get(), 1);
        assert!(!asset.is_animating());
    }
}