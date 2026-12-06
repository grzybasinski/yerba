//! Drawing the yerba leaf — the same graphic that goes to the panel and to the
//! icons in the application menu.
//!
//! We draw it ourselves, pixel by pixel, so we need no image file. The shape is
//! a smooth little leaf (the intersection of two circles), with no stroke down
//! the middle. The caller decides the colour: white while the computer may
//! sleep, and one of the tints below while the block is active.

/// The colour palette of the leaf.
///
/// White reads well on any panel background, light or dark, so that is the
/// resting colour. Green is the classic yerba leaf; red is the second colour
/// to choose from in the menu. The app-drawer icon always uses green.
pub const WHITE: [u8; 3] = [255, 255, 255];
pub const GREEN: [u8; 3] = [92, 191, 96];
pub const RED: [u8; 3] = [214, 69, 61];

/// Whether a point (in the -1..1 range, Y axis pointing down) lies inside the leaf.
///
/// The leaf is the intersection of two circles — that gives the classic leaf
/// shape. We first rotate the coordinate system by 45°, so the leaf grows diagonally.
fn in_leaf(u: f32, v: f32) -> bool {
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    let x = (u + v) * diagonal;
    let y = (v - u) * diagonal;

    // Two circles with centers at (-d, 0) and (d, 0), both with radius 1.
    let d = 0.62_f32;
    let left = (x + d).powi(2) + y * y <= 1.0;
    let right = (x - d).powi(2) + y * y <= 1.0;
    left && right
}

/// The name under which the icon enters the system (icon theme, .desktop entry).
///
/// The desktop remembers an image by name, not by file content — so under an
/// old name it may keep displaying the previous leaf drawing even though a new
/// one already sits on disk. That's why the name changes together with the drawing.
pub const ICON_NAME: &str = "yerba-leaf";

/// Former image names. The desktop caches an image by name, not by file
/// content — when we rename it and delete the old files, it still holds on to
/// the old name and the icon in the application menu disappears. So the same
/// clean leaf also sits on disk under these names.
pub const ICON_ALIASES: [&str; 1] = ["yerba"];

/// Icon sizes we save into the icon theme. The taskbar, application menu,
/// file manager and notifications ask for different sizes — having all of
/// them means none of these places has to redraw the icon on its own.
pub const ICON_SIZES: [u32; 8] = [16, 24, 32, 48, 64, 128, 256, 512];

/// The leaf as a vector (SVG). A single file that doesn't blur at any size —
/// the icon theme and app store prefer exactly this.
///
/// The shape is the same as in `leaf_rgba`: the intersection of two circles
/// centered at (-0.62, 0) and (0.62, 0), rotated by 45°. The leaf is uniform —
/// no vein and no stroke down the middle.
pub fn leaf_svg(base: [u8; 3]) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"256\" height=\"256\" \
viewBox=\"-1.087 -1.087 2.174 2.174\">\n\
  <title>Yerba</title>\n\
  <defs>\n\
    <clipPath id=\"leaf\"><circle cx=\"-0.62\" cy=\"0\" r=\"1\"/></clipPath>\n\
  </defs>\n\
  <g transform=\"rotate(45)\">\n\
    <g clip-path=\"url(#leaf)\">\n\
      <circle cx=\"0.62\" cy=\"0\" r=\"1\" fill=\"#{:02x}{:02x}{:02x}\"/>\n\
    </g>\n\
  </g>\n\
</svg>\n",
        base[0], base[1], base[2]
    )
}

/// The leaf as a PNG, ready to write to disk.
pub fn leaf_png(size: u32, base: [u8; 3]) -> Result<Vec<u8>, String> {
    let rgba = leaf_rgba(size, base);
    let buffer = image::RgbaImage::from_raw(size, size, rgba)
        .ok_or_else(|| "Cannot prepare the image.".to_owned())?;
    let mut png = Vec::new();
    buffer
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|err| format!("Cannot encode the image: {err}"))?;
    Ok(png)
}

/// The leaf as an RGBA image, `size` × `size` pixels.
pub fn leaf_rgba(size: u32, base: [u8; 3]) -> Vec<u8> {
    let samples = 4; // 4×4 samples per pixel = smooth edges
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);

    for py in 0..size {
        for px in 0..size {
            let mut covered = 0.0_f32;

            for sy in 0..samples {
                for sx in 0..samples {
                    let fx = (px as f32 + (sx as f32 + 0.5) / samples as f32) / size as f32;
                    let fy = (py as f32 + (sy as f32 + 0.5) / samples as f32) / size as f32;
                    // -1..1 with a margin so the leaf doesn't touch the icon edge.
                    let u = (fx - 0.5) * 2.0 / 0.92;
                    let v = (fy - 0.5) * 2.0 / 0.92;
                    if in_leaf(u, v) {
                        covered += 1.0;
                    }
                }
            }

            let total = (samples * samples) as f32;
            let alpha = covered / total;
            if alpha <= 0.0 {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            pixels.extend_from_slice(&[
                base[0],
                base[1],
                base[2],
                (alpha * 255.0).round() as u8,
            ]);
        }
    }

    pixels
}

/// The same leaf in ARGB order — the layout StatusNotifierItem requires.
pub fn leaf_argb(size: u32, base: [u8; 3]) -> Vec<u8> {
    let rgba = leaf_rgba(size, base);
    let mut argb = Vec::with_capacity(rgba.len());
    for chunk in rgba.chunks_exact(4) {
        // Transparent pixels must carry a light color, otherwise some desktops
        // render them as black blotches.
        if chunk[3] == 0 {
            argb.extend_from_slice(&[0, base[0], base[0], base[0]]);
        } else {
            argb.extend_from_slice(&[chunk[3], chunk[0], chunk[1], chunk[2]]);
        }
    }
    argb
}

#[cfg(test)]
mod tests {
    use super::{leaf_rgba, GREEN, RED, WHITE};

    /// Every pixel of a drawn leaf must carry the requested colour (the alpha
    /// varies on the edges). This is what the panel shows, so a wrong colour
    /// here means a wrong colour in the status bar.
    #[test]
    fn leaf_is_drawn_in_the_requested_colour() {
        for base in [GREEN, RED, WHITE] {
            let rgba = leaf_rgba(32, base);
            assert_eq!(rgba.len(), 32 * 32 * 4);
            let opaque: Vec<&[u8]> = rgba
                .chunks_exact(4)
                .filter(|px| px[3] > 0)
                .collect();
            assert!(!opaque.is_empty(), "the leaf drew nothing");
            for px in opaque {
                assert_eq!(&px[..3], &base[..], "pixel in the wrong colour");
            }
        }
    }
}
