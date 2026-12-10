use super::ink::*;

// Profile in millimetres, from the shallow central punt to the bearing
// ring and the rolled heel. Small mould ridges interrupt only the heel.
fn profile(r: f32) -> f32 {
    let bump = |u: f32, w: f32| (-((r - u) / w).powi(2)).exp();
    3.2 + 3.9 * bump(0., 0.61) + 2.5 * bump(0.864, 0.108) - 0.38 * bump(0.968, 0.022)
        + 4.8 * bump(1.121, 0.092)
        + 1.4 * bump(1.28, 0.19)
}
// Curvature, the bevel and moulded rings stay fixed as the water moves.
#[derive(Clone, Copy)]
struct Lens {
    edge: f32,
    inner: f32,
    thickness: f32,
    fade: f32,
    seams: f32,
    lowlight: f32,
}
pub(super) struct Bottle {
    lens: Vec<Lens>,
    light: Art,
}

pub(super) fn glass(p: &mut Art) -> Bottle {
    let mut lens = Vec::with_capacity(p.w * p.h);
    p.all(|x, y, _| {
        let dx = x - 486.;
        let dy = (y - 316.) * 1.065;
        let a = dy.atan2(dx);
        let r = dx.hypot(dy) / 349.;
        let ridge = ease(0.965, 1.04, r) * ease(1.19, 1.11, r);
        let w = (a * 96. + 0.69 * (a * 9.).sin()).sin();
        let r = r + 0.01 * (a * 3.).cos() + 0.006 * noise(x * 0.023, y * 0.031) + ridge * 0.005 * w;
        let slope = (profile(r + 0.002) - profile(r - 0.002)) / (0.004 * 34.);
        let normal = slope.atan();
        // Ray travelling from glass into water. Angular magnification turns
        // negative at the inner shoulder, doubling the edge of a passing shape.
        let incident = (r * 0.72).atan();
        let ray_glass = (incident.sin() / 1.52).asin();
        let refracted = ((ray_glass - normal).sin() * 1.52 / 1.333)
            .clamp(-1., 1.)
            .asin()
            + normal;
        let k = 0.41 + 0.28 * r * r + 0.72 * refracted.tan() / (r + 0.16);
        let scatter = noise(x * 0.034, y * 0.034) - 0.5;
        let facing = (a + 2.32 + normal * 1.91).cos() + scatter * 0.14;
        let glint = (0.62 + 0.38 * (a * 3. + 0.81).sin()) * facing.abs().powi(8) + 0.22 * ridge * w;
        let edge = ease(0.62, 0.95, r);
        let inner = ease(0.705, 0.848, r);
        let bevel = ease(0.936, 1.18, r);
        let fade = ease(1.18, 1.67, r);
        let thickness = 0.54 * inner + 0.36 * bevel;
        let band = |d: f32, w: f32| ease(w, 0., (r - d).abs());
        let seams = band(0.725, 0.012)
            + 0.67 * band(0.843, 0.034)
            + 0.8 * band(0.934, 0.009)
            + 0.45 * band(0.977, 0.024)
            + 0.82 * band(1.084, 0.057)
            + 0.65 * band(1.214, 0.016);
        let lowlight = band(0.898, 0.055) + band(1.028, 0.054) + band(1.157, 0.034);
        lens.push(Lens {
            edge,
            inner,
            thickness,
            fade,
            seams,
            lowlight,
        });
        [r, k, glint]
    });
    Bottle {
        lens,
        light: Art::new(p.w / 2, p.h / 2),
    }
}

fn shoal(a: &mut Art, t: f32, light: &mut Art) {
    // Luminous, rippled ceiling of water and shafts of scattered daylight.
    // Only the broad shafts of light are interpolated. The moving fish,
    // wake and oars are drawn afterwards at the full optical resolution.
    light.all(|x, y, _| {
        let depth = ease(4., 550., y);
        let q = noise(x * 0.012 + t * 0.22, y * 0.063 - t * 0.49);
        let ripple = noise(x * 0.024 - t * 0.41 + q * 0.86, y * 0.13 + t * 0.37);
        let shaft = noise((x + y * 0.32) * 0.017 + t * 0.21, y * 0.0014);
        let surface = ease(305., 41., y + 67. * (q - 0.5));
        let crest = ease(0.75, 0.99, q * 0.39 + ripple * 0.72);
        let back = grad(0x67a8a4, 0x082b39, depth);
        let hue = mix(
            back,
            c(0xfaf1cc),
            (0.11 + 0.77 * q + 0.36 * crest) * surface,
        );
        let beam = ease(380., 16., (x - 374. + y * 0.21).abs()) * (0.14 + 0.68 * shaft);
        mix(hue, c(0xfff1bf), beam * (1. - depth * 0.92))
    });
    a.all(|x, y, _| light.at(x, y));
    // Seen from under the surface, keel first, with two oars and a broken wake.
    let boat = 1110. - t * 72.;
    let y = 150. + 12. * (t * 0.57).cos();
    for j in 0..55 {
        let x = boat + 67. + rnd(j) * 276.;
        let dy = (hash(j, 3) - 0.5) * (x - boat) * 0.55;
        a.egg(x, y + dy, 24. * rnd(j + 811), 1.7, -0.11, 0xf6fff2, 0.61);
    }
    for sign in [-1., 1.] {
        let phi = (t * 2.7).sin();
        a.line(
            (boat + 11., y),
            (boat + phi * 47., y + sign * 116.),
            6.,
            0x213c41,
        );
        a.egg(
            boat + phi * 47.,
            y + sign * 112.,
            8.,
            26.,
            -sign * phi * 0.35,
            0x243b3d,
            0.92,
        );
    }
    a.poly(
        &[
            (boat - 156., y),
            (boat - 101., y - 28.),
            (boat - 43., y - 42.),
            (boat + 72., y - 40.),
            (boat + 128., y - 24.),
            (boat + 128., y + 24.),
            (boat + 72., y + 40.),
            (boat - 43., y + 42.),
            (boat - 101., y + 28.),
        ],
        0x15353c,
    );
    a.line((boat - 141., y), (boat + 121., y), 5., 0x315053);
    // The hull is several metres above the fish, behind broken surface reflections.
    a.area(boat - 155., y - 43., boat + 130., y + 43., |u, v, b| {
        let light = noise(u * 0.047 + t * 0.34, v * 0.17 - t * 0.21);
        if b[0] > 0.25 {
            return b;
        }
        mix(b, c(0xc9dcbe), 0.11 + 0.31 * light)
    });
    for i in 0..10 {
        let f = i as f32;
        let x = -215. + (t * (58. + rnd(i) * 15.) - f * 151. + 491.).rem_euclid(1510.);
        let y = 275. + ((i * 3) % 7) as f32 * 33. + 16. * (f + t * 0.71).cos();
        let l = 20. + hash(i, 3) * 48.;
        let h = l * (0.193 + hash(i, 8) * 0.076);
        let wave = (t * 4.5 + f).sin() * h * 0.56;
        let shade = if i < 2 { 0x082632 } else { 0x173b40 };
        // Tail beats travel along the spine, with a much smaller excursion at the gills.
        let mut body = [(0., 0.); 42];
        for j in 0..=20 {
            let u = j as f32 / 20.;
            let width = h * (PI * u).sin().max(0.).powf(0.72) * (0.32 + u * 1.25);
            let spine = y + wave * (1. - u).powi(2) - h * 0.12 * (PI * u).sin();
            body[j] = (x + l * (2. * u - 1.), spine - width);
            body[41 - j] = (body[j].0, spine + width);
        }
        a.veil(&body, shade, 0.64 + 0.34 * hash(i, 36));
        a.veil(
            &[
                (x - l * 0.71, y + wave * 0.74),
                (x - l * 1.4, y - h + wave),
                (x - l * 1.24, y + wave),
                (x - l * 1.38, y + h + wave),
            ],
            shade,
            0.98,
        );
        a.veil(
            &[
                (x - l * 0.15, y - h * 0.81),
                (x - l * 0.41, y - h * 1.52),
                (x + l * 0.27, y - h * 0.89),
            ],
            shade,
            0.87,
        );
        a.veil(
            &[
                (x + l * 0.22, y + h * 0.54),
                (x - l * 0.23, y + h * 1.27),
                (x - l * 0.09, y + h * 0.53),
            ],
            shade,
            0.82,
        );
        a.egg(x + l * 0.65, y - h * 0.22, 1.9, 1.9, 0., 0xaff7c0, 0.56);
        a.stroke(
            (x + l * 0.04, y + h * 0.75),
            (x + l * 0.58, y + h * 0.61),
            1.6,
            0x9edbc0,
            0.28,
        );
    }
}
pub(super) fn bend(p: &mut Art, t: f32, a: &mut Art, glass: &mut Bottle) {
    shoal(a, t, &mut glass.light);
    let mut rings = glass.lens.iter();
    p.all(|x, y, [_, k, g]| {
        let &Lens {
            edge,
            inner,
            thickness,
            fade,
            seams,
            lowlight,
        } = rings.next().unwrap();
        let u = x - 486.;
        let v = y - 316.;
        let wave = noise(x * 0.016 - t * 0.38, y * 0.055 + t * 0.46) - 0.5;
        let rough = noise(x * 0.044 + t * 0.22, y * 0.14 - t * 0.74) - 0.5;
        let texture = ease(316., 36., y);
        let distortion = (wave * 18. + rough * 6.) * (0.44 + texture * 1.76 + edge * 0.85);
        let sx = 511. + u * k + distortion * 0.47;
        let sy = 299. + v * k + distortion;
        let offset = 0.62 + edge * 2. + 3.7 * texture;
        let s = a.at(sx, sy);
        let left = a.at(sx - offset, sy + offset);
        let right = a.at(sx + offset, sy - offset);
        let focus = mix(s, mix(left, right, 0.5), 0.44 + 0.38 * texture);
        let split = [left[0], focus[1], right[2]];
        let transmitted = mix(focus, split, edge * 0.33);
        let mut col = mix(transmitted, c(0x082929), thickness);
        // Long, broken highlights follow the curvature, leaving the opposite
        // quadrant dark. The moving surface lights both sides of the glass.
        let glint = (g + 0.21 * wave + 0.105 * rough).max(0.);
        col = mul(col, 1. - 0.72 * lowlight);
        col = mix(
            col,
            c(0x78beb0),
            (0.07 + glint) * seams * 0.86 + inner * 0.24 * glint,
        );
        col = mix(
            col,
            c(0xffffe7),
            ease(0.25, 0.97, glint * seams) * 0.87 + edge * ease(0.62, 1., glint) * 0.53,
        );
        let fleck = hash(x as i32, y as i32);
        col = mix(col, c(0x051524), fade * 0.96);
        mul(col, 0.93 + 0.13 * fleck + 0.06 * wave)
    });
    // Each air pocket lenses the same passing shoal and carries a small inverted highlight.
    a.px.copy_from_slice(&p.px);
    for i in 0..96 {
        let phase = hash(i, 8) * TAU;
        let size = 1.1 + 22. * rnd(i).powi(11);
        let y = 664. - (hash(i, 22) * 742. + t * (28. + size * 1.6)).rem_euclid(742.);
        let x =
            503. + (hash(i, 16) - 0.5) * 532. + (y * 0.011 + phase + t).sin() * (12. + size * 0.38);
        let r = size * (1. + 0.07 * (phase + t * 2.).sin());
        p.area(x - r, y - r, x + r, y + r, |u, v, b| {
            let dx = (u - x) / r;
            let dy = (v - y) / r;
            let q = dx * dx + dy * dy;
            if q > 1. {
                return b;
            }
            let l = a.at(x - dx * r * (1.9 - q), y - dy * r * (1.9 - q));
            let bright = (dx * 0.56 + dy * 0.82).abs().powi(4);
            let s = mix(l, c(0x002735), ease(0.22, 0.84, q) * 0.68);
            mix(
                s,
                c(0xedffe9),
                ease(0.65, 0.96, q) * (0.15 + 0.84 * bright)
                    + ease(0.13, 0.01, (dx + 0.34).powi(2) + (dy + 0.56).powi(2)),
            )
        });
    }
    // Leave the gaps between glyphs open in the shaded water. Bright
    // caustics run together, while the air and dark glass stay stippled.
    let w = p.w;
    for (i, b) in p.px.iter_mut().enumerate() {
        let x = (i % w) % 3;
        let y = (i / w) % 3;
        let lum = 0.23 * b[0] + 0.62 * b[1] + 0.15 * b[2];
        let d = if x == 1 && y == 1 {
            0.
        } else if x == 1 || y == 1 {
            1.
        } else {
            2.
        };
        let coverage = ease(d - 0.91, d + 0.46, lum * 2.7 + 0.13);
        *b = mul(*b, 0.68 + coverage * 0.61);
    }
}
