use super::super::super::{Color, mix, noise, smooth, tint};
use super::super::paint::{Painting, Point};
use super::camera::Camera;
use crate::scene::hash;

pub(super) fn letters(p: &mut Painting, text: &str, map: impl Fn(f32, f32) -> Point, ink: u32) {
    for (i, c) in text.chars().enumerate() {
        let pattern: [u8; 7] = match c {
            'A' => [14, 17, 17, 31, 17, 17, 17],
            'B' => [30, 17, 17, 30, 17, 17, 30],
            'C' => [14, 17, 16, 16, 16, 17, 14],
            'D' => [30, 17, 17, 17, 17, 17, 30],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            'G' => [14, 17, 16, 23, 17, 17, 15],
            'H' => [17, 17, 17, 31, 17, 17, 17],
            'I' => [31, 4, 4, 4, 4, 4, 31],
            'J' => [7, 2, 2, 2, 18, 18, 12],
            'K' => [17, 18, 20, 24, 20, 18, 17],
            'L' => [16, 16, 16, 16, 16, 16, 31],
            'M' => [17, 27, 21, 21, 17, 17, 17],
            'N' => [17, 25, 21, 19, 17, 17, 17],
            'O' => [14, 17, 17, 17, 17, 17, 14],
            'P' => [30, 17, 17, 30, 16, 16, 16],
            'Q' => [14, 17, 17, 17, 21, 18, 13],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'S' => [15, 16, 16, 14, 1, 1, 30],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'U' => [17, 17, 17, 17, 17, 17, 14],
            'V' => [17, 17, 17, 17, 17, 10, 4],
            'Z' => [31, 1, 2, 4, 8, 16, 31],
            'X' => [17, 17, 10, 4, 10, 17, 17],
            'W' => [17, 17, 17, 21, 21, 21, 10],
            'Y' => [17, 17, 10, 4, 4, 4, 4],
            '0' => [14, 17, 19, 21, 25, 17, 14],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 16, 30, 1, 1, 30],
            '6' => [14, 16, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 1, 14],
            '!' => [4, 4, 4, 4, 4, 0, 4],
            '?' => [14, 17, 1, 2, 4, 0, 4],
            '.' => [0, 0, 0, 0, 0, 0, 4],
            _ => [0; 7],
        };
        for (row, bits) in pattern.into_iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    let x = (i * 6 + col) as f32;
                    let y = row as f32;
                    p.polygon(
                        &[
                            map(x, y),
                            map(x + 1.015, y),
                            map(x + 1.015, y + 1.015),
                            map(x, y + 1.015),
                        ],
                        ink,
                    );
                }
            }
        }
    }
}

// Looking down the track from the footbridge, above the train's roof.
fn platform_view() -> Camera {
    Camera::new([0., 5.94, 0.], [0., 3.27, 12.], 0.94)
}
const DEPARTURE: f32 = 4.1;
const ENGINE_START: f32 = 12.9;
const HALF_ACCEL: f32 = 0.218;
const CAR_LENGTH: f32 = 8.15;
const CARS: usize = 3;
const COUPLING: f32 = 0.16;

fn engine_z(t: f32) -> f32 {
    ENGINE_START - HALF_ACCEL * (t - DEPARTURE).max(0.).powi(2)
}

fn tail_passage(z: f32) -> f32 {
    let tail = ENGINE_START + CARS as f32 * CAR_LENGTH - COUPLING;
    DEPARTURE + ((tail - z) / HALF_ACCEL).sqrt()
}

pub(super) fn station(p: &mut Painting) {
    // All lengths below are in metres. The optical axis runs straight down
    // the centre track. Receding pairs share a single vanishing point.
    let c = platform_view();
    p.wash(|[x, y], _| {
        let sky = mix(tint(0x7795AB), tint(0xF5CBA5), smooth(0.06, 0.35, y));
        let hill = 0.234 + 0.048 * (x * 13.).sin() + 0.042 * noise(x * 15., 0.);
        if y < hill {
            sky
        } else if y < 0.35 {
            mix(tint(0x637D8A), tint(0x9B9EA1), smooth(hill, 0.35, y))
        } else {
            mix(
                tint(0x343745),
                tint(0x676875),
                noise(x * 163., y * 139.) * 0.68,
            )
        }
    });
    // The track continues beyond the covered platform into the distance.
    for d in [-1., 1.] {
        c.floor(
            p,
            [
                if d < 0. { -90. } else { 1.7 },
                1.,
                if d < 0. { -1.7 } else { 90. },
                340.,
            ],
            0.65,
            0x778783,
        );
        // Glazed waiting rooms run parallel to the rails. Mullions,
        // doorways and clerestory lights recede with the platform edge.
        let wall = |y, z| [d * 6.86, y, z];
        c.polygon(
            p,
            [
                wall(0.65, 1.),
                wall(0.65, 42.),
                wall(6.5, 42.),
                wall(6.5, 1.),
            ],
            0x526479,
        );
        for j in (0..18).rev() {
            let z = 4.5 + j as f32 * 2.08;
            let mut pane = |lo, hi, ink| {
                c.polygon(
                    p,
                    [
                        wall(lo, z),
                        wall(lo, z + 1.96),
                        wall(hi, z + 1.96),
                        wall(hi, z),
                    ],
                    ink,
                )
            };
            let door = j % 5 == 1;
            pane(
                if door { 0.72 } else { 1.46 },
                3.88,
                if door { 0x314754 } else { 0x79969E },
            );
            pane(
                3.96,
                5.08,
                if hash(j, 29) > 0.42 {
                    0xF0C899
                } else {
                    0xB0B5AE
                },
            );
            pane(1.84, 1.94, 0x596B75);
            c.line(p, wall(0.69, z), wall(5.15, z), 0.063, 0x314054);
            c.line(p, wall(3.12, z), wall(3.12, z + 2.08), 0.042, 0x465269);
            if door {
                c.line(
                    p,
                    wall(1.56, z + 1.23),
                    wall(2.28, z + 1.23),
                    0.056,
                    0xDBBD98,
                );
            }
        }
    }
    for d in [-1., 1.] {
        c.floor(p, [d * 0.70, 41.9, d * 0.84, 170.], 0.076, 0xC6C8C5);
    }
    for i in (0..79).rev() {
        let z = 3.45 + i as f32 * 0.70;
        c.floor(p, [-1.28, z, 1.28, z + 0.22], 0.035, 0x927966);
    }
    for side in [-1., 1.] {
        let q = |x: f32, y, z| [x * side, y, z];
        let flat = |p: &mut Painting, a, b, y, ink| {
            c.polygon(
                p,
                [q(a, y, 1.), q(b, y, 1.), q(b, y, 42.), q(a, y, 42.)],
                ink,
            )
        };
        flat(p, 0.70, 0.84, 0.076, 0xC6C8C5);
        flat(p, 0.70, 0.745, 0.091, 0xF6DBB3);
        c.polygon(
            p,
            [
                q(1.69, 0., 1.),
                q(1.69, 0.67, 1.),
                q(1.69, 0.67, 42.),
                q(1.69, 0., 42.),
            ],
            0x383B46,
        );
        flat(p, 1.69, 13., 0.68, 0x858790);
        flat(p, 1.70, 1.87, 0.69, 0xDDCEC0);
        flat(p, 1.99, 2.13, 0.69, 0xF7B656);
        for i in 0..28 {
            let z = 2.75 + i as f32 * 1.35;
            c.line(p, q(2.17, 0.696, z), q(10., 0.696, z), 0.013, 0x626677);
        }
        // Skylight falls between the roof trusses onto the long platform.
        for j in 0..8 {
            let z = 4.90 + j as f32 * 3.79;
            c.translucent(
                p,
                [
                    q(2.16, 0.70, z),
                    q(9., 0.70, z + 1.2),
                    q(9., 0.70, z + 2.6),
                    q(2.16, 0.70, z + 0.65),
                ],
                0x3E4256,
                0.27,
            );
        }
        flat(p, 1.51, 13., 6.44, 0x243746);
        flat(p, 1.51, 1.66, 6.37, 0xDDC5A3);
        flat(p, 2.72, 2.78, 6.35, 0x607382);
        for i in (0..9).rev() {
            let z = 4.90 + i as f32 * 3.79;
            c.line(p, q(1.55, 6.32, z), q(8., 6.32, z), 0.092, 0x526279);
            if i == 0 {
                continue;
            }
            c.line(p, q(4.16, 0.72, z), q(4.16, 6.37, z), 0.112, 0x263344);
            c.line(p, q(4.06, 0.72, z), q(4.06, 6.37, z), 0.028, 0xBEA88E);
            c.line(p, q(4.16, 5.32, z), q(2.18, 6.37, z), 0.065, 0x334253);
            c.line(p, q(4.16, 5.32, z), q(4.65, 6.37, z), 0.065, 0x334253);
            c.line(p, q(4.16, 0.71, z), q(4.16, 0.98, z), 0.17, 0x35384A);
            c.line(
                p,
                q(2.13, 6.20, z),
                q(2.13, 6.20, z + 2.18),
                0.058,
                0xFFDE9C,
            );
            let xy = c.point(q(2.13, 6.20, z));
            let s = c.scale(q(2.13, 6.20, z));
            p.glow(xy, [0.34 * s, 0.63 * s], 0xF1A367, 0.47);
        }
        let sign = |x, y| c.point(q(3.04 - 1.42 * x, 5.73 - 0.69 * y, 5.75));
        p.polygon(
            &[sign(0., 0.), sign(1., 0.), sign(1., 1.), sign(0., 1.)],
            0x143848,
        );
        letters(
            p,
            if side < 0. { "01" } else { "02" },
            |x, y| {
                sign(
                    if side < 0. {
                        0.17 + x * 0.06
                    } else {
                        0.83 - x * 0.06
                    },
                    0.12 + y * 0.11,
                )
            },
            0xF0E2CA,
        );
        for x in [1.71, 2.97] {
            c.line(p, q(x, 5.72, 5.75), q(x, 6.42, 5.75), 0.017, 0x192939);
        }
        // Both benches face the track. Feet, boards and backrest share
        // the platform's longitudinal axis and vanish with the rails.
        let near = if side < 0. { 6.82 } else { 6.57 };
        let far = near + 1.93;
        c.translucent(
            p,
            [
                q(4.5, 0.704, near),
                q(5.25, 0.704, near),
                q(5.47, 0.704, far + 0.16),
                q(4.63, 0.704, far + 0.16),
            ],
            0x2E3349,
            0.43,
        );
        for z in [far - 0.16, near + 0.16] {
            for x in [4.57, 5.02] {
                c.line(p, q(x, 0.70, z), q(x, 1.12, z), 0.041, 0x29354A);
                c.line(
                    p,
                    q(x - 0.063, 0.707, z),
                    q(x + 0.064, 0.707, z),
                    0.028,
                    0x313548,
                );
            }
            c.line(p, q(4.49, 1.10, z), q(5.02, 1.10, z), 0.044, 0x39435A);
            c.line(p, q(5.02, 1.10, z), q(5.13, 1.71, z), 0.038, 0x303C4D);
        }
        for y in [1.29, 1.5] {
            let x = 5.0 + 0.18 * (y - 1.11);
            c.polygon(
                p,
                [
                    q(x, y, near),
                    q(x, y, far),
                    q(x + 0.03, y + 0.16, far),
                    q(x + 0.03, y + 0.16, near),
                ],
                0xAE5B39,
            );
            c.line(
                p,
                q(x + 0.03, y + 0.16, near),
                q(x + 0.03, y + 0.16, far),
                0.016,
                0xF5AE71,
            );
        }
        for j in (0..3).rev() {
            let x = 4.5 + 0.18 * j as f32;
            c.polygon(
                p,
                [
                    q(x, 1.09, near),
                    q(x, 1.09, far),
                    q(x, 1.16, far),
                    q(x, 1.16, near),
                ],
                0x8B472F,
            );
            c.polygon(
                p,
                [
                    q(x, 1.16, near),
                    q(x, 1.16, far),
                    q(x + 0.164, 1.16, far),
                    q(x + 0.164, 1.16, near),
                ],
                0xDB8A52,
            );
            c.line(p, q(x, 1.16, near), q(x, 1.16, far), 0.01, 0xF9BD80);
        }
    }
    c.line(p, [-3.4, 6.96, 6.2], [3.4, 6.96, 6.2], 0.075, 0x344656);
    c.line(p, [0., 6.96, 6.2], [0., 6.32, 6.2], 0.035, 0x2F4251);
    let [x, y] = c.point([0., 6.15, 6.20]);
    p.oval([x, y], [0.043, 0.086], 0x273446);
    p.oval([x, y], [0.037, 0.074], 0xF0D8AD);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        p.oval(
            [x + 0.031 * a.cos(), y + 0.062 * a.sin()],
            [0.0024, 0.0048],
            0x48424A,
        );
    }
    p.line([x, y], [x - 0.014, y - 0.032], 0.0058, 0x2F3546);
    p.line([x, y], [x + 0.024, y - 0.014], 0.0044, 0x2F3546);
}
// Farther figures first, so a child waving behind the adult stays behind.
const SENDERS: [(f32, f32, f32, u32, f32); 3] = [
    (-3.23, 8.75, 1.55, 0x40516A, 1.),
    (3.83, 8.11, 1.31, 0x2F6568, -1.),
    (3.21, 7.79, 1.74, 0xA13F3D, -1.),
];

pub(super) fn depart(p: &mut Painting, t: f32) {
    let c = platform_view();
    // Sleeves and handkerchief follow the elbow through the whole wave.
    for (x, z, h, coat, dir) in SENDERS {
        // Only turn away once the rear carriage has passed this person.
        let tail_passes = tail_passage(z);
        let start = tail_passes + 0.15 + if h < 1.4 { 0.19 } else { 0. };
        let dt = (t - start).max(0.);
        let travel = 1.57 * (dt - 0.24 * (1. - (-dt / 0.24).exp()));
        let distance = z - travel;
        if distance < 1.6 {
            continue;
        }
        let stride = 0.16 * smooth(0., 0.38, dt) * (travel * 5.2).sin();
        let turn = smooth(tail_passes, start + 0.27, t);
        let q = |a: f32, b: f32| {
            [
                x + a * dir * h,
                0.68 + b * h + b * 0.022 * turn * (travel * 10.4).sin(),
                distance,
            ]
        };
        let foot = |s: f32| {
            let mut point = q(0.055 * s, 0.031);
            point[2] += s * stride;
            point
        };
        for side in [-1., 1.] {
            c.line(p, foot(side), q(0.049 * side, 0.47), 0.032 * h, 0x252A3A);
            c.line(
                p,
                foot(side),
                {
                    let mut a = foot(side);
                    a[2] -= 0.116;
                    a
                },
                0.024 * h,
                0x202534,
            );
        }
        c.polygon(
            p,
            [
                q(-0.109, 0.78),
                q(-0.065, 0.84),
                q(0.075, 0.84),
                q(0.114, 0.77),
                q(0.132, 0.337),
                q(-0.136, 0.337),
            ],
            coat,
        );
        let s = c.scale(q(0., 0.9)) * h;
        p.oval(c.point(q(0., 0.925)), [0.043 * s, 0.094 * s], 0x292635);
        p.oval(
            c.point(q(0.046 * (1. - turn), 0.9)),
            [(0.023 + 0.011 * turn) * s, 0.05 * s],
            0xD19473,
        );
        c.line(p, q(-0.095, 0.76), q(-0.15, 0.493), 0.035 * h, coat);
        let wave = smooth(3.43 + (z - 8.) * 0.68, 4.84 + (z - 8.) * 0.68, t);
        let rise = wave * (1. - smooth(10.73 + z - 8., 12.32 + z - 8., t))
            + 0.61 * smooth(12.81, 13.89, t) * (1. - smooth(start - 1.04, start - 0.29, t));
        let a = -1.02 - 0.48 * turn + rise * (2.45 + 0.49 * (t * 5. + z * 2.).sin());
        let ex = 0.16 + rise * 0.085 - 0.095 * turn;
        let ey = 0.60 + rise * 0.188;
        let wrist = q(ex + 0.189 * a.cos(), ey + 0.189 * a.sin());
        c.line(p, q(0.09, 0.77), q(ex, ey), 0.037 * h, coat);
        c.line(p, q(ex, ey), wrist, 0.029 * h, coat);
        p.oval(c.point(wrist), [0.018 * s, 0.039 * s], 0xECB08D);
        if h > 1.70 {
            let [a, b, d] = wrist;
            c.polygon(
                p,
                [
                    wrist,
                    [a - 0.14, b + 0.117, d],
                    [a - 0.29, b + 0.078 * (t * 5.).sin(), d],
                    [a - 0.165, b - 0.115, d],
                ],
                0xFFF3DE,
            );
        }
    }
    let z = engine_z(t);
    // Each car is one rigid body. Roof panels, seams and vents all pass
    // under the same camera, exposing the sleepers beyond the tail.
    for index in (0..CARS).rev() {
        let a = z + index as f32 * CAR_LENGTH;
        let b = a + CAR_LENGTH - COUPLING;
        if b < 1.35 {
            continue;
        }
        if index > 0 {
            c.floor(p, [-0.93, a - 0.19, 0.93, a + 0.04], 3.24, 0x293340);
        }
        for d in [-1., 1.] {
            c.polygon(
                p,
                [
                    [d * 1.41, 3.21, a],
                    [d * 1.41, 3.21, b],
                    [d * 1.07, 3.61, b],
                    [d * 1.07, 3.61, a],
                ],
                if d > 0. { 0x3E576A } else { 0x7993A0 },
            );
        }
        c.floor(p, [-1.07, a, 1.07, b], 3.61, 0x607987);
        for j in 0..15 {
            let at = a + 0.16 + j as f32 * 0.542;
            c.floor(p, [-1.05, at, 1.05, at + 0.032], 3.616, 0x425D6B);
        }
        for d in [-1., 1.] {
            let x = d * 0.92;
            c.floor(p, [x - 0.026, a, x + 0.026, b], 3.621, 0xAEC0BD);
        }
        for v in [a + 0.88, a + 4.86] {
            c.floor(p, [-0.65, v, 0.65, v + 1.62], 3.632, 0x324855);
            c.floor(p, [-0.60, v + 0.07, 0.6, v + 1.55], 3.646, 0x86989A);
            for j in 0..10 {
                let r = v + 0.19 + j as f32 * 0.13;
                c.floor(p, [-0.48, r, 0.48, r + 0.068], 3.651, 0x364B5C);
            }
        }
        if index > 0 && a > 1.3 {
            c.plate(p, -1.07, 3.12, a, 2.14, 0.49, 0x314453);
        }
    }
    if z < 1.35 {
        return;
    }
    let at = |x, y| c.point([x, y, z]);
    let rect = |p: &mut Painting, x, y, w, h, ink| c.plate(p, x, y, z, w, h, ink);
    rect(p, -1.23, 0.17, 2.46, 0.79, 0x202B35);
    rect(p, -1.41, 0.67, 2.82, 2.48, 0x823640);
    p.polygon(
        &[
            at(-1.41, 1.83),
            at(-1.41, 3.21),
            at(-1.07, 3.61),
            at(1.07, 3.61),
            at(1.41, 3.21),
            at(1.41, 1.83),
        ],
        0x254557,
    );
    rect(p, -1.38, 1.57, 2.76, 0.26, 0xF4C793);
    for x in [-1.17, 0.10] {
        rect(p, x, 2.10, 1.07, 0.93, 0x829BA3);
        rect(p, x + 0.05, 2.14, 0.95, 0.81, 0x192D3E);
        c.line(p, [x + 0.19, 2.22, z], [x + 0.83, 2.53, z], 0.025, 0x687D80);
        let light = at(x + 0.54, 1.12);
        let s = c.scale([x, 1.12, z]);
        p.glow(
            light,
            [s * 0.31, s * 0.54],
            0xFFB756,
            0.59 + 0.29 * smooth(3.2, 4.1, t),
        );
        p.oval(light, [s * 0.085, s * 0.145], 0xFFF2C4);
    }
    for j in 0..4 {
        rect(p, -0.41, 0.76 + j as f32 * 0.158, 0.82, 0.07, 0x382F38);
    }
}
fn spectator(p: &mut Painting, cam: Camera) {
    // At a fixed world position to the left of the visitor's path. The
    // observer naturally leaves the frame as the camera passes them.
    let at = [-1.42, 1.62, 2.50];
    let [x, y] = cam.point(at);
    let s = cam.scale(at);
    if x + s * 0.24 < 0. {
        return;
    }
    let q = |u: f32, v: f32| [x + u * s / 1.7, y - v * s];
    for side in [-1., 1.] {
        let u = 0.135 * side;
        p.polygon(
            &[
                q(u - 0.108, -0.65),
                q(u + 0.108, -0.65),
                q(u + 0.085, -1.62),
                q(u - 0.093, -1.62),
            ],
            0x242636,
        );
    }
    p.polygon(
        &[
            q(-0.113, -0.063),
            q(0.105, -0.06),
            q(0.109, -0.151),
            q(0.26, -0.22),
            q(0.319, -0.354),
            q(0.326, -0.909),
            q(0.061, -0.918),
            q(0., -0.861),
            q(-0.027, -0.924),
            q(-0.316, -0.907),
            q(-0.312, -0.373),
            q(-0.256, -0.228),
            q(-0.122, -0.174),
        ],
        0x203446,
    );
    p.polygon(
        &[
            q(-0.13, -0.141),
            q(0.14, -0.153),
            q(0.206, -0.222),
            q(0.035, -0.278),
            q(-0.18, -0.23),
        ],
        0x925253,
    );
    p.oval(q(-0.004, 0.018), [0.082 * s, 0.174 * s], 0x302936);
    p.oval(q(0.018, 0.082), [0.070 * s, 0.117 * s], 0x413442);
    p.oval(q(0.128, 0.004), [0.011 * s, 0.038 * s], 0xB47F67);
    for j in 0..5 {
        let u = -0.108 + j as f32 * 0.025;
        p.line(
            q(u, 0.107 + 0.58 * (u + 0.10)),
            q(u - 0.012, 0.047),
            0.003 * s,
            0x52404A,
        );
    }
    p.line(q(0.17, -0.208), q(-0.19, -0.759), 0.023 * s, 0x8B6B57);
    p.line(q(0.183, -0.215), q(-0.177, -0.766), 0.003 * s, 0xC79970);
    p.polygon(
        &[
            q(-0.346, -0.691),
            q(-0.147, -0.721),
            q(-0.155, -0.936),
            q(-0.365, -0.902),
        ],
        0x734E40,
    );
    p.line(q(-0.342, -0.75), q(-0.164, -0.785), 0.009 * s, 0xC59869);
    p.line(q(0.226, -0.32), q(0.258, -0.684), 0.009 * s, 0x385265);
}

fn texel(station: &Painting, x: f32, y: f32) -> Color {
    let width = station.cols;
    let height = station.pixels.len() / width;
    let sx = (x.clamp(0., 1.) * (width - 1) as f32).min((width - 1) as f32);
    let sy = (y.clamp(0., 1.) * (height - 1) as f32).min((height - 1) as f32);
    let col = sx.floor() as usize;
    let row = sy.floor() as usize;
    let right = (col + 1).min(width - 1);
    let lower = (row + 1).min(height - 1);
    let top = mix(
        station.pixels[row * width + col],
        station.pixels[row * width + right],
        sx.fract(),
    );
    let bottom = mix(
        station.pixels[lower * width + col],
        station.pixels[lower * width + right],
        sx.fract(),
    );
    mix(top, bottom, sy.fract())
}

pub(super) fn gallery(p: &mut Painting, art: &Painting, t: f32) {
    let move_in = smooth(0., 3.64, t);
    let cam = Camera::new([0., 1.61, -1.08 + 1.80 * move_in], [0., 1.61, 3.90], 1.39);
    const WALL: f32 = 3.90;
    p.wash(|uv, _| {
        let wall = cam.plane(uv, 2, WALL).unwrap_or(([0., 1., WALL], 80.));
        if let Some(([x, _, z], dist)) = cam.plane(uv, 1, 0.)
            && dist < wall.1
        {
            let tess = (x * 1.43 + 0.6 * (z * 0.63).floor()).rem_euclid(1.);
            let line = smooth(0.005, 0.027, tess) * smooth(0.005, 0.020, (z * 0.63).rem_euclid(1.));
            return mix(
                tint(0x927979),
                tint(0xC4A88B),
                0.39 * line + 0.21 * noise(x * 24., z * 10.),
            );
        }
        let [x, y, _] = wall.0;
        if x.abs() > 3.04 {
            let local = cam
                .plane(uv, 0, x.signum() * 3.04)
                .map_or([x, y, WALL], |v| v.0);
            return mix(
                tint(0x637980),
                tint(0xA9AD9F),
                smooth(0.01, 4., local[2]) * 0.8,
            );
        }
        let lit = 1. - smooth(0.32, 3.50, ((x - 0.50).powi(2) + (y - 2.42).powi(2)).sqrt());
        if y < 0.12 {
            return mix(tint(0xA79585), tint(0xD5C5A9), lit * 0.81);
        }
        let c = mix(
            tint(0xAAA9A8),
            tint(0xDCD2CA),
            lit * 0.76 + noise(x * 26., y * 16.) * 0.11,
        );
        let horizontal = (x + 1.915) / 3.83;
        let vertical = (2.65 - y) / 2.09;
        let shadow = smooth(-0.02, 0.024, horizontal - 0.024)
            * (1. - smooth(1.008, 1.033, horizontal - 0.024))
            * smooth(-0.027, 0.026, vertical - 0.039)
            * (1. - smooth(1.02, 1.087, vertical - 0.039));
        mix(c, tint(0x8B7780), shadow * 0.63)
    });
    cam.plate(p, -1.915, 0.56, WALL - 0.045, 3.83, 2.09, 0x594F56);
    cam.plate(p, -1.865, 0.61, WALL - 0.055, 3.73, 2.00, 0x9E826C);
    cam.plate(p, -1.820, 0.655, WALL - 0.059, 3.64, 1.91, 0xEEDDBA);
    let pane = WALL - 0.065;
    let engine = engine_z(t);
    let [vent_x, vent_y] = platform_view().point([0.24, 3.66, engine.max(1.35) + 1.25]);
    let vapor_weight = smooth(2.4, 6.4, engine);

    p.wash(|uv, c| {
        if let Some(([x, y, _], _)) = cam.plane(uv, 2, pane) {
            let u = (x + 1.720) / 3.44;
            let v = (2.474 - y) / 1.713;
            if (0. ..=1.).contains(&u) && (0. ..=1.).contains(&v) {
                let base = texel(art, u, v);
                if vapor_weight == 0. {
                    return base;
                }
                let smoke = |x: f32, y: f32, offset: f32| {
                    let origin = vent_y;
                    let rise = (origin - y).clamp(0., 0.42);
                    let axis = vent_x + rise * 0.49 + 0.018 * (t * 2.7 + rise * 15. + offset).sin();
                    let width = 0.022 + 0.24 * rise;
                    (1. - smooth(0., width, (x - axis).abs()))
                        * smooth(origin, origin - 0.036, y)
                        * smooth(0.02, 0.19, y)
                        * (0.32 + 0.70 * noise(x * 26. + offset, y * 14. + t * 1.83))
                };
                let vapor = smoke(u, v, 0.) + 0.57 * smoke(u - 0.015, v, 2.8);
                return mix(base, tint(0xECEAE3), 0.49 * vapor * vapor_weight);
            }
        }
        c
    });
    cam.line(
        p,
        [-1.915, 2.656, pane],
        [1.915, 2.656, pane],
        0.017,
        0xC3A78D,
    );
    cam.line(
        p,
        [-1.915, 0.57, pane],
        [-1.915, 2.65, pane],
        0.011,
        0xCDB290,
    );
    cam.plate(p, 2.055, 1.01, WALL - 0.014, 0.42, 0.225, 0xF5E9CE);
    letters(
        p,
        "01",
        |x, y| cam.point([2.085 + x * 0.012, 1.185 - y * 0.012, WALL - 0.018]),
        0x837681,
    );
    for i in 0..3 {
        let y = 1.078 - i as f32 * 0.022;
        cam.line(
            p,
            [2.0855, y, WALL - 0.02],
            [2.375 - 0.045 * i as f32, y, WALL - 0.02],
            0.003,
            0xAA9A91,
        );
    }
    spectator(p, cam);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_person_remains_visible_until_the_tail_passes() {
        let c = platform_view();
        let mut background = Painting::new(340, 200);
        station(&mut background);
        for t in [0., 5.8, 8.9, 10.3, 11.6, 13.1, 14.7, 15.4] {
            let mut frame = background.clone();
            depart(&mut frame, t);
            for (x, z, h, coat, _) in SENDERS {
                assert!(t < tail_passage(z));
                // Sample down the centre of the coat, clear of waving sleeves.
                for level in [0.42, 0.56, 0.70] {
                    let [u, v] = c.point([x, 0.68 + h * level, z]);
                    let i = (v * 200.) as usize * 340 + (u * 340.) as usize;
                    let actual = frame.pixels[i];
                    assert!(
                        actual
                            .iter()
                            .zip(tint(coat))
                            .all(|(a, b)| (a - b).abs() < 0.01),
                        "person at {x} obscured at {t}s, level {level}: {actual:?}"
                    );
                }
            }
        }
    }
}
