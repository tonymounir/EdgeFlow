//! EdgeFlow wave icon, drawn by a tiny software rasterizer.
//! Used at runtime for the tray and window icons, and by `build.rs` to make the exe's `.ico`.

/// Signed distance from `(px, py)` to a rounded rectangle centred at `(cx, cy)`; negative inside.
fn rounded_box(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hw - r);
    let qy = (py - cy).abs() - (hh - r);
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

pub fn icon_pixels(size: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    let u = size as f32;
    for y in 0..size {
        for x in 0..size {
            let mut px = [0.; 4];
            for i in 0..4 {
                for j in 0..4 {
                    let a = (x as f32 + (i as f32 + 0.5) / 4.) / u;
                    let b = (y as f32 + (j as f32 + 0.5) / 4.) / u;
                    let d = rounded_box(a, b, 0.5, 0.5, 0.49, 0.49, 0.21);
                    if d > 0. {
                        continue;
                    }
                    let t = 0.38 * a + 0.62 * b;
                    let col = if d > -0.044 {
                        [66. + 135. * t, 247. - 120. * t, 238.]
                    } else {
                        let wave = 0.085 * (8. * a + 1.8).sin() - 0.18 * (a - 0.5);
                        let thick = 0.085 * ((a - 0.105) * 3.98).sin().max(0.).sqrt();
                        if (b - wave - 0.37).abs() < thick {
                            [65. + 60. * a, 255. - 112. * a, 240.]
                        } else if (b - wave - 0.63).abs() < thick {
                            [76. + 150. * a, 194. - 86. * a, 255.]
                        } else {
                            [12. + 31. * t, 42., 56. + 20. * t]
                        }
                    };
                    for c in 0..3 {
                        px[c] += col[c];
                    }
                    px[3] += 1.;
                }
            }
            for c in 0..3 {
                out.push((px[c] / px[3].max(1.0_f32)) as u8);
            }
            out.push((px[3] * 255. / 16.) as u8);
        }
    }
    out
}
#[test]
fn edgeflow_art() {
    let data = icon_pixels(32);
    assert_eq!(data[3], 0);
    assert!(data.chunks_exact(4).any(|v| v[1] > 205 && v[2] > 220));
    assert!(data.chunks_exact(4).any(|v| v[0] > 160 && v[2] > 240));
}
