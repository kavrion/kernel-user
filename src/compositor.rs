//! Software compositor configuration and event loop skeleton.
//!
//! The design follows the project internal graphics documentation: software rendering, damage
//! tracking and a backend trait the future DRM/KMS or GOP layer implements.
//! This module contains no hardware access; it only models the loop.

use alloc::vec::Vec;

/// A surface identifier.
pub type SurfaceId = u64;

/// BGRA pixel, matching the framebuffer order used by kernel.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pixel {
    pub b: u8,
    pub g: u8,
    pub r: u8,
    pub a: u8,
}

impl Pixel {
    /// Opaque black.
    pub const BLACK: Self = Self::rgb(0, 0, 0);

    /// Opaque colour from RGB components.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { b, g, r, a: 0xff }
    }

    /// Colour from RGBA components.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { b, g, r, a }
    }
}

/// Damage rectangle in output coordinates.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// An empty rectangle at the origin.
    pub const EMPTY: Self = Self {
        x: 0,
        y: 0,
        width: 0,
        height: 0,
    };

    /// Construct a rectangle.
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Whether either dimension is zero.
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Exclusive right edge, saturating on overflow.
    pub const fn right(&self) -> i32 {
        self.x.saturating_add(self.width as i32)
    }

    /// Exclusive bottom edge, saturating on overflow.
    pub const fn bottom(&self) -> i32 {
        self.y.saturating_add(self.height as i32)
    }

    /// Whether the point is inside the rectangle.
    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }

    /// Intersection with another rectangle, or [`Rect::EMPTY`] if disjoint.
    pub fn intersect(self, other: Self) -> Self {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x as i64 + self.width as i64).min(other.x as i64 + other.width as i64);
        let bottom = (self.y as i64 + self.height as i64).min(other.y as i64 + other.height as i64);

        if right <= left as i64 || bottom <= top as i64 {
            return Self::EMPTY;
        }

        Self {
            x: left,
            y: top,
            width: (right - left as i64) as u32,
            height: (bottom - top as i64) as u32,
        }
    }
}

/// Compositor configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompositorConfig {
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// Maximum number of mapped surfaces.
    pub max_surfaces: u32,
    /// Redraw only damaged regions.
    pub damage_tracking: bool,
    /// Ask the backend for vblank-paced presentation.
    pub vsync: bool,
    /// Frame-rate target for the loop.
    pub target_fps: u32,
    /// Clear colour used by the backend when nothing covers a region.
    pub background: Pixel,
}

impl CompositorConfig {
    /// Conservative default for a 1920x1080 software session.
    pub const DEFAULT: Self = Self {
        width: 1920,
        height: 1080,
        max_surfaces: 64,
        damage_tracking: true,
        vsync: true,
        target_fps: 60,
        background: Pixel::BLACK,
    };

    /// Validate dimensions, limits and frame rate.
    pub fn validate(&self) -> Result<(), CompositorError> {
        if self.width == 0 || self.height == 0 {
            return Err(CompositorError::InvalidDimensions);
        }
        if self.max_surfaces == 0 {
            return Err(CompositorError::InvalidSurfaceLimit);
        }
        if self.target_fps == 0 || self.target_fps > 1000 {
            return Err(CompositorError::InvalidFrameRate);
        }
        self.frame_bytes()
            .ok_or(CompositorError::InvalidDimensions)?;
        Ok(())
    }

    /// Size of one BGRA frame in bytes, if it does not overflow.
    pub fn frame_bytes(&self) -> Option<u64> {
        u64::from(self.width)
            .checked_mul(u64::from(self.height))?
            .checked_mul(4)
    }

    /// Full-output damage rectangle.
    pub const fn screen(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }
}

/// Errors from the compositor and its backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositorError {
    /// Width or height is zero, or the framebuffer size overflows.
    InvalidDimensions,
    /// `max_surfaces` is zero.
    InvalidSurfaceLimit,
    /// Frame rate is zero or above 1000.
    InvalidFrameRate,
    /// A backend operation failed.
    Backend(&'static str),
}

/// Events delivered by the backend to the compositor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositorEvent {
    /// Stop the loop.
    Quit,
    /// A surface was created.
    SurfaceCreated(SurfaceId),
    /// A surface was destroyed.
    SurfaceDestroyed(SurfaceId),
    /// A surface became visible.
    SurfaceMapped(SurfaceId),
    /// A surface was hidden.
    SurfaceUnmapped(SurfaceId),
    /// A surface needs a partial redraw.
    SurfaceDamaged { id: SurfaceId, rect: Rect },
    /// The output needs a partial redraw.
    OutputDamaged(Rect),
    /// Present accumulated damage now.
    Present,
}

/// Output backend implemented by GOP, virtio-gpu or DRM/KMS.
pub trait Backend {
    /// Wait up to `timeout_ms` for the next event (`-1` blocks).
    fn poll_event(&mut self, timeout_ms: i32) -> Result<Option<CompositorEvent>, CompositorError>;

    /// Present the given damage rectangles.
    fn present(&mut self, damage: &[Rect]) -> Result<(), CompositorError>;
}

/// Run the compositor event loop until [`CompositorEvent::Quit`].
///
/// The loop collects damage, clipped to the output, and presents on explicit
/// `Present` events. The skeleton does not draw anything itself.
pub fn event_loop<B: Backend>(
    config: &CompositorConfig,
    backend: &mut B,
) -> Result<(), CompositorError> {
    config.validate()?;

    let screen = config.screen();
    let mut damage: Vec<Rect> = Vec::new();

    loop {
        match backend.poll_event(16)? {
            Some(CompositorEvent::Quit) => return Ok(()),
            Some(CompositorEvent::Present) => {
                if config.damage_tracking {
                    if !damage.is_empty() {
                        backend.present(&damage)?;
                        damage.clear();
                    }
                } else {
                    backend.present(core::slice::from_ref(&screen))?;
                }
            }
            Some(CompositorEvent::SurfaceDamaged { rect, .. })
            | Some(CompositorEvent::OutputDamaged(rect)) => {
                if config.damage_tracking {
                    let clipped = rect.intersect(screen);
                    if !clipped.is_empty() {
                        damage.push(clipped);
                    }
                }
            }
            Some(_) => {}
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::VecDeque;
    use alloc::vec;

    #[test]
    fn pixel_and_rect_layout() {
        assert_eq!(core::mem::size_of::<Pixel>(), 4);
        assert_eq!(
            Pixel::rgb(10, 20, 30),
            Pixel {
                b: 30,
                g: 20,
                r: 10,
                a: 255
            }
        );
        assert_eq!(core::mem::size_of::<Rect>(), 16);
    }

    #[test]
    fn rectangle_intersection() {
        let a = Rect::new(0, 0, 100, 50);
        let b = Rect::new(50, 25, 100, 100);
        assert_eq!(a.intersect(b), Rect::new(50, 25, 50, 25));
        assert!(a.intersect(Rect::new(200, 200, 10, 10)).is_empty());
        assert!(a.contains(0, 0));
        assert!(!a.contains(100, 10));
        assert_eq!(a.right(), 100);
        assert_eq!(a.bottom(), 50);
    }

    #[test]
    fn validates_configuration() {
        let config = CompositorConfig::DEFAULT;
        assert_eq!(config.validate(), Ok(()));
        assert_eq!(config.frame_bytes(), Some(1920 * 1080 * 4));

        let mut bad = config;
        bad.width = 0;
        assert_eq!(bad.validate(), Err(CompositorError::InvalidDimensions));

        let mut bad = config;
        bad.max_surfaces = 0;
        assert_eq!(bad.validate(), Err(CompositorError::InvalidSurfaceLimit));

        let mut bad = config;
        bad.target_fps = 0;
        assert_eq!(bad.validate(), Err(CompositorError::InvalidFrameRate));

        let mut huge = config;
        huge.width = u32::MAX;
        huge.height = u32::MAX;
        assert_eq!(huge.validate(), Err(CompositorError::InvalidDimensions));
    }

    struct MockBackend {
        events: VecDeque<Option<CompositorEvent>>,
        presented: Vec<Rect>,
    }

    impl MockBackend {
        fn new(events: Vec<Option<CompositorEvent>>) -> Self {
            Self {
                events: events.into_iter().collect(),
                presented: Vec::new(),
            }
        }
    }

    impl Backend for MockBackend {
        fn poll_event(
            &mut self,
            _timeout_ms: i32,
        ) -> Result<Option<CompositorEvent>, CompositorError> {
            Ok(self
                .events
                .pop_front()
                .unwrap_or(Some(CompositorEvent::Quit)))
        }

        fn present(&mut self, damage: &[Rect]) -> Result<(), CompositorError> {
            self.presented.extend_from_slice(damage);
            Ok(())
        }
    }

    #[test]
    fn event_loop_presents_damage_and_quits() {
        let config = CompositorConfig::DEFAULT;
        let mut backend = MockBackend::new(vec![
            Some(CompositorEvent::SurfaceCreated(1)),
            Some(CompositorEvent::SurfaceDamaged {
                id: 1,
                rect: Rect::new(10, 10, 200, 100),
            }),
            Some(CompositorEvent::Present),
            Some(CompositorEvent::Quit),
        ]);

        assert_eq!(event_loop(&config, &mut backend), Ok(()));
        assert_eq!(backend.presented, vec![Rect::new(10, 10, 200, 100)]);
    }

    #[test]
    fn event_loop_clips_damage_to_screen() {
        let config = CompositorConfig {
            width: 100,
            height: 100,
            ..CompositorConfig::DEFAULT
        };
        let mut backend = MockBackend::new(vec![
            Some(CompositorEvent::OutputDamaged(Rect::new(90, 90, 50, 50))),
            Some(CompositorEvent::Present),
            None,
            Some(CompositorEvent::Quit),
        ]);

        assert_eq!(event_loop(&config, &mut backend), Ok(()));
        assert_eq!(backend.presented, vec![Rect::new(90, 90, 10, 10)]);
    }
}
