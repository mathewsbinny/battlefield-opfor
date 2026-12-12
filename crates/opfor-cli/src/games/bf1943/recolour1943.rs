//! BFBC2's deploy screen in BF1943's colours (round BF43-FIX-07, the user's ruling of 2026-12-05: BF1943+ uses
//! BFBC2's own deploy screen recoloured to BF1943's palette; BF1943 Vanilla stays faithful).
//!
//! The palette is taken from BF1943's own deploy screen as the install holds it (`Menu/igm_mp_cq`'s atlas, the
//! player's converted Xbox data): the mean colour of its darkest and lightest opaque texels (the panel brown and the
//! paper), and of its most saturated ones (the accent). [`recolour_texture`] maps every texel of BFBC2's atlas onto
//! it by luminance (dark to light) and saturation (towards the accent), alpha kept: BFBC2's greys become BF1943's
//! browns and paper, its orange highlights BF1943's accent. A DXT5 texture is recoloured through its colour
//! endpoints (BC3 decodes its colour block in four-colour mode whatever their order), so the block layout, the alpha
//! and the indices are BFBC2's.
//!
//! Nothing here is stored: the screen is made again from the two atlases on each switch, so the switch is a pure
//! function of the installed entries and goes back byte for byte.

/// The PC `ITexture` header's size.
const HEADER: usize = 92;
/// `B8G8R8A8`.
const FMT_BGRA8: u32 = 9;
/// BC3 / DXT5.
const FMT_DXT5: u32 = 2;

/// An RGB colour, 0..=255 per channel.
pub type Rgb = [f32; 3];

/// BF1943's palette.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// The darkest opaque texels' mean.
    pub dark: Rgb,
    /// The lightest opaque texels' mean.
    pub light: Rgb,
    /// The most saturated opaque texels' mean.
    pub accent: Rgb,
}

fn word(t: &[u8], k: usize) -> Option<u32> {
    t.get(4 * k..4 * k + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
}

/// `(format, width, height)` of a PC texture, and its texel data.
fn header(t: &[u8]) -> Option<(u32, u32, u32, &[u8])> {
    if word(t, 0)? != 3 {
        return None;
    }
    Some((word(t, 2)?, word(t, 4)?, word(t, 5)?, t.get(HEADER..)?))
}

fn luminance(c: Rgb) -> f32 {
    (0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]) / 255.0
}

fn saturation(c: Rgb) -> f32 {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    if max <= 0.0 { 0.0 } else { (max - min) / max }
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn mean(cs: &[Rgb]) -> Option<Rgb> {
    if cs.is_empty() {
        return None;
    }
    let n = cs.len() as f32;
    let s = cs
        .iter()
        .fold([0.0f32; 3], |a, c| [a[0] + c[0], a[1] + c[1], a[2] + c[2]]);
    Some([s[0] / n, s[1] / n, s[2] / n])
}

/// The palette of a BF1943 atlas (`B8G8R8A8`, the format BF1943's converted menu atlases have): the darkest and
/// lightest tenth and the most saturated twentieth of its opaque texels (alpha over half). `None` for another
/// format or a texture without opaque texels.
#[must_use]
pub fn palette_from_atlas(tex: &[u8]) -> Option<Palette> {
    let (fmt, w, h, data) = header(tex)?;
    if fmt != FMT_BGRA8 {
        return None;
    }
    let n = (w as usize).checked_mul(h as usize)?;
    let mut cs: Vec<Rgb> = data
        .as_chunks::<4>()
        .0
        .iter()
        .take(n)
        .filter(|[_, _, _, a]| *a > 128)
        .map(|[b, g, r, _]| [f32::from(*r), f32::from(*g), f32::from(*b)])
        .collect();
    if cs.is_empty() {
        return None;
    }
    let tenth = (cs.len() / 10).max(1);
    cs.sort_by(|a, b| luminance(*a).total_cmp(&luminance(*b)));
    let dark = mean(cs.get(..tenth)?)?;
    let light = mean(cs.get(cs.len() - tenth..)?)?;
    let twentieth = (cs.len() / 20).max(1);
    cs.sort_by(|a, b| saturation(*b).total_cmp(&saturation(*a)));
    let accent = mean(cs.get(..twentieth)?)?;
    Some(Palette {
        dark,
        light,
        accent,
    })
}

/// One colour on the palette: luminance from dark to light, then towards the accent by its saturation.
#[must_use]
pub fn recolour_rgb(c: Rgb, p: &Palette) -> Rgb {
    let base = lerp(p.dark, p.light, luminance(c));
    // the accent at the colour's own brightness, so a dim highlight stays dim
    let la = luminance(p.accent).max(1e-3);
    let k = luminance(c) / la;
    let accent = [
        (p.accent[0] * k).min(255.0),
        (p.accent[1] * k).min(255.0),
        (p.accent[2] * k).min(255.0),
    ];
    lerp(base, accent, saturation(c))
}

fn to_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn rgb565(v: u16) -> Rgb {
    let r = (v >> 11) & 31;
    let g = (v >> 5) & 63;
    let b = v & 31;
    [
        f32::from(r) * 255.0 / 31.0,
        f32::from(g) * 255.0 / 63.0,
        f32::from(b) * 255.0 / 31.0,
    ]
}

fn to_565(c: Rgb) -> u16 {
    let q = |v: f32, max: f32| (v.clamp(0.0, 255.0) * max / 255.0).round() as u16;
    (q(c[0], 31.0) << 11) | (q(c[1], 63.0) << 5) | q(c[2], 31.0)
}

/// A PC texture recoloured onto `p` (`B8G8R8A8` texel by texel, DXT5 through its colour endpoints), header and
/// alpha kept. `None` for any other format.
#[must_use]
pub fn recolour_texture(tex: &[u8], p: &Palette) -> Option<Vec<u8>> {
    let (fmt, _, _, data) = header(tex)?;
    let mut out = tex.get(..HEADER)?.to_vec();
    match fmt {
        FMT_BGRA8 => {
            for px in data.chunks(4) {
                if let [b, g, r, a] = px {
                    let c = recolour_rgb([f32::from(*r), f32::from(*g), f32::from(*b)], p);
                    out.extend([to_u8(c[2]), to_u8(c[1]), to_u8(c[0]), *a]);
                } else {
                    out.extend_from_slice(px);
                }
            }
        }
        FMT_DXT5 => {
            for blk in data.chunks(16) {
                let mut b = blk.to_vec();
                if let (Some(&[c0a, c0b]), Some(&[c1a, c1b])) = (blk.get(8..10), blk.get(10..12)) {
                    for (at, v) in [
                        (8, u16::from_le_bytes([c0a, c0b])),
                        (10, u16::from_le_bytes([c1a, c1b])),
                    ] {
                        let n = to_565(recolour_rgb(rgb565(v), p)).to_le_bytes();
                        if let Some(dst) = b.get_mut(at..at + 2) {
                            dst.copy_from_slice(&n);
                        }
                    }
                }
                out.extend(b);
            }
        }
        _ => return None,
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PC texture header: version 3, 2D, `fmt`, flag 1, `w` x `h`, one level.
    fn tex(fmt: u32, w: u32, h: u32, data: &[u8]) -> Vec<u8> {
        let mut t = Vec::new();
        for v in [3, 0, fmt, 1, w, h, 0, 1] {
            t.extend(u32::to_le_bytes(v));
        }
        t.extend(u32::to_le_bytes(data.len() as u32));
        t.resize(HEADER, 0);
        t.extend_from_slice(data);
        t
    }

    fn bgra(cs: &[[u8; 4]]) -> Vec<u8> {
        cs.iter()
            .flat_map(|[r, g, b, a]| [*b, *g, *r, *a])
            .collect()
    }

    fn palette() -> Palette {
        // BF1943-like: dark brown panels, paper, a red accent; one transparent texel ignored
        let mut cs = vec![[60, 45, 30, 255]; 10];
        cs.extend(vec![[242, 230, 200, 255]; 10]);
        cs.push([200, 40, 30, 255]);
        cs.push([0, 255, 0, 0]);
        palette_from_atlas(&tex(FMT_BGRA8, cs.len() as u32, 1, &bgra(&cs))).unwrap()
    }

    #[test]
    fn the_palette_comes_from_the_opaque_texels() {
        let p = palette();
        assert_eq!(p.dark, [60.0, 45.0, 30.0]);
        assert_eq!(p.light, [242.0, 230.0, 200.0]);
        assert_eq!(p.accent, [200.0, 40.0, 30.0]);
        assert!(palette_from_atlas(&tex(FMT_DXT5, 4, 4, &[0; 16])).is_none());
        assert!(palette_from_atlas(&tex(FMT_BGRA8, 1, 1, &[0, 0, 0, 0])).is_none());
    }

    #[test]
    fn greys_go_dark_to_light_and_saturated_colours_to_the_accent() {
        let p = palette();
        let white = recolour_rgb([255.0, 255.0, 255.0], &p);
        let black = recolour_rgb([0.0, 0.0, 0.0], &p);
        assert!(
            white.iter().zip(p.light).all(|(a, b)| (a - b).abs() < 0.5),
            "{white:?}"
        );
        assert!(
            black.iter().zip(p.dark).all(|(a, b)| (a - b).abs() < 0.5),
            "{black:?}"
        );
        // BFBC2's orange: fully saturated, so the accent at its brightness (red over green)
        let orange = recolour_rgb([255.0, 160.0, 0.0], &p);
        assert!(orange[0] > orange[1] && orange[1] < 80.0, "{orange:?}");
    }

    #[test]
    fn textures_keep_header_alpha_and_layout() {
        let p = palette();
        let t = tex(
            FMT_BGRA8,
            2,
            1,
            &bgra(&[[255, 255, 255, 7], [0, 0, 0, 200]]),
        );
        let r = recolour_texture(&t, &p).unwrap();
        assert_eq!(r.len(), t.len());
        assert_eq!(r[..HEADER], t[..HEADER]);
        assert_eq!((r[HEADER + 3], r[HEADER + 7]), (7, 200));
        assert_eq!(r[HEADER..HEADER + 3], [200, 230, 242]); // paper, B G R
        // DXT5: only the colour endpoints move; alpha block and indices kept
        let mut blk = [0u8; 16];
        blk[..8].copy_from_slice(&[255, 0, 1, 2, 3, 4, 5, 6]);
        blk[8..10].copy_from_slice(&0xFFFFu16.to_le_bytes());
        blk[10..12].copy_from_slice(&0x0000u16.to_le_bytes());
        blk[12..].copy_from_slice(&[0x1B; 4]);
        let d = tex(FMT_DXT5, 4, 4, &blk);
        let r = recolour_texture(&d, &p).unwrap();
        assert_eq!(r.len(), d.len());
        assert_eq!(r[HEADER..HEADER + 8], blk[..8]);
        assert_eq!(r[HEADER + 12..], blk[12..]);
        assert_eq!(
            u16::from_le_bytes([r[HEADER + 8], r[HEADER + 9]]),
            to_565(p.light)
        );
        assert_eq!(
            u16::from_le_bytes([r[HEADER + 10], r[HEADER + 11]]),
            to_565(p.dark)
        );
        // deterministic
        assert_eq!(recolour_texture(&d, &p), Some(r));
        assert!(recolour_texture(&tex(0, 4, 4, &[0; 8]), &p).is_none());
    }
}
