//! Single-shot studies. Placements use a 1020 × 600 film plane and absolute time.
use super::ink::*;
use crate::scene::{Material, Sample};
mod end;
mod farewell;
mod figure;
pub(in crate::scene) mod heron;
mod kitten;
mod lamp;
mod observer;
mod reader;
mod snow;
mod sparrows;
mod sunlight;
mod today;
mod yellow;

type Paint = fn(&mut Art, &Art, f32);
struct Shot {
    length: f32,
    prepare: fn(&mut Art),
    paint: Paint,
}
const SHOTS: &[Shot] = &[
    Shot {
        length: 14.,
        prepare: lamp::bedroom,
        paint: lamp::night,
    },
    Shot {
        length: 14.,
        prepare: sunlight::valley,
        paint: sunlight::depart,
    },
    Shot {
        length: 13.,
        prepare: sparrows::morning,
        paint: sparrows::flight,
    },
    Shot {
        length: 16.,
        prepare: yellow::park,
        paint: yellow::drift,
    },
    Shot {
        length: 13.,
        prepare: snow::townscape,
        paint: snow::snowfall,
    },
    Shot {
        length: 13.,
        prepare: kitten::floor,
        paint: kitten::watch,
    },
    Shot {
        length: 13.,
        prepare: today::bedside,
        paint: today::ripple,
    },
    Shot {
        length: 14.,
        prepare: reader::opposite,
        paint: reader::read,
    },
    Shot {
        length: 14.,
        prepare: farewell::park,
        paint: farewell::part,
    },
    Shot {
        length: 15.,
        prepare: end::bay,
        paint: end::sail,
    },
    Shot {
        length: 16.,
        prepare: observer::street,
        paint: observer::supper,
    },
];
fn shot(kind: u8) -> &'static Shot {
    &SHOTS[usize::from(kind - 58)]
}
pub(in crate::scene) fn duration(kind: u8) -> f32 {
    shot(kind).length
}
pub(in crate::scene) struct Artwork {
    scene: &'static Shot,
    plate: Art,
    image: Art,
    grain: Vec<f32>,
}
impl Artwork {
    pub(in crate::scene) fn new(kind: u8, w: usize, h: usize) -> Self {
        // Snowy County pulls out from the windows. Draw the stationary
        // architecture once at twice the output density in each axis.
        let factor = if kind == crate::scene::SNOWY_COUNTY {
            2
        } else {
            1
        };
        let mut plate = Art::new(w * factor, h * factor);
        let scene = shot(kind);
        (scene.prepare)(&mut plate);
        let grain = (0..w * h)
            .map(|i| {
                let x = (i % w) as f32 / w as f32 - 0.5;
                let y = (i / w) as f32 / h as f32 - 0.5;
                1.045 + (rnd(i as i32) - 0.5) * 0.081 - 0.35 * x * x - 0.29 * y * y
            })
            .collect();
        Self {
            scene,
            image: Art::new(w, h),
            plate,
            grain,
        }
    }
    pub(in crate::scene) fn update(&mut self, t: f32) {
        if self.plate.w == self.image.w {
            self.image.px.copy_from_slice(&self.plate.px);
        }
        (self.scene.paint)(&mut self.image, &self.plate, t.clamp(0., self.scene.length));
        for (rgb, &gain) in self.image.px.iter_mut().zip(&self.grain) {
            *rgb = mul(*rgb, gain)
        }
    }
    pub(in crate::scene) fn sample(&self, x: usize, y: usize) -> Sample {
        Sample::new(self.image.px[y * self.image.w + x], Material::Solid)
    }
}

fn path(p: &mut Art, pts: &[Pt], w: f32, col: u32, alpha: f32) {
    for a in pts.windows(2) {
        p.stroke(a[0], a[1], w, col, alpha)
    }
}
fn point(a: Pt, b: Pt, t: f32) -> Pt {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}
fn quad(a: Pt, b: Pt, d: Pt, t: f32) -> Pt {
    point(point(a, b, t), point(b, d, t), t)
}
fn taper(p: &mut Art, a: Pt, b: Pt, d: Pt, width: f32, end: f32, col: u32) {
    let mut last = a;
    for j in 1..=20 {
        let q = j as f32 / 20.;
        let next = quad(a, b, d, q);
        p.line(last, next, lerp(width, end, q), col);
        last = next;
    }
}
fn town(p: &mut Art, y: f32, scale: f32, seed: i32, lit: bool) {
    let mut x = -24.;
    let mut i = seed;
    while x < 1020. {
        let h = (8. + rnd(i) * 65.) * scale;
        let w = (14. + rnd(i + 719) * 51.) * scale;
        let body = if lit {
            [0x11223b, 0x152d4b, 0x1f3750]
        } else {
            [0x827873, 0x625c5d, 0x9e846a]
        };
        p.rect(x, y - h, w, h + 2., body[i as usize % 3]);
        p.rect(
            x + 0.7 * w,
            y - h,
            w * 0.3,
            h,
            if lit { 0x101c34 } else { 0x595764 },
        );
        if rnd(i + 60) > 0.67 {
            p.rect(
                x + 0.25 * w,
                y - h - 6. * scale,
                6. * scale,
                7. * scale,
                body[0],
            );
        }
        for j in 0..(w / (6. * scale)) as i32 {
            for k in 0..(h / (9. * scale)) as i32 {
                let a = hash(i * 123 + j, k);
                if a < 0.38 {
                    continue;
                }
                let color = if !lit {
                    0x393f4d
                } else if a > 0.94 {
                    0xffb65f
                } else if a > 0.87 {
                    0xffedc3
                } else {
                    0x365573
                };
                p.boxa(
                    x + (2. + 6. * j as f32) * scale,
                    y - h + (4. + k as f32 * 9.) * scale,
                    2.7 * scale,
                    3.6 * scale,
                    color,
                    0.8,
                )
            }
        }
        x += w;
        i += 1;
    }
}
fn spray(p: &mut Art, x: f32, y: f32, r: f32, seed: i32, dye: [u32; 5]) {
    let sign = if x < 357. { 1. } else { -1. };
    for j in 0..35 {
        let a = rnd(seed * 137 + j) * TAU;
        let rad = rnd(seed * 23 + j + 400).sqrt();
        let (u, v) = (rad * a.cos(), rad * a.sin());
        let cx = x + u * r;
        let cy = y + v * r * 0.78;
        let s = (0.11 + 0.21 * hash(seed, j)) * r;
        let local = (0.65 + 0.52 * (sign * u - v) + hash(seed * 3, j) * 0.99).clamp(0., 3.6);
        p.egg(cx, cy, s * 1.1, s * 0.78, a, dye[local as usize], 0.95);
        for i in 0..23 {
            let b = hash(j + i * 201, seed) * TAU;
            let b2 = hash(j - i * 302, seed).sqrt();
            let w = s * (0.042 + 0.35 * hash(seed + i, j + 1));
            let c =
                local + 0.8 * hash(seed + i + 1, j + 11) + 0.38 * sign * b.cos() - 0.77 * b.sin();
            p.egg(
                cx + b.cos() * s * b2 * 1.33,
                cy + b.sin() * s * b2,
                w,
                w * 0.56,
                b * 0.63,
                dye[c.clamp(0., 4.) as usize],
                0.9,
            );
        }
    }
}
fn ridge(p: &mut Art, level: f32, rise: f32, seed: f32, col: u32) {
    for i in 0..p.w {
        let x = i as f32 * p.unit;
        let top = level
            - rise
                * (0.66 * noise(x * 0.004, seed)
                    + 0.27 * noise(x * 0.015, seed)
                    + 0.07 * noise(x * 0.16, seed));
        p.rect(x, top, p.unit + 0.2, level - top + 1., col);
    }
}
// A separable moving average keeps changes of focus independent of frame history.
fn soften(p: &mut Art, radius: f32) {
    let radius = (radius / p.unit).max(0.);
    if radius < 0.001 {
        return;
    }
    let mut tmp = vec![[0.; 3]; p.px.len()];
    for (lines, len, step, stride) in [(p.h, p.w, 1, p.w), (p.w, p.h, p.w, 1)] {
        let r = (radius as usize).min(len - 1);
        let tail = radius.fract();
        let norm = 1. / ((r * 2 + 1) as f32 + 2. * tail);
        for line in 0..lines {
            let start = line * stride;
            let mut sum = p.px[start].map(|v| v * (r + 1) as f32);
            for i in 1..=r {
                for (s, v) in sum.iter_mut().zip(p.px[start + i * step]) {
                    *s += v
                }
            }
            for i in 0..len {
                let old = p.px[start + i.saturating_sub(r) * step];
                let new = p.px[start + (i + r + 1).min(len - 1) * step];
                let l = p.px[start + i.saturating_sub(r + 1) * step];
                for k in 0..3 {
                    tmp[start + i * step][k] = (sum[k] + tail * (l[k] + new[k])) * norm;
                    sum[k] += new[k] - old[k]
                }
            }
        }
        std::mem::swap(&mut p.px, &mut tmp);
    }
}

#[cfg(test)]
mod tests {
    use crate::scene::{Scene, duration};
    #[test]
    fn all_twelve_previews_can_be_scrubbed_in_any_order() {
        for kind in 58..=69 {
            let mut scene = Scene::new(kind, 204, 120, &[]);
            let mut render = |t: f32| {
                scene.prepare(t);
                let pixels: Vec<_> = (0..204 * 120)
                    .map(|i| scene.sample(i % 204, i / 204, t).color)
                    .collect();
                assert!(
                    pixels.iter().flatten().all(|c| c.is_finite()),
                    "invalid color for {kind} at {t}"
                );
                pixels
            };
            let len = duration(kind).unwrap();
            let start = render(0.);
            let mid = render(len * 0.49);
            let end = render(len);
            assert!(start != mid && mid != end, "static shot {kind}");
            assert!(
                render(0.) == start && render(len * 0.49) == mid,
                "time-dependent seek for {kind}"
            );
        }
    }
}
