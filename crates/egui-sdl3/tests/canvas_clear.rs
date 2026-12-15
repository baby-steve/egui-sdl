//! A clear primitive leaves transparent black over what is already drawn,
//! bounded by both its rect and its clip.
#![cfg(feature = "canvas-backend")]

use egui::epaint::Primitive;
use egui::{ClippedPrimitive, Pos2, Rect};
use egui_sdl3::canvas::{DEFAULT_FORMAT, Painter};
use sdl3::pixels::Color;
use sdl3::render::Canvas;
use sdl3::surface::Surface;

const SIDE: u32 = 64;
const INK: [u8; 4] = [200, 100, 50, 255];

/// Returns the bytes of the pixel at `(x, y)`.
fn pixel(canvas: &Canvas<Surface>, x: usize, y: usize) -> [u8; 4] {
    let surface = canvas.surface();
    let at = y * surface.pitch() as usize + x * 4;
    surface.with_lock(|pixels| pixels[at..at + 4].try_into().expect("four bytes"))
}

#[test]
fn a_clear_empties_its_rect_within_its_clip() {
    // egui's own byte order, the one `INK` is written in.
    let format = DEFAULT_FORMAT;
    let surface = Surface::new(SIDE, SIDE, format).expect("a surface in a 32-bit format");
    let mut canvas = Canvas::from_surface(surface).expect("SDL's software renderer");
    let mut painter = Painter::for_surface_with_format(&canvas, format);
    let [r, g, b, a] = INK;
    canvas.set_draw_color(Color::RGBA(r, g, b, a));
    canvas.clear();

    let side = SIDE as f32;
    let top = Rect::from_min_max(Pos2::ZERO, Pos2::new(side, side / 2.0));
    let left = Rect::from_min_max(Pos2::ZERO, Pos2::new(side / 2.0, side));
    let clear = ClippedPrimitive {
        clip_rect: left,
        primitive: Primitive::Clear(top),
    };
    painter.paint_primitives(&mut canvas, 1.0, vec![clear]);
    // SDL3 batches draws; the surface holds them only once flushed.
    // SAFETY: the renderer is alive while `canvas` is.
    assert!(unsafe { sdl3::sys::render::SDL_FlushRenderer(canvas.raw()) });
    painter.destroy();

    let (near, far) = (SIDE as usize / 4, SIDE as usize * 3 / 4);
    assert_eq!(pixel(&canvas, near, near), [0; 4]);
    assert_eq!(pixel(&canvas, far, near), INK, "outside the clip");
    assert_eq!(pixel(&canvas, near, far), INK, "outside the rect");
}
