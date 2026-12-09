//! Room. The footprint is the roughly 8 × 10 ft Ludlow single.
//! Only the recurring doorway is fictional: in the residence, rooms
//! connect through a shared bathroom. All coordinates are in metres.
use super::super::super::{Color, hash, mix, noise, smooth, tint};
use super::super::paint::Painting;
use super::camera::{Camera, Vec3};

const WIDTH: f32 = 2.44;
const WALL: f32 = WIDTH / 2.;
const LENGTH: f32 = 3.05;
const HEIGHT: f32 = 2.62;
const PASSAGE: f32 = 6.5;
const LEFT: f32 = -0.57;
const RIGHT: f32 = 0.26;
const HEAD: f32 = 2.08;
const BED: f32 = 0.295;

fn viewpoint(phase: f32, second: bool) -> (Camera, f32) {
    // At both ends of a passage the viewer is just inside the room.
    // Look briefly towards the only window, then follow the aisle.
    let stride = smooth(0.35, 6.17, phase);
    let look = 1. - smooth(0.23, 2.4, phase) + smooth(4.43, 6.18, phase);
    let z = 0.235 + LENGTH * stride;
    let x = -0.128 + 0.058 * (stride * std::f32::consts::PI).sin();
    let eye = [x, 1.43, z];
    // A passing glance at what the next tenant has left behind.
    let glance = if second {
        smooth(0.06, 2.15, phase) * (1. - smooth(2.36, 3.97, phase))
    } else {
        0.
    };
    let camera = Camera::new(
        eye,
        [
            x - 0.032 + 0.167 * look - 0.31 * glance,
            1.245 - 0.05 * look - 0.309 * glance,
            z + 1.,
        ],
        0.916,
    );
    let angle = 2.04 * smooth(0.44, 3.98, phase);
    (camera, angle)
}

// A transom, a single roller shade and a view between roofs. Parallax
// comes from the same world ray through the window at every camera pose.
fn window(local: f32, y: f32, ray: Vec3, alt: bool) -> Color {
    let u = local - 0.59;
    let v = y - 0.865;
    let edge = u.min(1.86 - u).min(v).min(1.50 - v);
    let shade = if alt { 0.48 } else { 0.192 };
    if edge < 0.016 {
        return tint(0xD6D7CC);
    }
    if edge < 0.06 {
        return tint(0x394857);
    }
    if v > 1.5 - shade {
        if v < 1.53 - shade {
            return tint(0x8B8D88);
        }
        return mix(tint(0xC8C5B6), tint(0xEEE9D5), smooth(0.02, 0.28, 1.5 - v));
    }
    if (u - 0.92).abs() < 0.034 || (v - 0.56).abs() < 0.027 {
        return tint(0x344354);
    }
    if (u - 1.742).abs() < 0.007 && v > 0.38 {
        return tint(0xB8B8AF);
    }
    let mut sky = mix(
        tint(if alt { 0x799CC1 } else { 0x659ECB }),
        tint(0xFFE7C8),
        smooth(0.46, -0.05, ray[1]),
    );
    // Cast through the pane into fixed city blocks. The closest of the
    // facade, return and rooftop is used, including for oblique views.
    let mut nearest = f32::INFINITY;
    for (front, left, width, roof, depth, brick) in [
        (46., 15., 18., 8., 10., 0x8798A8),
        (40., 35., 14., 10., 11., 0x768494),
        (44., 51., 20., 6., 12., 0x8792A2),
        (33., 68., 22., 3., 12., 0x807980),
        (19., 11., 12., 3.6, 8., 0x94665C),
        (18., 23.6, 11., 1.2, 8., 0x946452),
        (16., 35., 12., 2.4, 9., 0x836459),
        (12., 4., 13., -1.65, 6., 0x725D56),
        (12., 17.4, 14., -0.91, 8., 0x986252),
    ] {
        let tx = front / ray[0];
        let tz = (left - local) / ray[2];
        let ty = if ray[1] < 0. { (roof - y) / ray[1] } else { 0. };
        let t = tx.max(tz).max(ty);
        if t >= nearest {
            continue;
        }
        let x = ray[0] * t - front;
        let z = local + ray[2] * t - left;
        let down = roof - y - ray[1] * t;
        if x > depth || z > width || down < -0.0001 {
            continue;
        }
        nearest = t;
        let side = tz > tx;
        let span = if side { depth } else { width };
        let along = if side { x } else { z };
        let bays = (span / 2.12).round();
        let col = along * bays / span;
        let row = (down - 0.46) / 3.08;
        let pane = (col.fract() - 0.5).abs();
        let v = row.fract();
        let mut facade = if t == ty {
            tint(0x77777B)
        } else if down < 0.44 {
            tint(if down < 0.15 { 0xC0B5A7 } else { 0x474853 })
        } else if pane < 0.325 && (0.205..0.815).contains(&v) {
            let shade = hash(col.floor() as i32, row.floor() as i32);
            let reflection = 0.16 + shade * 0.41 + 0.15 * (1. - v);
            let glass = mix(tint(0x20344E), tint(0xA6B6C5), reflection);
            if (v - 0.5).abs() < 0.027 {
                tint(0x91959C)
            } else {
                glass
            }
        } else if pane < 0.38 && (0.815..0.87).contains(&v) {
            tint(0xB4A99F)
        } else {
            tint(brick)
        };
        if side && t != ty {
            facade = mix(facade, tint(0x1C2839), 0.38);
        }
        sky = mix(facade, tint(0xC3D7E7), smooth(10., 55., front) * 0.46);
    }
    mix(sky, tint(0xE2F2FA), if alt { 0.15 } else { 0.24 })
}

fn daylight(x: f32, y: f32, local: f32, alt: bool) -> f32 {
    let wx = local - 0.34 * (WALL - x);
    let wy = y + (WALL - x) * 1.12;
    let blur = 0.13 + 0.085 * (WALL - x);
    let shade = if alt { 1.88 } else { 2.17 };
    let patch = smooth(0.59 - blur, 0.59 + blur, wx)
        * smooth(2.45 + blur, 2.45 - blur, wx)
        * smooth(0.865 - blur, 0.865 + blur, wy)
        * smooth(shade + blur, shade - blur, wy);
    let mullion = |offset: f32| 0.62 + 0.38 * smooth(0., blur, offset.abs());
    patch * mullion(wx - 1.51) * mullion(wy - 1.425)
}

fn surfaces(p: &mut Painting, c: Camera, second: bool, sun: f32) {
    p.wash(|uv, _| {
        let ray = c.ray(uv);
        let xwall = if ray[0] > 0. { WALL } else { -WALL };
        let ywall = if ray[1] > 0. { HEIGHT } else { 0. };
        let dx = (xwall - c.eye[0]) / ray[0];
        let dy = (ywall - c.eye[1]) / ray[1];
        let side = dx < dy;
        let d = dx.min(dy);
        let x = c.eye[0] + ray[0] * d;
        let y = c.eye[1] + ray[1] * d;
        let z = c.eye[2] + ray[2] * d;
        let local = z.rem_euclid(LENGTH);
        let alt = second ^ ((z / LENGTH).floor() as i32 % 2 != 0);
        if side && x > 0. && (0.59..2.45).contains(&local) && (0.865..2.365).contains(&y) {
            return window(local, y, ray, alt);
        }
        let edge = local.min(LENGTH - local);
        let bounce = smooth(0., 0.48, edge);
        if side {
            if y < 0.086 {
                return tint(0x57595C);
            }
            let level = smooth(0.1, 2.0, y);
            let wash = if x < 0. {
                0.44 + 0.24 * level
            } else {
                0.24 + 0.18 * level
            };
            return mix(
                tint(0x838991),
                tint(0xF5EFE1),
                wash * bounce * 0.52 + wash * 0.48 + 0.075 * (sun - 0.75) * level,
            );
        }
        if ray[1] > 0. {
            return mix(tint(0xB0B5B4), tint(0xE0E2DD), 0.17 + 0.56 * bounce);
        }
        // Low sheen on pale flooring. The window casts the same divided
        // patch of daylight on both the aisle and the bed.
        let light = daylight(x, 0., local, alt);
        let open = smooth(-0.88, -0.38, x) * smooth(0.48, 0.13, x);
        let value = 0.08 + 0.27 * open + 0.14 * bounce + 0.122 + 0.048 * noise(x * 10., local * 9.);
        let base = mix(tint(0x515057), tint(0xC5B7A2), value);
        mix(base, tint(0xFFF0CB), light * 0.39 * sun)
    });
}

// A cuboid shows its inward-facing end and the top or underside, as
// appropriate. Furniture on opposite walls thus has opposite reveals.
fn solid(p: &mut Painting, c: Camera, a: Vec3, b: Vec3, inks: [u32; 3]) {
    let [l, y, z] = a;
    let [r, top, far] = b;
    if far < c.eye[2] - 0.36 {
        return;
    }
    let [face, side, upper] = inks;
    if c.eye[0] < l || c.eye[0] > r {
        let x = if c.eye[0] < l { l } else { r };
        c.polygon(
            p,
            [[x, y, z], [x, y, far], [x, top, far], [x, top, z]],
            side,
        );
    }
    if c.eye[1] > top {
        c.floor(p, [l, z, r, far], top, upper);
    } else if c.eye[1] < y {
        c.floor(p, [l, z, r, far], y, face);
    }
    if c.eye[2] < z {
        c.plate(p, l, y, z, r - l, top - y, face);
    }
}

fn end_wall(p: &mut Painting, c: Camera, z: f32, alt: bool) {
    let wall = if alt { 0xC1BCB3 } else { 0xC6C5BC };
    for (a, b) in [(-WALL, LEFT), (RIGHT, WALL)] {
        c.plate(p, a, 0., z, b - a, HEIGHT, wall);
        c.plate(p, a, 0., z - 0.009, b - a, 0.082, 0x525458);
    }
    c.plate(p, LEFT, HEAD, z, RIGHT - LEFT, HEIGHT - HEAD, wall);
    // Flat painted steel jamb, rubber stop and narrow metal threshold.
    for (d, w, ink) in [
        (0.035, 0.07, 0x66696B),
        (0.035, 0.049, 0xA8A89F),
        (0.002, 0.016, 0x36393A),
    ] {
        for x in [LEFT - d, RIGHT + d] {
            c.plate(p, x - w / 2., 0., z - 0.026, w, HEAD + d, ink);
        }
        c.plate(
            p,
            LEFT - d - w / 2.,
            HEAD + d - w / 2.,
            z - 0.026,
            RIGHT - LEFT + 2. * d + w,
            w,
            ink,
        );
    }
    c.floor(p, [LEFT, z - 0.034, RIGHT, z + 0.05], 0.008, 0x555C60);
    // Switch and intercom. A clean rectangle and old tape corners remain
    // above the pillow where the last student removed a print.
    c.plate(p, 0.398, 1.105, z - 0.02, 0.085, 0.138, 0x96948A);
    c.plate(p, 0.402, 1.114, z - 0.025, 0.078, 0.13, 0xEBE8D8);
    c.plate(p, 0.428, 1.155, z - 0.027, 0.026, 0.042, 0x888C87);
    c.plate(p, 0.585, 1.254, z - 0.012, 0.44, 0.57, 0xD3D0C5);
    for a in [0.59, 0.99] {
        for b in [1.28, 1.80] {
            c.line(
                p,
                [a - 0.021, b - 0.021, z - 0.018],
                [a + 0.04, b + 0.016, z - 0.018],
                0.012,
                0xB19F7D,
            );
        }
    }
    if alt {
        c.plate(p, 0.636, 1.341, z - 0.026, 0.34, 0.437, 0xEAE3CD);
        c.plate(p, 0.659, 1.417, z - 0.028, 0.294, 0.338, 0x3A5560);
        c.polygon(
            p,
            [
                [0.659, 1.417, z - 0.03],
                [0.83, 1.68, z - 0.03],
                [0.93, 1.417, z - 0.03],
            ],
            0xD88A58,
        );
        c.plate(p, 0.774, 1.755, z - 0.031, 0.076, 0.042, 0xB8A989);
    }
    c.plate(p, -0.875, 1.25, z - 0.024, 0.135, 0.227, 0x87887D);
    c.plate(p, -0.881, 1.267, z - 0.03, 0.128, 0.22, 0xE6DFCB);
    for j in 0..4 {
        c.plate(
            p,
            -0.855,
            1.414 + j as f32 * 0.013,
            z - 0.036,
            0.072,
            0.006,
            0x707477,
        );
    }
    c.plate(p, -0.851, 1.30, z - 0.036, 0.042, 0.032, 0x94988F);
    c.plate(p, -0.12, 2.283, z - 0.02, 0.48, 0.15, 0xB1B4AD);
    for j in 0..5 {
        c.plate(
            p,
            -0.101,
            2.3 + j as f32 * 0.024,
            z - 0.025,
            0.442,
            0.009,
            0x6B7377,
        );
    }
}

fn door(p: &mut Painting, c: Camera, z: f32, angle: f32) {
    let (sn, cs) = angle.sin_cos();
    let w = RIGHT - LEFT;
    let q = |x: f32, y: f32, out: f32| [LEFT + x * cs + sn * out, y, z + x * sn - cs * out];
    let slab = |p: &mut Painting, x, y, r, h, d, ink| {
        c.polygon(p, [q(x, y, d), q(r, y, d), q(r, h, d), q(x, h, d)], ink)
    };
    slab(p, 0., 0.014, w, HEAD - 0.01, 0., 0xA56D46);
    for j in 0..21 {
        let x = j as f32 * w / 21.;
        let u = hash(j, 8);
        c.translucent(
            p,
            [
                q(x, 0.02, 0.),
                q(x + 0.031, 0.02, 0.),
                q(x + 0.031, HEAD - 0.02, 0.),
                q(x, HEAD - 0.02, 0.),
            ],
            0xE4AA6D,
            0.07 + 0.12 * u,
        );
    }
    c.polygon(
        p,
        [
            q(w, 0.014, 0.),
            q(w, HEAD, 0.),
            q(w, HEAD, -0.044),
            q(w, 0.014, -0.044),
        ],
        0x664335,
    );
    slab(p, 0.009, 0.017, w - 0.008, 0.118, 0.003, 0x716E66);
    slab(p, 0.04, 1.955, 0.312, 2.033, 0.023, 0x525356);
    c.line(
        p,
        q(0.24, 2.005, 0.043),
        q(0.39, 2.055, 0.072),
        0.011,
        0x8A8980,
    );
    c.line(
        p,
        q(0.39, 2.055, 0.072),
        [LEFT + 0.105, 2.088, z - 0.046],
        0.011,
        0x545457,
    );
    slab(p, w - 0.122, 0.878, w - 0.047, 1.166, 0.018, 0x43484C);
    slab(p, w - 0.112, 0.89, w - 0.056, 1.081, 0.023, 0xA8A69B);
    slab(p, w - 0.105, 1.113, w - 0.064, 1.127, 0.024, 0xBBC598);
    c.line(
        p,
        q(w - 0.084, 1.018, 0.02),
        q(w - 0.084, 1.018, 0.087),
        0.02,
        0x434750,
    );
    c.line(
        p,
        q(w - 0.084, 1.018, 0.087),
        q(w - 0.216, 1.018, 0.087),
        0.017,
        0xCFD2CC,
    );
    c.line(
        p,
        q(w / 2., 1.538, 0.006),
        q(w / 2., 1.541, 0.006),
        0.018,
        0x463930,
    );
}

// The low frame leaves just enough room for the student's moving boxes.
fn bed(p: &mut Painting, c: Camera, s: f32, alt: bool, sun: f32) {
    let a = s + 0.87;
    let b = s + 2.94;
    solid(
        p,
        c,
        [1.15, 0.835, s + 0.565],
        [WALL, 0.87, s + 2.475],
        [0x999B98, 0xB9BDBA, 0xF5F5E9],
    );
    solid(
        p,
        c,
        [1.163, 2.306, s + 0.57],
        [WALL, 2.39, s + 2.47],
        [0x96948C, 0xCBC7B8, 0xE2DFD1],
    );
    c.floor(p, [BED - 0.034, a - 0.02, 1.21, b], 0.001, 0x45434A);
    let wood = [0x9F633F, 0xAD7951, 0xD6A472];
    for z in [b - 0.055, a] {
        solid(
            p,
            c,
            [BED, 0., z],
            [1.193, if z == a { 0.411 } else { 0.783 }, z + 0.048],
            wood,
        );
    }
    for i in 0..2 {
        let z = a + 0.11 + 0.59 * i as f32;
        solid(
            p,
            c,
            [BED + 0.055, 0.012, z],
            [1.16, 0.246, z + 0.55],
            [0x6E5547, 0x826D5A, 0x9F825C],
        );
        solid(
            p,
            c,
            [BED + 0.048, 0.221, z],
            [1.16, 0.269, z + 0.556],
            [0x8B7051, 0x9D835F, 0xB79F7D],
        );
        c.polygon(
            p,
            [
                [0.349, 0.134, z + 0.19],
                [0.349, 0.134, z + 0.328],
                [0.349, 0.171, z + 0.328],
                [0.349, 0.171, z + 0.19],
            ],
            0x493F39,
        );
    }
    solid(p, c, [BED, 0.29, a], [1.194, 0.407, b - 0.055], wood);
    solid(
        p,
        c,
        [BED, 0.407, a],
        [1.187, 0.556, b - 0.055],
        [0xACAEB3, 0xA8A9AE, 0xE3E2DB],
    );
    let (blue, fold, edge) = if alt {
        (0x40788B, 0x376779, 0x275061)
    } else {
        (0x436AA2, 0x345889, 0x213F68)
    };
    let shift = if alt { 0.069 } else { 0. };
    let pillow = |x, y, d| [x + shift, y, s + d];
    c.polygon(
        p,
        [
            pillow(0.367, 0.56, 2.79),
            pillow(0.981, 0.56, 2.88),
            pillow(1.079, 0.56, 2.474),
            pillow(0.42, 0.56, 2.381),
        ],
        0x8B909B,
    );
    c.polygon(
        p,
        [
            pillow(0.378, 0.591, 2.83),
            pillow(0.432, 0.681, 2.82),
            pillow(0.993, 0.668, 2.862),
            pillow(1.067, 0.599, 2.50),
            pillow(1.007, 0.56, 2.453),
            pillow(0.434, 0.56, 2.392),
            pillow(0.383, 0.594, 2.46),
        ],
        0xC0C5CC,
    );
    c.polygon(
        p,
        [
            pillow(0.378, 0.591, 2.83),
            pillow(0.428, 0.709, 2.797),
            pillow(0.56, 0.692, 2.808),
            pillow(0.989, 0.681, 2.858),
            pillow(1.058, 0.626, 2.468),
            pillow(0.924, 0.649, 2.479),
            pillow(0.486, 0.633, 2.439),
            pillow(0.383, 0.594, 2.46),
        ],
        0xF5F2E7,
    );
    c.polygon(
        p,
        [
            pillow(0.437, 0.707, 2.789),
            pillow(0.642, 0.67, 2.63),
            pillow(0.515, 0.696, 2.784),
        ],
        0xDBDAD4,
    );

    // Duvet draped over the rail, folded back short of the pillow.
    let hem = |x: f32| s + 2.38 - shift + 0.076 * (9. * x).sin() + 0.134 * (x - 0.6);
    let near = a - 0.035;
    let top = 0.586;
    let side = |v: f32, h: f32| [0.28, h, near + v * (hem(0.28) - near)];
    let bottom = |v: f32| side(v, 0.329 + 0.038 * (14. * v).cos() + 0.08 * v);
    c.polygon(
        p,
        [
            side(0., top),
            side(1., top),
            bottom(1.),
            bottom(0.87),
            bottom(0.67),
            bottom(0.46),
            bottom(0.22),
            bottom(0.09),
            bottom(0.),
        ],
        edge,
    );
    for v in [0.125, 0.167, 0.916] {
        c.line(p, bottom(v), side(v, top), 0.006, 0x7794A9);
    }
    // Shade the fabric continuously in bed coordinates. An antialiased
    // polygon per patch would leave hairline cracks between neighbours.
    let cols = p.cols;
    let rows = p.pixels.len() / cols;
    let row0 = (c.point([1.185, top, s + 2.55])[1] * rows as f32).max(0.) as usize;
    for (row, line) in p
        .pixels
        .chunks_exact_mut(cols)
        .enumerate()
        .skip(row0.saturating_sub(4))
    {
        let v = (row as f32 + 0.5) / rows as f32;
        for (i, pixel) in line.iter_mut().enumerate().skip(cols / 3) {
            let Some(([x, _, z], _)) = c.plane([(i as f32 + 0.5) / cols as f32, v], 1, top) else {
                continue;
            };
            if !(0.28..=1.185).contains(&x) || z < near || z > s + 2.55 {
                continue;
            }
            let end = hem(x);
            if z > end {
                continue;
            }
            let d = z - s;
            let turn = end - z;
            let ridge = (d * 13. + x * 9.).sin() * 0.5 + (x * 19. - d * 3.).sin() * 0.35;
            let mut cloth = mix(
                tint(blue),
                tint(fold),
                0.27 + 0.26 * ridge + 0.44 * smooth(0.13, 0.119, turn),
            );
            let stripe = (turn - 0.118)
                .abs()
                .min((d - 1.026).abs())
                .min((d - 1.09).abs());
            cloth = mix(cloth, tint(0xB6CFDE), 0.8 * smooth(0.011, 0.003, stripe));
            cloth = mix(
                cloth,
                tint(edge),
                0.44 * smooth(0.025, 0., (turn - 0.14).abs()),
            );
            *pixel = mix(
                cloth,
                tint(0xB6DCFF),
                0.233 * sun * daylight(x, top, d, alt),
            );
        }
    }
    c.plate(p, 0.28, 0.31, a - 0.035, 0.907, top - 0.31, fold);
}

// Project the rims, so cups on the desk foreshorten with the camera.
fn vessel(
    p: &mut Painting,
    c: Camera,
    at: Vec3,
    radii: [f32; 2],
    height: f32,
    ink: u32,
    inside: u32,
) {
    let [x, y, z] = at;
    let circle = |r: f32, h: f32| -> [Vec3; 16] {
        std::array::from_fn(|i| {
            let (sn, cs) = (std::f32::consts::TAU * i as f32 / 16.).sin_cos();
            [x + r * cs, y + h, z + r * sn]
        })
    };
    let bottom = circle(radii[0], 0.);
    let top = circle(radii[1], height);
    c.polygon(p, circle(radii[1] + 0.007, 0.), 0x80614D);
    for i in 0..16 {
        let j = (i + 1) % 16;
        c.polygon(p, [bottom[i], bottom[j], top[j], top[i]], ink);
    }
    c.polygon(p, top, 0xE8E6D7);
    c.polygon(p, circle(radii[1] * 0.855, height), inside);
}

fn desk(p: &mut Painting, c: Camera, s: f32, alt: bool) {
    let a = s + 1.39;
    let b = s + 2.823;
    let wood = [0xAF7854, 0x966449, 0xCF9C71];
    let tube = 0x34383F;
    // Unframed studies pinned to the side wall.
    for (i, (z, y)) in [(2.42, 1.22), (2.09, 1.36), (1.72, 1.18)]
        .into_iter()
        .enumerate()
    {
        if alt && i == 1 {
            continue;
        }
        let sheet = |u: f32, v: f32| [-1.209, y + v + 0.05 * u, s + z + u - 0.05 * v];
        c.polygon(
            p,
            [
                sheet(0., 0.),
                sheet(0., 0.392),
                sheet(0.277, 0.392),
                sheet(0.277, 0.),
            ],
            0xEDEBDF,
        );
        c.polygon(
            p,
            [
                sheet(0.094, 0.368),
                sheet(0.104, 0.424),
                sheet(0.174, 0.421),
                sheet(0.17, 0.366),
            ],
            0xA7977A,
        );
        for j in 0..6 {
            let v = 0.075 + 0.038 * j as f32;
            c.line(
                p,
                sheet(0.04, v),
                sheet(0.08 + 0.147 * hash(j, i as i32), v),
                0.004,
                0x7E8287,
            );
        }
        c.line(p, sheet(0.047, 0.303), sheet(0.169, 0.303), 0.011, 0x535A6C);
    }
    c.floor(p, [-1.21, a - 0.05, -0.558, b], 0.001, 0x524B49);
    solid(p, c, [-1.194, 0.01, b - 0.059], [-0.625, 0.721, b], wood);
    solid(
        p,
        c,
        [-1.19, 0.017, a + 0.02],
        [-0.642, 0.725, a + 0.401],
        wood,
    );
    for j in 0..3 {
        let y = 0.061 + 0.218 * j as f32;
        solid(
            p,
            c,
            [-0.648, y, a + 0.026],
            [-0.622, y + 0.205, a + 0.394],
            wood,
        );
        c.line(
            p,
            [-0.61, y + 0.16, a + 0.157],
            [-0.61, y + 0.16, a + 0.274],
            0.011,
            tube,
        );
    }
    solid(p, c, [-1.20, 0.707, a], [-0.602, 0.756, b], wood);
    if alt {
        next_tenant(p, c, s);
    } else {
        first_tenant(p, c, s);
    }
    // A chair tucked in under the desk, with a bent steel frame.
    let z = s + if alt { 2.21 } else { 2.118 };
    let x = if alt { -0.315 } else { -0.354 };
    for d in [0.185, -0.185] {
        for u in [x - 0.337, x] {
            c.line(
                p,
                [u + 0.013, 0.02, z + d * 1.12],
                [u, 0.44, z + d],
                0.015,
                tube,
            );
        }
    }
    solid(
        p,
        c,
        [x - 0.404, 0.416, z - 0.214],
        [x + 0.028, 0.459, z + 0.214],
        [tube, 0x434851, 0x48515E],
    );
    for d in [0.187, -0.187] {
        c.line(p, [x, 0.432, z + d], [x + 0.045, 0.862, z + d], 0.013, tube);
    }
    solid(
        p,
        c,
        [x - 0.008, 0.686, z - 0.217],
        [x + 0.05, 0.903, z + 0.217],
        [tube, 0x414953, 0x535966],
    );
}

pub(super) fn walk(p: &mut Painting, t: f32) {
    let cycle = t.rem_euclid(PASSAGE * 2.);
    let second = cycle >= PASSAGE;
    let (c, angle) = viewpoint(cycle.rem_euclid(PASSAGE), second);
    // One slow change in cloud cover across the full two-room loop.
    let theta = std::f32::consts::TAU * cycle / (2. * PASSAGE);
    let sun = 0.77 + 0.17 * (theta + 0.53).cos() + 0.066 * (2. * theta - 0.68).sin();
    surfaces(p, c, second, sun);
    // Back to front. The farther room is visible only through the opening.
    for i in (0..=1).rev() {
        let s = i as f32 * LENGTH;
        let end = s + LENGTH;
        let alt = second ^ (i == 1);
        door(p, c, end, if i == 0 { angle } else { 0. });
        if end > c.eye[2] + 0.055 {
            end_wall(p, c, end, alt);
        }
        if c.eye[2] < end {
            bed(p, c, s, alt, sun);
            desk(p, c, s, alt);
        }
    }
}

fn first_tenant(p: &mut Painting, c: Camera, s: f32) {
    let b = s + 2.823;
    // Stacked sketchbooks, a fork left in a bowl, a mug and loose caps.
    for (i, ink) in [0x273446, 0x9E5142, 0x425D5B].into_iter().enumerate() {
        let y = 0.756 + i as f32 * 0.049;
        let z = b - 0.296 + 0.015 * (i as f32).sin();
        solid(
            p,
            c,
            [-1.149, y, z],
            [-0.798, y + 0.046, b - 0.055],
            [ink, ink, ink],
        );
        c.plate(p, -1.147, y + 0.006, z - 0.001, 0.325, 0.032, 0xE3DAC6);
    }
    let bowl = 2.403;
    vessel(
        p,
        c,
        [-0.833, 0.756, s + bowl],
        [0.051, 0.102],
        0.085,
        0xDBDFD7,
        0x9F8163,
    );
    c.line(
        p,
        [-0.849, 0.835, s + bowl],
        [-0.968, 0.96, s + bowl + 0.03],
        0.009,
        0xE6E5DC,
    );
    let z = s + 2.144;
    c.floor(p, [-1.124, z - 0.177, -0.828, z + 0.069], 0.757, 0xD6D1BE);
    c.polygon(
        p,
        [
            [-1.117, 0.76, z - 0.134],
            [-1.089, 0.76, z + 0.082],
            [-0.793, 0.76, z + 0.036],
            [-0.821, 0.76, z - 0.171],
        ],
        0xF5F0DE,
    );
    for i in 0..6 {
        let x = -1.047 + i as f32 * 0.031;
        c.line(
            p,
            [x, 0.762, z - 0.111],
            [x + 0.021, 0.762, z + 0.024],
            0.003,
            0x9C9C97,
        );
    }
    c.line(
        p,
        [-0.758, 0.766, z - 0.127],
        [-0.81, 0.766, z + 0.048],
        0.006,
        0x283C5D,
    );
    for i in 0..9 {
        let x = -0.88 + hash(i, 8) * 0.209;
        let z = s + 1.5 + hash(i, 6) * 0.386;
        let ink = if i % 3 == 0 { 0x799575 } else { 0x327DBD };
        vessel(p, c, [x, 0.756, z], [0.016, 0.016], 0.012, ink, ink);
    }
    let z = s + 1.806;
    for (u, v, r, t) in [
        (0.037, 0.081, 0.076, 0.073),
        (0.076, 0.073, 0.074, 0.035),
        (0.074, 0.035, 0.038, 0.029),
    ] {
        c.line(
            p,
            [-1.021 + u, 0.756 + v, z],
            [-1.021 + r, 0.756 + t, z],
            0.008,
            0x385665,
        );
    }
    vessel(
        p,
        c,
        [-1.021, 0.756, z],
        [0.042, 0.048],
        0.107,
        0x385665,
        0x302728,
    );
    let z = s + 1.517;
    vessel(
        p,
        c,
        [-1.084, 0.756, z],
        [0.038, 0.038],
        0.174,
        0xA3C6CC,
        0xA3C6CC,
    );
    vessel(
        p,
        c,
        [-1.084, 0.93, z],
        [0.038, 0.015],
        0.033,
        0xBFD5D5,
        0xC0DCDE,
    );
    vessel(
        p,
        c,
        [-1.084, 0.963, z],
        [0.015, 0.015],
        0.022,
        0x3676BB,
        0x3676BB,
    );
    c.line(
        p,
        [-1.08, 0.821, z - 0.036],
        [-1.08, 0.873, z - 0.036],
        0.036,
        0x528DAD,
    );
}

// Every mark on the ticket, down to the perforation, uses the same
// tabletop basis so the stub and the printed face stay together.
fn next_tenant(p: &mut Painting, c: Camera, s: f32) {
    let q = |x: f32, z: f32| {
        [
            -1.004 + 0.964 * x + 0.266 * z,
            0.758,
            s + 2.037 - 0.266 * x + 0.964 * z,
        ]
    };
    let rect =
        |p: &mut Painting, x, z, r, b, ink| c.polygon(p, [q(x, z), q(r, z), q(r, b), q(x, b)], ink);
    rect(p, 0.003, -0.005, 0.226, 0.099, 0x865841);
    rect(p, 0., 0., 0.224, 0.102, 0xFFF4D8);
    rect(p, 0., 0.081, 0.224, 0.102, 0xBB3B32);
    rect(p, 0., 0.002, 0.224, 0.012, 0x263953);
    rect(p, 0.01, 0.085, 0.086, 0.096, 0xFFF8DE);
    for x in [0.014, 0.098] {
        rect(p, x, 0.05, x + 0.054, 0.067, 0x263953);
        rect(p, x, 0.029, x + 0.031, 0.037, 0x987861);
    }
    c.line(p, q(0.074, 0.058), q(0.09, 0.058), 0.002, 0x2F4555);
    c.polygon(
        p,
        [q(0.093, 0.058), q(0.085, 0.065), q(0.085, 0.051)],
        0x2F4555,
    );
    for i in 0..7 {
        let v = i as f32 * 0.015;
        rect(p, 0.164, v, 0.168, v + 0.008, 0x8B817A);
        let x = 0.174 + i as f32 * 0.0065;
        rect(p, x, 0.025, x + 0.002 + 0.002 * hash(i, 8), 0.067, 0x273446);
    }

    // A foil strip with three empty blisters and loose scored tablets.
    let foil = |u: f32, v: f32| {
        [
            -0.865 + 0.94 * u - 0.34 * v,
            0.758,
            s + 1.719 + 0.34 * u + 0.94 * v,
        ]
    };
    c.polygon(
        p,
        [
            foil(0., 0.),
            foil(0.141, 0.),
            foil(0.141, 0.078),
            foil(0., 0.078),
        ],
        0x727D8A,
    );
    c.polygon(
        p,
        [
            foil(0.003, 0.005),
            foil(0.138, 0.005),
            foil(0.138, 0.077),
            foil(0.003, 0.077),
        ],
        0xB6CFD6,
    );
    for i in 0..4 {
        for j in 0..2 {
            let at = foil(0.021 + 0.033 * i as f32, 0.022 + 0.032 * j as f32);
            let ink = if matches!((i, j), (0, 0) | (1, 1) | (3, 1)) {
                0x53616F
            } else {
                0xFFFAE9
            };
            vessel(p, c, at, [0.012, 0.011], 0.005, 0x7B8F9F, ink);
        }
    }
    for (x, z) in [(-0.704, 1.691), (-0.776, 1.645), (-0.756, 1.683)] {
        vessel(
            p,
            c,
            [x, 0.756, s + z],
            [0.012, 0.012],
            0.006,
            0xD6CEBD,
            0xFFFFF8,
        );
        c.line(
            p,
            [x - 0.007, 0.763, s + z - 0.004],
            [x + 0.007, 0.763, s + z + 0.004],
            0.0015,
            0xABA9A3,
        );
    }
    // Wood, graphite, lacquer, ferrule, eraser.
    let pencil = |t: f32| [-0.653 - 0.077 * t, 0.762, s + 1.911 + 0.193 * t];
    c.line(p, pencil(0.), pencil(1.), 0.008, 0x82563B);
    c.line(p, pencil(0.09), pencil(0.864), 0.006, 0xF5AE22);
    c.line(p, pencil(0.86), pencil(0.923), 0.007, 0x495663);
    c.line(p, pencil(0.925), pencil(1.), 0.006, 0xDA686B);
    c.line(p, pencil(0.034), pencil(0.087), 0.0045, 0xFFE0A1);
    c.line(p, pencil(-0.014), pencil(0.027), 0.0028, 0x252A3B);
}
