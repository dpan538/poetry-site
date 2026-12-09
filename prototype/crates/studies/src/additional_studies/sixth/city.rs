use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::Painting;
use super::camera::{Camera, mix3};

const FRONT: f32 = 26.10;
const DOOR: f32 = 2.85;
const SILL: f32 = 39.36;

const SETTLED: f32 = 0.94;

fn overlook(t: f32) -> Camera {
    // At roughly 3.2 m per storey, the opening is 40 m above the sidewalk.
    let forward = smooth(0.0, SETTLED, t);
    let tilt = smooth(0.14, SETTLED, t);
    Camera::new(
        mix3([0.025, 40.64, -1.32], [0.082, 40.34, 0.13], forward),
        mix3([0.035, 36.82, 7.50], [-1.28, 0., 22.56], tilt),
        1.14 + 0.66 * tilt,
    )
}

fn building(p: &mut Painting, c: Camera, x: f32, w: f32, h: f32, ink: u32) {
    c.plate(p, x, 0., FRONT, w, h, ink);
    c.floor(p, [x, FRONT, x + w, FRONT + 8.8], h, 0x262233);
    c.line(p, [x, h, FRONT], [x + w, h, FRONT], 0.13, 0x766A81);
    c.line(
        p,
        [x + 0.12, h + 0.12, FRONT + 1.3],
        [x + w - 0.17, h + 0.12, FRONT + 1.3],
        0.093,
        0x686176,
    );
    // Masonry above continuous retail bays. Each upper storey has its
    // own lintels, recessed sash windows, sill and cornice shadow.
    let bays = (w / 2.26).round() as i32;
    let pitch = w / bays as f32;
    for row in 0..6 {
        let y = 4.23 + row as f32 * 3.13;
        if y + 1.93 > h {
            break;
        }
        c.plate(p, x, y - 0.64, FRONT - 0.014, w, 0.13, 0x342634);
        c.plate(p, x, y - 0.51, FRONT - 0.017, w, 0.09, 0x9E736A);
        for col in 0..bays {
            let at = x + (col as f32 + 0.5) * pitch - 0.62;
            let seed = col + x as i32;
            let light = hash(seed, row + 38);
            let hue = if light > 0.71 {
                0xFFBB76
            } else if light > 0.53 {
                0xB67C69
            } else if light > 0.29 {
                0x405876
            } else {
                0x222536
            };
            c.plate(p, at - 0.105, y - 0.06, FRONT - 0.031, 1.43, 1.99, 0x281E2E);
            c.plate(p, at, y, FRONT - 0.05, 1.22, 1.81, hue);
            c.plate(
                p,
                at,
                y + 1.71 - 0.68 * hash(seed, row + 7),
                FRONT - 0.055,
                1.22,
                0.125,
                0x735563,
            );
            for u in [0., 0.605, 1.22] {
                c.plate(p, at + u - 0.035, y, FRONT - 0.068, 0.07, 1.82, 0x282837);
            }
            c.plate(p, at, y + 0.83, FRONT - 0.079, 1.22, 0.094, 0x2D2938);
            c.plate(p, at - 0.15, y + 1.92, FRONT - 0.09, 1.52, 0.17, 0x8B6B6A);
            c.floor(p, [at - 0.15, FRONT - 0.28, at + 1.37, FRONT], y, 0xAC897C);
            if light > 0.71 {
                let k = c.scale([at, y, FRONT]);
                p.glow(
                    c.point([at + 0.64, y + 0.96, FRONT]),
                    [k * 0.88, k * 1.07],
                    0xFFC17A,
                    0.29,
                );
            }
        }
    }
    for u in [x + 0.12, x + w - 0.16] {
        c.plate(p, u, 0., FRONT - 0.10, 0.16, h, 0x39293A);
        c.line(
            p,
            [u, 0., FRONT - 0.11],
            [u, h, FRONT - 0.11],
            0.042,
            0x90757A,
        );
    }
}

fn skyline(p: &mut Painting, c: Camera) {
    for layer in (0..3).rev() {
        let z = 100. + layer as f32 * 49.;
        for i in 0..15 {
            let x = (i as f32 - 7.) * 12.7 + 7.5 * hash(i, layer + 43);
            let w = 7.6 + 7.0 * hash(i, layer + 50);
            let h = 19.5 + 29.7 * hash(i, layer + 58);
            let ink = [0x161B2B, 0x20273A, 0x293144][layer as usize];
            c.plate(p, x, 0., z, w, h, ink);
            c.line(p, [x, h, z], [x + w, h, z], 0.09, 0x686078);
            for row in 0..(h / 3.2).floor() as i32 {
                for col in 0..5 {
                    if hash(i * 5 + col, row + layer * 39) < 0.38 {
                        continue;
                    }
                    let at = x + 0.81 + w / 5.5 * col as f32;
                    let y = 1.44 + 3.13 * row as f32;
                    c.plate(
                        p,
                        at,
                        y,
                        z - 0.11,
                        0.55,
                        0.84,
                        [0xA98C79, 0x8B8D95, 0xBD9B7D, 0x77798C][(row + col + layer) as usize % 4],
                    );
                }
            }
        }
    }
}

pub(super) fn pavement(p: &mut Painting) {
    street_background(p, overlook(SETTLED), false)
}

fn street_background(p: &mut Painting, c: Camera, far: bool) {
    p.wash(|uv, _| {
        let Some(([x, _, z], _)) = c.plane(uv, 1, 0.) else {
            return tint(0x373447);
        };
        let asphalt = (15.39..21.32).contains(&z);
        let wet = noise(x * 0.55, z * 0.54) * 0.43 + noise(x * 3.1, z * 1.7) * 0.17;
        let bar =
            (1. - smooth(
                0.7,
                11.0,
                ((x - DOOR).powi(2) + (z - 23.7).powi(2) * 2.1).sqrt(),
            )) * 0.88;
        let cool =
            (1. - smooth(
                1.,
                16.,
                ((x + 10.5).powi(2) + (z - 16.5).powi(2) * 2.4).sqrt(),
            )) * 0.76;
        if asphalt {
            let worn = mix(tint(0x171C2C), tint(0x504766), wet + cool * 0.32);
            mix(worn, tint(0xBD6E7D), bar * (0.39 + 0.28 * wet))
        } else {
            let seams = smooth(
                0.012,
                0.041,
                (x * 0.83 + (z * 0.73).floor() * 0.5).rem_euclid(1.),
            ) * smooth(0.012, 0.05, (z * 0.73).rem_euclid(1.));
            let base = mix(
                tint(0x373650),
                tint(0x695D73),
                seams * (0.33 + wet * 0.25) + cool * 0.14,
            );
            mix(base, tint(0xFFE0BD), bar * (0.29 + wet * 0.12))
        }
    });
    if far {
        p.rect([0., 0., 1., 0.35], 0x101324);
        skyline(p, c);
    }
    for z in [15.32, 21.32] {
        c.floor(p, [-54., z, 52., z + 0.25], 0.05, 0xA5858D);
        c.line(
            p,
            [-54., 0.04, z + 0.25],
            [53., 0.04, z + 0.25],
            0.053,
            0x465573,
        );
    }
    for i in -12..12 {
        let x = i as f32 * 6.2;
        c.floor(p, [x, 18.38, x + 2.7, 18.52], 0.019, 0xD5AE69);
    }
    for i in 0..7 {
        let z = 15.75 + i as f32 * 0.80;
        c.floor(p, [-14.5, z, -11.65, z + 0.39], 0.023, 0x9EA1AA);
    }
    for (x, z) in [(-16.1, 16.98), (-10.22, 19.91)] {
        c.floor(p, [x, z - 1.21, x + 0.22, z + 1.21], 0.024, 0xA9A1A7);
    }

    for (x, w, h, ink) in [
        (-43., 24., 16.8, 0x44364D),
        (-19., 10.4, 19.5, 0x6B3C42),
        (-8.6, 7.9, 17.1, 0x453544),
        (-0.7, 10.6, 20.8, 0x653F47),
        (9.9, 8.5, 17.4, 0x473745),
        (18.4, 23., 19.4, 0x544658),
    ] {
        building(p, c, x, w, h, ink);
    }
    // Deep steel-framed shop windows, transoms and recessed entrances
    // belong to the ground storey rather than floating over the street.
    for (x, w, ink, trim) in [
        (-23., 4., 0x497D8B, 0x2E3541),
        (-18.7, 9.82, 0x65B4AE, 0x1C4346),
        (-8.35, 7.4, 0xB25971, 0x47263E),
        (-0.4, 10.0, 0xDC8456, 0x372039),
        (10.16, 7.99, 0x9162AD, 0x2F293D),
        (18.63, 6.1, 0x8097A7, 0x2E384C),
    ] {
        c.plate(p, x, 0., FRONT - 0.105, w, 3.54, trim);
        let count = (w / 1.26).round() as i32;
        let width = (w - 0.40) / count as f32;
        for i in 0..count {
            let a = x + 0.21 + width * i as f32;
            if (a + width * 0.5 - DOOR).abs() < 1.0 {
                continue;
            }
            let base = if i == 1 && x < -1. { 0.06 } else { 0.51 };
            c.plate(p, a, base, FRONT - 0.12, width - 0.12, 2.29 - base, ink);
            c.plate(p, a, 2.4, FRONT - 0.13, width - 0.12, 0.48, ink);
            c.plate(p, a + 0.08, base, FRONT - 0.14, width - 0.31, 1.04, trim);
            for j in 0..4 {
                let h = 0.12 + 0.29 * hash(j + i * 4, x as i32);
                c.plate(
                    p,
                    a + 0.12 + 0.2 * j as f32,
                    base + 1.04,
                    FRONT - 0.146,
                    0.12,
                    h,
                    0x493148,
                );
            }
            c.line(
                p,
                [a, 2.29, FRONT - 0.15],
                [a + width - 0.12, 2.29, FRONT - 0.15],
                0.044,
                0xF5C589,
            );
        }
        c.floor(p, [x, FRONT - 0.43, x + w, FRONT], 3.54, 0x876974);
        c.plate(p, x, 3.26, FRONT - 0.43, w, 0.27, 0x342836);
        c.line(
            p,
            [x, 3.48, FRONT - 0.45],
            [x + w, 3.48, FRONT - 0.45],
            0.037,
            0xBF937F,
        );
    }
    for (x, ink) in [
        (-16.1, 0x70D5CA),
        (-1.87, 0xD79BFC),
        (14.6, 0xED6FAD),
        (21.89, 0x73C9F0),
    ] {
        c.plate(p, x, 2.52, FRONT - 0.091, 1.70, 0.25, 0x454052);
        c.line(
            p,
            [x + 0.10, 2.67, FRONT - 0.102],
            [x + 1.56, 2.67, FRONT - 0.102],
            0.045,
            ink,
        );
        let at = c.point([x + 0.89, 0.02, 23.60]);
        let s = c.scale([x, 0.02, 23.65]);
        p.glow(at, [3.55 * s / 1.7, 4.24 * s], ink, 0.34);
    }
    street_furniture(p, c);
    terrace(p, c);
    // The amber awning belongs to the lower storey, below the roof.
    c.plate(p, DOOR - 1.10, 0., FRONT - 0.084, 2.20, 2.57, 0xCCA17D);
    c.plate(p, DOOR - 0.88, 0.065, FRONT - 0.094, 1.76, 2.34, 0xFFE2A0);
    c.plate(p, DOOR + 0.35, 0.08, FRONT - 0.11, 0.52, 2.29, 0x965E66);
    c.line(
        p,
        [DOOR + 0.37, 0.09, FRONT - 0.13],
        [DOOR + 0.37, 2.38, FRONT - 0.13],
        0.048,
        0xDB986C,
    );
    // Reflected shop light stays on the pavement, below passing people.
    for (x, color) in [
        (-11.6, 0x24D8EC),
        (-1.9, 0xE86097),
        (DOOR, 0xF89760),
        (14.6, 0x905FEA),
    ] {
        let s = c.scale([x, 0., 23.9]);
        p.glow(c.point([x, 0., 23.9]), [1.94 * s, 2.7 * s], color, 0.57);
    }
    c.translucent(
        p,
        [
            [DOOR - 0.84, 0.032, FRONT - 0.10],
            [DOOR + 0.57, 0.032, FRONT - 0.10],
            [DOOR + 2.12, 0.032, 21.52],
            [DOOR - 1.38, 0.032, 21.52],
        ],
        0xEAB382,
        0.43,
    );
    for x in [-12.62, -0.58, 12.95, 23.20] {
        let q = [x, 3.55, 21.88];
        let k = c.scale(q);
        p.glow(
            c.point([x, 0.054, 21.72]),
            [1.80 * k / 1.7, 2.32 * k],
            0xE3AF87,
            0.48,
        );
        c.line(p, [x, 0.05, 22.0], [x, 3.55, 22.0], 0.041, 0x586377);
        c.line(p, [x, 3.55, 22.0], [x, 3.55, 21.54], 0.081, 0x788281);
        p.oval(c.point(q), [0.14 * k, 0.18 * k], 0xFFE4AA);
    }
}

// Different shopfronts share the same facade. The valances project
// over the sidewalk, in front of customers walking into the shops.
fn marquees(p: &mut Painting, c: Camera, t: f32) {
    for (x, w, n, colors) in [
        (-15.4, 6.8, 15, [0x247985, 0xA9E3D0]),
        (12.40, 5.75, 9, [0x532F65, 0xA75A90]),
    ] {
        let q = |u: f32, v: f32| [x + w * u, 3.54 - 0.8 * v, FRONT - 0.07 - 1.42 * v];
        for i in 0..n {
            let l = i as f32 / n as f32;
            let r = (i + 1) as f32 / n as f32;
            let ink = colors[i % 2];
            c.polygon(p, [q(l, 0.), q(r, 0.), q(r, 1.), q(l, 1.)], ink);
            let mut end = q((l + r) * 0.5, 1.);
            end[1] -= 0.28;
            c.polygon(p, [q(l, 1.), q(r, 1.), end], ink);
        }
        c.line(p, q(0., 0.), q(1., 0.), 0.05, 0x4F3A50);
    }
    // A flat entry canopy, viewed from above. Its underside casts light
    // onto the sidewalk. No upright lettering faces the overhead camera.
    let lip = FRONT - 1.89;
    let x = DOOR - 1.59;
    let r = DOOR + 1.59;
    c.plate(p, x, 2.60, lip, r - x, 0.25, 0x5D243D);
    c.floor(p, [x, lip, r, FRONT - 0.07], 2.85, 0x64213C);
    for j in 0..9 {
        let a = x + j as f32 * 0.394;
        c.line(p, [a, 2.856, lip], [a, 2.856, FRONT - 0.12], 0.03, 0x943452);
    }
    for z in [lip, lip + 0.14] {
        c.line(p, [x, 2.888, z], [r, 2.888, z], 0.039, 0xFF797B);
    }
    for a in [x, r] {
        c.line(p, [a, 2.89, lip], [a, 2.89, FRONT - 0.12], 0.034, 0xFF8264);
    }
    let k = c.scale([DOOR, 2.8, lip]);
    for j in 0..10 {
        let at = c.point([x + 0.12 + 0.327 * j as f32, 2.66, lip - 0.018]);
        p.glow(
            at,
            [0.19 * k, 0.28 * k],
            0xFF9D57,
            0.58 + 0.05 * (t * 2.7).sin(),
        );
        p.oval(at, [0.039 * k, 0.068 * k], 0xFFE6A0);
    }
}

fn street_furniture(p: &mut Painting, c: Camera) {
    // Stair flights run between landings on adjacent floors.
    for (x, w) in [(-16.5, 4.9), (-7.3, 4.64), (4.37, 4.79), (12.47, 4.44)] {
        for floor in (0..4).rev() {
            let y = 3.96 + floor as f32 * 3.13;
            let z = FRONT - 1.04;
            c.floor(p, [x, z, x + w, FRONT], y, 0x292231);
            for i in 0..=(w / 0.255) as i32 {
                let a = x + i as f32 * 0.255;
                c.line(p, [a, y, z], [a, y, FRONT], 0.019, 0x725D69);
                c.line(p, [a, y, z], [a, y + 0.93, z], 0.035, 0x161927);
            }
            for h in [y, y + 0.93] {
                c.line(p, [x, h, z], [x + w, h, z], 0.055, 0x141826);
            }
            let step = |u: f32, h: f32| [x + 0.36 + (w - 0.78) * u, y + u * 3.13 + h, z - 0.06];
            for i in 0..15 {
                let a = step(i as f32 / 15., 0.);
                c.line(p, a, [a[0], a[1], a[2] + 0.66], 0.051, 0x171C2A);
            }
            for h in [0., 0.84] {
                c.line(p, step(0., h), step(1., h), 0.048, 0x1A1825);
            }
            c.line(p, step(0., 0.91), step(1., 0.91), 0.021, 0xBE8470);
        }
    }
    for (x, z) in [(-6.07, 17.1), (8.44, 18.05)] {
        let k = c.scale([x, 0., z]);
        for (r, ink) in [(0.51, 0x61576B), (0.46, 0x252A3F), (0.37, 0x494054)] {
            p.oval(c.point([x, 0.026, z]), [r * k / 1.7, r * k * 0.9], ink);
        }
        for j in -2..=2 {
            let b = z + j as f32 * 0.108;
            c.line(p, [x - 0.24, 0.03, b], [x + 0.24, 0.03, b], 0.026, 0x212338);
        }
    }
    for (x, z) in [(-10.45, 15.62), (3.23, 15.62), (9.15, 20.91), (-5.4, 20.91)] {
        c.floor(p, [x, z, x + 1.06, z + 0.36], 0.029, 0x1C2135);
        for i in 1..8 {
            let a = x + i as f32 * 0.13;
            c.line(p, [a, 0.03, z], [a, 0.03, z + 0.36], 0.03, 0x655A70);
        }
    }
    for (x, ink) in [(3.3, 0xB74C46), (4.03, 0x3F83A1)] {
        c.plate(p, x, 0., 14.60, 0.60, 1.07, ink);
        c.plate(p, x + 0.07, 0.39, 14.58, 0.46, 0.48, 0x30374D);
        c.floor(p, [x, 14.57, x + 0.60, 15.10], 1.07, ink);
        c.line(p, [x, 1.07, 14.57], [x + 0.6, 1.07, 14.57], 0.035, 0xE2B989);
    }
}

// The near building's cafe occupies a shallow strip along the wall.
// Its railing leaves the through-walk clear, behind the curbside cart.
fn terrace(p: &mut Painting, c: Camera) {
    c.floor(p, [-5.66, 6.1, 3.98, 9.78], 0.042, 0x443446);
    for j in 0..29 {
        let x = -5.58 + 0.33 * j as f32;
        c.line(p, [x, 0.055, 6.1], [x, 0.055, 9.77], 0.021, 0x75505C);
    }
    for (x, z, occupied) in [
        (-4.33, 8.85, true),
        (-1.28, 8.79, false),
        (2.28, 8.86, true),
    ] {
        let q = |a: f32, h: f32, b: f32| [x + a, h, z + b];
        let k = c.scale(q(0., 0.74, 0.));
        p.glow(c.point(q(0., 0., 0.)), [1.16 * k, 1.81 * k], 0xEA7A4F, 0.53);
        for side in [-1., 1.] {
            let at = c.point(q(side * 0.8, 0.5, 0.));
            p.oval(at, [k * 0.19, k * 0.28], 0x232337);
            c.line(
                p,
                q(side * 1.03, 0.91, -0.23),
                q(side * 1.03, 0.91, 0.23),
                0.065,
                0xB07557,
            );
            if occupied {
                p.oval(
                    c.point(q(side * 0.73, 1.0, 0.)),
                    [k * 0.14, k * 0.27],
                    if side < 0. { 0x98B1C4 } else { 0xD36B67 },
                );
                p.oval(
                    c.point(q(side * 0.69, 1.31, 0.)),
                    [k * 0.09, k * 0.15],
                    0x3E2A37,
                );
            }
        }
        let center = c.point(q(0., 0.78, 0.));
        p.oval(center, [k * 0.30, k * 0.48], 0x302634);
        p.oval(center, [k * 0.266, k * 0.432], 0xB57962);
        for a in [-0.28, 0.28] {
            p.oval(c.point(q(a, 0.81, -0.09)), [k * 0.068, k * 0.11], 0xF5D6A7);
        }
        p.glow(center, [k * 0.25, k * 0.4], 0xFFBD6C, 0.7);
        p.oval(center, [k * 0.045, k * 0.067], 0xFFF9BD);
    }
    for x in [-5.62, -2.61, 0.39, 3.96] {
        c.line(p, [x, 0., 9.77], [x, 1.09, 9.77], 0.069, 0x231F32);
    }
    c.line(p, [-5.62, 1.09, 9.77], [3.96, 1.09, 9.77], 0.058, 0x211E30);
    for i in 0..18 {
        let x = -5.51 + i as f32 * 0.55;
        let q = [x, 1.13, 9.77];
        let k = c.scale(q);
        p.glow(c.point(q), [0.24 * k, 0.39 * k], 0xFF9C43, 0.67);
        p.oval(c.point(q), [0.041 * k, 0.069 * k], 0xFFF2B0);
    }
    // Street tree in a square pit, with warm light on the sidewalk side.
    c.floor(p, [11.39, 8.15, 13.07, 9.79], 0.06, 0x2F2939);
    c.line(p, [12.2, 0., 9.], [12.2, 3.23, 9.], 0.16, 0x412735);
    for i in 0..46 {
        let theta = 2.4 * i as f32;
        let r = 2.09 * (1. - i as f32 / 46.).sqrt();
        let loc = [
            12.2 + r * theta.cos(),
            3.6 + 0.66 * hash(i, 8),
            9. + r * theta.sin(),
        ];
        let k = c.scale(loc) * (0.37 + hash(i, 7) * 0.43);
        let point = c.point(loc);
        p.oval(
            point,
            [k * 0.58, k * 0.97],
            [0x1B2934, 0x203C42, 0x2C5356, 0x354A4E][i as usize % 4],
        );
        for j in 0..11 {
            let a = hash(i + 92, j) * 6.28;
            let d = hash(i + 43, j) * 0.92;
            let color = if a.sin() < -0.5 && theta.cos() < 0. {
                0x908151
            } else {
                0x3E6360
            };
            p.oval(
                [
                    point[0] + k * 0.56 * d * a.cos(),
                    point[1] + k * d * a.sin(),
                ],
                [k * 0.09, k * 0.12],
                color,
            );
        }
    }
}

fn food_cart(p: &mut Painting, c: Camera, t: f32) {
    person(p, c, -6.27, 13.58, 0., 0xDFD5BB, 0xB57F63);
    let q = |a: f32, h: f32, b: f32| [-6.76 + a, h, 14.45 + b];
    let k = c.scale(q(0., 1., 0.));
    p.glow(
        c.point(q(0., 0., -0.46)),
        [1.95 * k, 2.63 * k],
        0xFFAC50,
        0.62,
    );
    c.plate(p, -7.96, 0.18, 14.00, 2.4, 0.82, 0x995042);
    c.floor(p, [-7.96, 14.00, -5.56, 14.96], 1., 0xD4BBA4);
    for x in [-0.87, 0.86] {
        c.line(
            p,
            q(x - 0.16, 0.23, -0.5),
            q(x + 0.16, 0.23, -0.5),
            0.14,
            0x26263B,
        );
    }
    c.line(
        p,
        q(-1.17, 0.98, -0.46),
        q(1.17, 0.98, -0.46),
        0.06,
        0xFFF3BA,
    );
    c.floor(p, [-6.53, 14.17, -5.69, 14.78], 1.025, 0x514353);
    for i in 0..4 {
        let x = 0.33 + 0.18 * i as f32;
        c.line(p, q(x, 1.05, -0.19), q(x, 1.05, 0.21), 0.05, 0xF5A764);
        let phase = (t * 0.69 + i as f32 * 0.25).fract();
        p.glow(
            c.point(q(x + phase * 0.24, 1.2 + phase * 1.6, phase * 0.24)),
            [k * 0.22, k * 0.44],
            0xFFF2DD,
            0.49 * (1. - phase),
        );
    }
    let edge = |i: i32| {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        q(-0.73 + 1.03 * a.cos(), 2.03, 0.07 + 1.03 * a.sin())
    };
    let top = q(-0.73, 2.58, 0.07);
    for i in 0..8 {
        c.polygon(
            p,
            [top, edge(i), edge(i + 1)],
            [0xFFBE39, 0x296C9A, 0xFFE57A, 0x4085A8][i as usize % 4],
        );
        c.line(p, edge(i), edge(i + 1), 0.032, 0xFFE0A6);
    }
    p.oval(c.point(top), [k * 0.052, k * 0.086], 0xFFF2CA);
}

fn person(p: &mut Painting, cam: Camera, x: f32, z: f32, walk: f32, ink: u32, skin: u32) {
    let center = [x, 0.93, z];
    let s = cam.scale(center);
    let at = |dx: f32, y: f32, dz: f32| cam.point([x + dx, y, z + dz]);
    p.glow(at(0.18, 0.022, -0.24), [0.42 * s, 0.40 * s], 0x35384F, 0.76);
    let stride = walk.sin() * 0.146;
    p.line(
        at(-0.15, 0.78, 0.),
        at(-0.15 + stride, 0.090, -0.075),
        0.076 * s,
        0x414A69,
    );
    p.line(
        at(0.14, 0.75, 0.06),
        at(0.14 - stride, 0.090, 0.08),
        0.076 * s,
        0x575671,
    );
    p.oval(at(0., 1.16, 0.), [0.225 * s / 1.7, 0.217 * s], ink);
    p.oval(at(-0.021, 1.40, 0.014), [0.235 * s / 1.7, 0.204 * s], ink);
    for d in [-1., 1.] {
        p.line(
            at(d * 0.18, 1.34, 0.),
            at(d * 0.242, 0.93, -d * stride),
            0.065 * s,
            ink,
        );
    }
    p.oval(at(0., 1.63, 0.), [0.151 * s / 1.7, 0.154 * s], skin);
    p.line(
        at(-0.10, 1.67, -0.04),
        at(0.067, 1.72, -0.03),
        0.086 * s,
        if skin == 0xE4A989 { 0xAD684E } else { 0x432F43 },
    );
}

fn car(p: &mut Painting, c: Camera, x: f32, z: f32, dir: f32, ink: u32, brake: f32) {
    let q = |a: f32, y: f32, b: f32| [x + a * dir, y, z + b];
    let lights = [q(2.07, 0.51, -0.64), q(2.07, 0.51, 0.64)];
    for [lx, _, lz] in lights {
        c.translucent(
            p,
            [
                [lx, 0.03, lz - 0.10],
                [lx, 0.03, lz + 0.19],
                [lx + dir * 2.98, 0.03, lz + 1.20],
                [lx + dir * 2.98, 0.03, lz - 1.13],
            ],
            0xFFEACD,
            0.20,
        );
    }
    c.translucent(
        p,
        [
            q(-2.2, 0.03, -1.03),
            q(2.37, 0.03, -1.03),
            q(2.47, 0.03, 1.18),
            q(-2.25, 0.03, 1.18),
        ],
        0x28354C,
        0.74,
    );
    for a in [-1.34, 1.36] {
        for b in [-0.87, 0.87] {
            c.line(
                p,
                q(a - 0.30, 0.29, b),
                q(a + 0.30, 0.29, b),
                0.20,
                0x34394F,
            );
        }
    }
    let body = [
        q(-2.12, 0.61, -0.68),
        q(-1.83, 0.69, -0.90),
        q(1.89, 0.63, -0.90),
        q(2.18, 0.57, -0.65),
        q(2.18, 0.57, 0.65),
        q(1.89, 0.63, 0.90),
        q(-1.83, 0.69, 0.90),
        q(-2.12, 0.61, 0.68),
    ];
    c.polygon(p, body, ink);
    c.polygon(
        p,
        [
            q(-1.45, 0.69, -0.81),
            q(-0.91, 1.45, -0.71),
            q(0.69, 1.45, -0.70),
            q(1.48, 0.69, -0.82),
        ],
        0x567184,
    );
    c.polygon(
        p,
        [
            q(-1.42, 0.69, 0.80),
            q(-0.90, 1.45, 0.69),
            q(0.69, 1.45, 0.69),
            q(1.48, 0.69, 0.81),
        ],
        0x597789,
    );
    c.polygon(
        p,
        [
            q(-0.91, 1.45, -0.71),
            q(0.69, 1.45, -0.70),
            q(0.69, 1.45, 0.69),
            q(-0.90, 1.45, 0.69),
        ],
        ink,
    );
    c.polygon(
        p,
        [
            q(0.69, 1.45, -0.70),
            q(1.48, 0.69, -0.81),
            q(1.48, 0.69, 0.81),
            q(0.69, 1.45, 0.69),
        ],
        0x607A90,
    );
    c.polygon(
        p,
        [
            q(-1.54, 0.71, -0.79),
            q(-0.91, 1.45, -0.71),
            q(-0.90, 1.45, 0.69),
            q(-1.54, 0.71, 0.79),
        ],
        0x39425F,
    );
    c.line(
        p,
        q(0.85, 1.32, -0.66),
        q(1.14, 1.02, 0.67),
        0.046,
        0x9CC2D0,
    );
    for side in [-1., 1.] {
        c.line(
            p,
            q(-0.89, 1.45, side * 0.69),
            q(0.68, 1.45, side * 0.69),
            0.033,
            0xDDCCD1,
        );
        c.line(
            p,
            q(0.79, 1.01, side * 0.8),
            q(0.8, 1.03, side * 0.97),
            0.082,
            ink,
        );
    }
    if ink == 0xF5C563 {
        c.line(p, q(-0.2, 1.5, -0.36), q(-0.2, 1.5, 0.36), 0.176, 0x59434E);
        c.line(p, q(-0.2, 1.66, -0.29), q(-0.2, 1.66, 0.29), 0.11, 0xFFF6BF);
    }
    for b in [-0.65, 0.65] {
        let s = c.scale(q(0., 0., 0.));
        p.glow(
            c.point(q(-2.10, 0.64, b)),
            [0.56 * s, 0.49 * s],
            0xFF274D,
            0.35 + 0.59 * brake,
        );
        p.glow(
            c.point(q(2.07, 0.64, b)),
            [0.42 * s, 0.44 * s],
            0xFFF9CE,
            0.84,
        );
        c.line(p, q(1.91, 0.65, b), q(2.12, 0.62, b), 0.105, 0xFFF0B7);
        c.line(p, q(-2.10, 0.64, b), q(-1.95, 0.66, b), 0.141, 0xFF3858);
    }
}

fn casement(p: &mut Painting, c: Camera, t: f32) {
    let angle = 1.61 * smooth(0., 0.62, t);
    let (sn, cs) = angle.sin_cos();
    let hinge: [f32; 3] = [0.67, SILL, 0.034];
    p.wash(|uv, base| {
        let ray = c.ray(uv);
        let divisor = ray[0] * sn + ray[2] * cs;
        let depth = ((hinge[0] - c.eye[0]) * sn + (hinge[2] - c.eye[2]) * cs) / divisor;
        let mut color = base;
        if depth > 0. && depth.is_finite() {
            let [x, y, z] = std::array::from_fn(|i| c.eye[i] + depth * ray[i]);
            let u = (hinge[0] - x) * cs + (z - hinge[2]) * sn;
            let v = y - SILL;
            if (0. ..=1.29).contains(&u) && (0. ..=2.09).contains(&v) {
                let frame = u < 0.070 || u > 1.212 || v < 0.069 || v > 2.02;
                let muntin = (v - 0.98).abs() < 0.028;
                if frame || muntin {
                    // The room is unlit. Only the outward edges catch spill
                    // from the street below as the moving sash turns.
                    let edge = if muntin {
                        0.028 - (v - 0.98).abs()
                    } else {
                        u.min(1.29 - u).min(v).min(2.09 - v)
                    };
                    let rim = 1. - smooth(0.001, 0.011, edge);
                    let reflected = mix(tint(0x415065), tint(0x814842), sn * 0.68);
                    color = mix(tint(0x090B12), reflected, 0.70 * rim + 0.12 * sn);
                } else {
                    color = mix(color, tint(0x121B2B), 0.14 + 0.12 * sn);
                }
                let handle = ((u - 1.157) / 0.074).powi(2) + ((v - 0.967) / 0.036).powi(2);
                if handle < 1. {
                    let glint = 1. - smooth(0.001, 0.015, (v - 0.981).abs());
                    color = mix(
                        tint(0x161419),
                        tint(0xA67D59),
                        0.09 + 0.56 * glint * (1. - handle),
                    );
                }
            }
        }
        let Some(([x, y, _], _)) = c.plane(uv, 2, 0.) else {
            return color;
        };
        let trim = (x.abs() - 0.67).max(SILL - y).max(y - (SILL + 2.09));
        if trim > 0. {
            let rim = 1. - smooth(0.002, 0.014, trim);
            let spill = 1. - smooth(0.01, 0.19, trim);
            color = mix(tint(0x030409), tint(0x445373), 0.35 * rim + 0.065 * spill);
        }
        if let Some(([x, _, z], _)) = c.plane(uv, 1, SILL + 0.017)
            && (-0.697..0.697).contains(&x)
            && (-0.188..0.089).contains(&z)
        {
            let bounce = mix(tint(0x395A70), tint(0x914553), smooth(-0.56, 0.48, x));
            let edge = smooth(0.073, 0.086, z);
            color = mix(
                tint(0x070910),
                bounce,
                0.085 * smooth(-0.18, 0.077, z) + 0.40 * edge,
            );
        }
        color
    })
}

pub(super) fn overlook_action(p: &mut Painting, t: f32) {
    let cam = overlook(t);
    if t < SETTLED {
        street_background(p, cam, t < 0.54);
    }
    // Two stop lines leave the entire crossing unobstructed. Each driver
    // reacts a little later than the car ahead, so gaps can only increase.
    let traffic = [
        0x52B2B7, 0xF5C563, 0xBDCBD2, 0xD75265, 0xA29ABC, 0x477A94, 0xDBC3B7, 0x804765,
    ];
    for (lane, (z, dir)) in [(19.91, -1.), (16.98, 1.)].into_iter().enumerate() {
        let stop = if dir > 0. { -17.45 } else { -7.73 };
        let rate = 3.45 + 0.64 * lane as f32;
        for i in -6..14 {
            let start = 8.86 + lane as f32 * 0.19 + i as f32 * 0.27;
            let dt = (t - start).max(0.);
            let run = if i < 0 {
                0.53 * t + (rate - 0.53) * (t - 8.35).max(0.)
            } else if dt < 1.6 {
                rate * dt * dt / 3.2
            } else {
                rate * (dt - 0.8)
            };
            let offset = if i < 0 {
                9.25 + (-1 - i) as f32 * 6.28 + lane as f32 * 1.03
            } else {
                -(i as f32) * (5.78 + 0.28 * (lane % 2) as f32) - 0.25 * lane as f32
            };
            let x = stop + dir * (offset + run);
            if x.abs() > 34. {
                continue;
            }
            let braking = if i < 0 { 0. } else { 1. - smooth(0., 0.38, dt) };
            car(
                p,
                cam,
                x,
                z,
                dir,
                traffic[((i + 6) as usize * 3 + lane * 5) % 8],
                braking,
            );
        }
    }
    for (x, color) in [
        (-11.4, 0x7C91AD),
        (-2.2, 0xA97E7D),
        (8.2, 0xA96776),
        (16.4, 0x627194),
    ] {
        let q = [x, 0.02, 12.24];
        let s = cam.scale(q);
        p.glow(cam.point(q), [s * 2.35, s * 3.94], color, 0.37);
    }
    // The rope runs alongside the front, leaving the curb walk clear.
    for i in 0..7 {
        let x = DOOR + 0.38 + 2.5 * i as f32;
        cam.line(p, [x, 0., 23.67], [x, 0.95, 23.67], 0.044, 0xCAB8A1);
        if i != 6 {
            for j in 0..6 {
                let at = |u: f32| [x + 2.5 * u, 0.94 - 0.65 * u * (1. - u), 23.67];
                cam.line(
                    p,
                    at(j as f32 / 6.),
                    at((j + 1) as f32 / 6.),
                    0.045,
                    0x9E3A4B,
                );
            }
        }
    }
    let palette = [
        0x86B1D7, 0xCB7691, 0x71A3B5, 0xF4B479, 0xAB9CD1, 0xB6C5AC, 0xD78BA2,
    ];
    let skin = [0xE4A989, 0xBA806D, 0xD79B85, 0x987277];
    // Each admission creates a gap. It propagates down the single line
    // with a delay, so the tail never moves before the people ahead.
    let mut distance = 0.;
    let mut gaps = [0.; 18];
    for (i, d) in gaps.iter_mut().enumerate() {
        *d = distance;
        distance += 0.59 + 0.30 * hash(i as i32, 18) + if i % 4 == 2 { 0.24 } else { 0. };
    }
    for i in 0..gaps.len() {
        let mut d = gaps[i];
        for (admission, start) in [1.32, 5.48, 9.12].into_iter().enumerate() {
            if i < admission {
                break;
            }
            let age = t - start - (i - admission) as f32 * 0.175;
            d -= if i == admission {
                2.38 * smooth(0., 2.12, age)
            } else {
                (gaps[i - admission] - gaps[i - admission - 1]) * smooth(0.57, 1.71, age)
            };
        }
        // Once inside, the marquee occludes the guest.
        if d < -2.35 {
            continue;
        }
        let x = DOOR + d.max(0.) + 0.061 * (t * 1.72 + i as f32 * 0.88).sin();
        let z = 24.25 + (-d).max(0.) + (0.43 * hash(i as i32, 12) - 0.17) * smooth(0., 1., d);
        person(
            p,
            cam,
            x,
            z,
            (gaps[i] - d) * 6.9,
            palette[(i * 3 + i / 4) % 7],
            skin[(i * 3 + i / 3) % 4],
        );
        // A friend waits shoulder to shoulder, then follows the leader
        // through the same opening, inside the velvet rope.
        if matches!(i, 1 | 3 | 4 | 7 | 9 | 12 | 13 | 16) {
            let beside = smooth(-1.25, 0., d);
            person(
                p,
                cam,
                x + 0.16 * beside,
                z + 0.56 * beside - 0.18 * (1. - beside),
                (gaps[i] - d) * 6.9 + 0.49,
                palette[(i + 2) % 7],
                skin[(i + 1) % 4],
            );
        }
    }
    person(p, cam, DOOR - 0.87, 24.7, 0., 0x272031, 0xBE8761);
    // Friends move together, with long gaps between groups. The lower
    // pavement has a clear central path and a few stationary bystanders.
    for (group, (start, depth, speed, count)) in [
        (-21., 12.63, 0.89, 3),
        (-13.7, 11.02, -0.73, 2),
        (-9.54, 14.21, 0., 4),
        (-3.61, 10.64, -1.06, 2),
        (0.52, 12.38, 0.75, 3),
        (3.1, 10.82, -0.82, 1),
        (8.3, 14.16, 0., 3),
        (15.42, 11.79, -0.99, 2),
        (17.36, 13.25, 0.98, 2),
        (-21.4, 22.07, 0.88, 3),
        (-13., 22.07, 0.91, 2),
        (-2.82, 22.24, 1.16, 3),
        (2.8, 23.06, -0.94, 2),
        (11., 23.06, -0.84, 2),
        (17.81, 22.10, 1.08, 2),
        (-8.72, 24.51, 0., 4),
        (-2., 23.86, 0., 3),
        (-15.53, 23.71, 0., 2),
        (-6.45, 24.05, 0., 3),
        (0.09, 24.68, 0., 2),
        (-19.8, 23.08, 1.22, 2),
        (21.35, 22.97, -1.05, 3),
        (-1.75, 14.00, 0., 2),
        (-16.45, 13.76, 0., 3),
        (18.2, 10.77, -0.91, 2),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..count {
            let n = group * 5 + j;
            let x = start + speed * t + 0.76 * (j % 2) as f32 + 0.32 * (j / 2) as f32;
            let z = depth + (j / 2) as f32 * 0.64 + 0.39 * (hash(n as i32, 11) - 0.5);
            person(
                p,
                cam,
                x,
                z,
                t * speed * 6.4 + hash(n as i32, 32) * 6.,
                palette[n % 7],
                skin[n % 4],
            );
        }
    }
    // The crossing is a middle segment of each walk, not a spawn zone.
    for (i, (lane, start, speed, dir)) in [
        (-14.12, 1.35, 1.43, 1.),
        (-13.51, 1.23, 1.42, 1.),
        (-13.96, 2.54, 1.47, 1.),
        (-12.32, 1.77, 1.51, -1.),
        (-12.88, 1.95, 1.43, -1.),
    ]
    .into_iter()
    .enumerate()
    {
        let u = (t - start) * speed;
        let s = if u < 0. { u * 0.73 } else { (u - 6.54).max(0.) };
        let z = 18.45 + dir * (u.clamp(0., 6.54) - 3.27 + 1.6 * (s / 1.6).tanh());
        let x = lane + dir * s * s.abs() / (1. + s.abs());
        person(p, cam, x, z, u * 6.2, palette[(i + 2) % 7], skin[i % 4]);
    }
    food_cart(p, cam, t);
    marquees(p, cam, t);
    for z in [15.18, 21.42] {
        let q = [-13.08, 2.7, z];
        let k = cam.scale(q);
        let ink = if t < 8.86 { 0xFF3046 } else { 0x4FF5AA };
        cam.line(p, [-13.08, 0., z], q, 0.054, 0x38334B);
        p.glow(cam.point(q), [k * 0.68, k * 0.94], ink, 0.80);
        p.oval(cam.point(q), [0.12 * k, 0.18 * k], ink);
    }
    casement(p, cam, t);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unlit_window_keeps_the_view_outside() {
        let mut p = Painting::new(340, 200);
        let outdoors = tint(0xE8BC96);
        p.pixels.fill(outdoors);
        casement(&mut p, overlook(0.), 0.);
        for (x, y) in [(7, 100), (330, 100), (170, 196)] {
            let pixel = p.pixels[y * 340 + x];
            assert!(
                pixel.iter().all(|v| *v < 0.11),
                "lit interior at {x},{y}: {pixel:?}"
            );
        }
        assert!(p.pixels[110 * 340 + 170][0] > 0.6);
        p.pixels.fill(outdoors);
        casement(&mut p, overlook(SETTLED), SETTLED);
        assert!(p.pixels.iter().all(|v| *v == outdoors));
    }
}
