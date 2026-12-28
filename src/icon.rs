//! The application icon, drawn from its SVG so that there is one source for every size.

use image::RgbaImage;

/// The logo as designed.
const LOGO: &str = include_str!("../assets/icon/smp-logo.svg");

/// The name desktops match against the window to find its icon (the `.desktop` file's name,
/// without the extension).
pub const APP_ID: &str = "symbolic-mathplace";

/// The logo as a square picture `side` pixels wide.
pub fn render(side: u32) -> Option<RgbaImage> {
    let tree = resvg::usvg::Tree::from_str(LOGO, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(side, side)?;
    // The logo is square; a taller or wider one would still fit.
    let scale = side as f32 / tree.size().width().max(tree.size().height());
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    // The pixmap holds premultiplied colors; pictures hold plain ones.
    let pixels = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    RgbaImage::from_raw(side, side, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logo_is_square() {
        let tree = resvg::usvg::Tree::from_str(LOGO, &resvg::usvg::Options::default()).unwrap();
        assert_eq!(tree.size().width(), tree.size().height());
    }

    #[test]
    fn the_logo_renders_at_any_size_with_a_transparent_corner() {
        for side in [32, 256] {
            let image = render(side).expect("the logo renders");
            assert_eq!(image.dimensions(), (side, side));
            // The rounded square leaves its corners clear, and fills its middle.
            assert_eq!(image.get_pixel(0, 0).0[3], 0);
            assert!(image.get_pixel(side / 2, side / 8).0[3] > 0);
        }
    }
}
