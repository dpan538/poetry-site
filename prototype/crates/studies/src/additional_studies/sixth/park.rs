use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::Painting;
use super::camera::Camera;

fn view() -> Camera {
    Camera::new([-0.40, 1.22, -1.69], [0.20, 0.66, 3.8], 1.28)
}

fn curve(x: f32) -> f32 {
    3.8 + 0.38 * x + 0.054 * x * x
}

fn tree(p: &mut Painting, cam: Camera, x: f32, z: f32, h: f32, i: i32) {
    // Keep architectural verticals in the distance. Use the projected
    // root as the trunk axis; the branches can still spread in depth.
    let [base, ground] = cam.point([x, 0., z]);
    let scale = h * cam.scale([x, 0., z]);
    let trunk = |u: f32, v: f32| [base + u * scale / 1.7, ground - v * scale];
    p.glow(trunk(0., 0.), [scale * 0.16, scale * 0.037], 0x15382E, 0.66);
    p.polygon(
        &[
            trunk(-0.066, 0.),
            trunk(-0.036, 0.12),
            trunk(-0.022, 0.84),
            trunk(0.022, 0.84),
            trunk(0.037, 0.12),
            trunk(0.071, 0.),
        ],
        0x705349,
    );
    p.polygon(
        &[
            trunk(-0.047, 0.008),
            trunk(-0.034, 0.14),
            trunk(-0.02, 0.81),
            trunk(-0.006, 0.81),
            trunk(-0.011, 0.06),
        ],
        0xC69670,
    );
    for j in 0..6 {
        let side = if j % 2 == 0 { -1. } else { 1. };
        let root = trunk(0., 0.46 + 0.22 * hash(j, i + 54));
        let joint = trunk(
            side * (0.059 + 0.10 * hash(j, i + 22)),
            0.655 + 0.12 * hash(j, i + 12),
        );
        let tip = trunk(
            side * (0.18 + 0.25 * hash(j, i + 38)),
            0.81 + 0.22 * hash(j, i + 14),
        );
        p.line(root, joint, scale * 0.016, 0x765844);
        p.line(joint, tip, scale * 0.010, 0x81614B);
    }
    for j in 0..28 {
        let q = [
            x + (hash(j, i + 31) - 0.5) * h * 1.25,
            h * (0.80 + 0.46 * hash(j, i + 32)),
            z + (hash(j, i + 33) - 0.5) * h * 0.63,
        ];
        let s = cam.scale(q);
        let [a, b] = cam.point(q);
        let rad = h * (0.126 + 0.083 * hash(j, i + 34));
        p.oval(
            [a, b],
            [rad * s / 1.7, rad * s * 0.68],
            [
                0x3B655C, 0x588871, 0x659078, 0x75A582, 0x709076, 0x89A279, 0xAEB682,
            ][(i + j) as usize % 7],
        );
        for k in 0..10 {
            let v = hash(k, j * 46 + i);
            let d = std::f32::consts::TAU * hash(k + 23, j + 54);
            let cx = a + rad * s * v * d.cos() * 0.72;
            let cy = b + rad * s * v * d.sin() * 0.79;
            let r = rad * s * (0.045 + 0.16 * hash(k + 9, j + i));
            p.oval(
                [cx, cy],
                [r / 1.7, r * 0.78],
                if d.sin() < 0. {
                    [0x568064, 0x86A364, 0xA0AA65][k as usize % 3]
                } else {
                    [0x29544E, 0x407059, 0x42735B][k as usize % 3]
                },
            );
        }
        if j % 5 == 1 {
            p.glow(
                [a - 0.035 * rad * s, b - 0.048 * rad * s],
                [rad * s / 1.8, rad * s * 0.53],
                0xB6BBAC,
                0.48,
            );
        }
    }
}

pub(super) fn park_background(p: &mut Painting) {
    let c = view();
    p.wash(|uv, _| {
        if let Some(([x, _, z], _)) = c.plane(uv, 1, 0.) {
            let path = 1. - smooth(0.67, 1.04, (z - curve(x)).abs());
            let grain = noise(x * 27., z * 23.) * 0.17 + noise(x * 5.4, z * 4.2) * 0.20;
            let sun =
                (1. - smooth(0.45, 7.3, ((x + 1.6).powi(2) + (z - 3.22).powi(2)).sqrt())) * 0.39;
            let base = mix(tint(0x1C4E46), tint(0x5D905D), 0.29 + sun + grain);
            mix(base, tint(0xB69A82), path * (0.79 + 0.17 * grain))
        } else {
            let [x, y] = uv;
            let sun =
                (1. - smooth(
                    0.04,
                    0.79,
                    ((x - 0.27).powi(2) * 1.4 + (y - 0.23).powi(2)).sqrt(),
                )) * 0.67;
            mix(
                tint(0x7F99BA),
                tint(0xFFC19B),
                sun + smooth(0.05, 0.56, y) * 0.18,
            )
        }
    });
    let far = [0.20, 0.235];
    p.glow(far, [0.30, 0.30], 0xF2C6AE, 0.45);
    p.oval(far, [0.038, 0.060], 0xEDADAC);
    for i in 0..30 {
        let a = i as f32 * 0.036;
        let h = 0.042 + 0.11 * hash(i, 19);
        p.rect(
            [a, 0.372 - h, a + 0.038, 0.372],
            [0x9F8C91, 0x9C939E, 0x9B9392][i as usize % 3],
        );
        for j in 0..3 {
            p.rect(
                [
                    a + 0.006 + j as f32 * 0.011,
                    0.39 - h,
                    a + 0.010 + j as f32 * 0.011,
                    0.396 - h,
                ],
                0xFDE1BB,
            );
        }
    }
    for i in 0..12 {
        let x = (i as f32 - 5.) * 2.85 + (hash(i, 42) - 0.5) * 1.58;
        tree(
            p,
            c,
            x,
            17.4 + 3.1 * hash(i, 39),
            2.65 + 0.79 * hash(i, 40),
            i + 11,
        );
    }
    for (x, z, h, seed) in [(-4.83, 6.65, 3.92, 67), (5.16, 8.73, 4.35, 81)] {
        tree(p, c, x, z, h, seed);
    }
    for i in 0..900 {
        let x = -5.4 + 10.9 * hash(i, 81);
        let z = 0.2 + 9.4 * hash(i, 82);
        if (z - curve(x)).abs() < 0.89 {
            continue;
        }
        let h = 0.013 + 0.069 * hash(i, 83);
        c.line(
            p,
            [x, 0., z],
            [x + 0.031, h, z + 0.022],
            0.009,
            [0x578655, 0x86994F, 0x447258, 0x839761][i as usize % 4],
        );
    }
    for (x, z) in [(3.2, 7.8), (-4.8, 8.0)] {
        c.floor(p, [x - 0.90, z - 0.21, x + 0.90, z + 0.26], 0.50, 0xB69A76);
        c.plate(p, x - 0.90, 0.597, z + 0.23, 1.80, 0.35, 0xBB9976);
        for j in 0..3 {
            let h = 0.596 + j as f32 * 0.115;
            c.line(
                p,
                [x - 0.89, h, z + 0.22],
                [x + 0.89, h, z + 0.22],
                0.014,
                0x57443B,
            );
        }
        for at in [x - 0.69, x + 0.69] {
            c.line(
                p,
                [at, 0.012, z - 0.08],
                [at, 0.49, z - 0.08],
                0.047,
                0x647D78,
            );
            c.line(
                p,
                [at, 0.014, z + 0.25],
                [at, 0.85, z + 0.25],
                0.041,
                0x6C847C,
            );
        }
    }
}

fn bloom(p: &mut Painting, c: Camera, x: f32, z: f32, h: f32, sway: f32, color: u32) {
    let q = |a: f32| [x + sway * a * a, h * a, z + 0.012 * a];
    c.line(p, q(0.), q(0.50), 0.016, 0x769654);
    c.line(p, q(0.50), q(1.), 0.015, 0x8CAA63);
    let [x, y] = c.point(q(1.));
    let s = c.scale(q(1.));
    for petal in 0..6 {
        let a = petal as f32 * std::f32::consts::TAU / 6.;
        p.oval(
            [x + a.cos() * s * 0.022, y + a.sin() * s * 0.023],
            [s * 0.011, s * 0.020],
            color,
        );
    }
    p.oval([x, y], [s * 0.014, s * 0.017], 0xC18F56);
}

type Pt = [f32; 2];
fn lerp(a: Pt, b: Pt, u: f32) -> Pt {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}
// Solve the intersection of two spheres. The elbow pole points down
// and slightly toward the viewer when the hand comes back across the coat.
fn bent_arm(a: Pt, b: Pt, side: f32, forward: f32) -> Pt {
    let v = [(b[0] - a[0]) * 1.7, b[1] - a[1], forward];
    let dot = |u: [f32; 3], w: [f32; 3]| u[0] * w[0] + u[1] * w[1] + u[2] * w[2];
    let d2 = dot(v, v).max(0.00001);
    let pole = [-0.57 * side, 1., 0.54];
    let offset = dot(pole, v) / d2;
    let ortho = std::array::from_fn(|i| pole[i] - offset * v[i]);
    let along = (d2 + 0.161_f32.powi(2) - 0.174_f32.powi(2)) / (2. * d2);
    let r =
        ((0.161_f32.powi(2) - along * along * d2).max(0.) / dot(ortho, ortho).max(0.00001)).sqrt();
    [
        a[0] + (along * v[0] + r * ortho[0]) / 1.7,
        a[1] + along * v[1] + r * ortho[1],
    ]
}

fn arm(p: &mut Painting, shoulder: Pt, hand: Pt, right: bool, depth: f32) {
    let dir = if right { 1. } else { -1. };
    let elbow = bent_arm(shoulder, hand, dir, depth);
    let (upper, lower, seam, skin) = if right {
        (0xB85E30, 0xEA8E37, 0xF9BD60, 0xF1AC80)
    } else {
        (0xA92E48, 0xCA4257, 0xED6A6A, 0xEAA07B)
    };
    let cuff = lerp(elbow, hand, 0.735);
    p.line(shoulder, elbow, 0.033, upper);
    let side_light = |q: Pt| [q[0] - 0.006 * dir, q[1] - 0.005];
    p.line(
        side_light(shoulder),
        side_light(lerp(shoulder, elbow, 0.91)),
        0.022,
        if right { 0xD87530 } else { 0xC23D54 },
    );
    p.line(elbow, cuff, 0.028, lower);
    p.line(
        lerp(elbow, cuff, 0.19),
        lerp(elbow, cuff, 0.77),
        0.019,
        if right { 0xF39B3D } else { 0xD94B57 },
    );
    p.line(cuff, hand, 0.016, skin);
    let dx = (hand[0] - elbow[0]) * 1.7;
    let dy = hand[1] - elbow[1];
    let k = 0.026 / dx.hypot(dy).max(0.001);
    let ends = |s: f32| [cuff[0] - s * dy * k / 1.7, cuff[1] + s * dx * k];
    p.line(ends(-1.), ends(1.), 0.0065, seam);
    p.oval(hand, [0.012, 0.020], skin);
    p.line(
        [hand[0] - dir * 0.009, hand[1] - 0.006],
        [hand[0] + dir * 0.003, hand[1] - 0.017],
        0.007,
        0xF7BC8C,
    );
}

fn child_head(p: &mut Painting, center: Pt, turn: f32, cap: bool, t: f32) {
    let dir = if cap { 1. } else { -1. };
    let (sn, cs) = turn.sin_cos();
    let q = |x: f32, y: f32| {
        [
            center[0] + dir * (x * cs - y * sn) / 1.7,
            center[1] + x * sn + y * cs,
        ]
    };
    let hair = if cap { 0x502F30 } else { 0x402D3B };
    if !cap {
        p.oval(q(-0.081, -0.018), [0.031, 0.048], hair);
        let swing = 0.018 * (2.35 * t).sin();
        p.polygon(
            &[
                q(-0.07, -0.029),
                q(-0.124, -0.007),
                q(-0.146 + swing, 0.071),
                q(-0.184 + swing, 0.101),
                q(-0.112 + swing, 0.103),
                q(-0.070, 0.076),
            ],
            hair,
        );
        p.oval(q(-0.096, -0.027), [0.010, 0.015], 0xE17A58);
        p.line(
            q(-0.132 + swing, 0.056),
            q(-0.144 + swing, 0.08),
            0.004,
            0x76505A,
        );
    }
    p.oval(q(-0.016, -0.024), [0.045, 0.069], hair);
    p.polygon(
        &[
            q(-0.052, -0.027),
            q(0.036, -0.065),
            q(0.081, -0.036),
            q(0.084, -0.006),
            q(0.097, 0.016),
            q(0.084, 0.021),
            q(0.074, 0.055),
            q(0.047, 0.076),
            q(-0.003, 0.073),
            q(-0.051, 0.047),
        ],
        0xE8A07A,
    );
    p.polygon(
        &[
            q(-0.014, -0.045),
            q(0.059, -0.049),
            q(0.079, -0.027),
            q(0.082, -0.004),
            q(0.092, 0.015),
            q(0.07, 0.049),
            q(0.037, 0.069),
            q(0.002, 0.053),
        ],
        0xF5BA8B,
    );
    p.polygon(
        &[
            q(-0.08, -0.034),
            q(-0.028, -0.078),
            q(0.045, -0.078),
            q(0.082, -0.04),
            q(0.071, -0.018),
            q(0.049, -0.034),
            q(0.035, -0.014),
            q(0.023, -0.033),
            q(-0.018, 0.011),
            q(-0.044, 0.041),
        ],
        hair,
    );
    p.oval(q(-0.026, 0.017), [0.012, 0.02], 0xE8A078);
    p.oval(q(-0.025, 0.017), [0.005, 0.009], 0xC47761);
    p.oval(q(0.039, 0.031), [0.010, 0.008], 0xEB8F74);
    let blink = 1. - 0.87 * (1. - smooth(0.012, 0.11, (t - if cap { 5.7 } else { 7.1 }).abs()));
    p.oval(q(0.059, 0.005), [0.0044, 0.010 * blink], 0x292537);
    if blink > 0.6 {
        p.oval(q(0.061, 0.001), [0.0017, 0.0026], 0xFFF2D4);
    }
    p.line(q(0.042, -0.015), q(0.064, -0.018), 0.0024, 0x67322F);
    p.line(q(0.051, 0.036), q(0.059, 0.041), 0.002, 0x974644);
    p.line(q(0.059, 0.041), q(0.072, 0.038), 0.002, 0x974644);
    if cap {
        p.oval(q(-0.017, -0.061), [0.057, 0.057], 0x246079);
        p.polygon(
            &[
                q(-0.115, -0.042),
                q(-0.065, -0.103),
                q(-0.012, -0.116),
                q(0.012, -0.046),
            ],
            0x397F93,
        );
        p.line(q(-0.10, -0.033), q(0.128, -0.051), 0.010, 0x163850);
        p.line(q(0.064, -0.052), q(0.127, -0.056), 0.006, 0x579CAB);
        p.line(q(-0.035, -0.114), q(0.004, -0.093), 0.0027, 0x5993A4);
        p.line(q(0.004, -0.093), q(0.013, -0.054), 0.002, 0x5993A4);
        p.oval(q(-0.035, -0.116), [0.005, 0.006], 0xECBA70);
        p.oval(q(0.046, -0.076), [0.009, 0.014], 0xF6DBA3);
    } else {
        p.line(q(-0.05, -0.066), q(-0.018, -0.028), 0.005, 0xF4B750);
        p.line(q(-0.068, -0.05), q(-0.04, -0.016), 0.003, 0xE6844D);
    }
}
fn shoe(p: &mut Painting, x: f32, y: f32, dir: f32) {
    let q = |u: f32, v: f32| [x + dir * u / 1.7, y + v];
    p.polygon(
        &[
            q(-0.038, -0.051),
            q(0.031, -0.051),
            q(0.051, -0.032),
            q(0.09, -0.026),
            q(0.105, -0.009),
            q(0.096, 0.),
            q(-0.038, 0.),
        ],
        0x263346,
    );
    p.line(q(-0.035, -0.004), q(0.099, -0.004), 0.006, 0xF3E2C1);
    for j in 0..3 {
        let d = j as f32 * 0.012;
        p.line(
            q(0.026 + d, -0.037 + d * 0.47),
            q(0.019 + d, -0.032 + d * 0.47),
            0.0028,
            0xF2D9B6,
        );
    }
}
fn daisy(p: &mut Painting, xy: Pt, angle: f32, r: f32, ink: u32) {
    for j in 0..8 {
        let a = j as f32 * std::f32::consts::TAU / 8. + angle;
        p.line(
            xy,
            [xy[0] + r * 0.51 * a.cos(), xy[1] + r * 0.81 * a.sin()],
            r * 0.29,
            ink,
        );
    }
    p.oval(xy, [0.198 * r, 0.33 * r], 0xF9B843);
}

pub(super) fn park(p: &mut Painting, t: f32) {
    let c = view();
    let gust = |x: f32| 0.017 * (t * 2.37 - x * 8.).sin() + 0.008 * (t * 3.7 + x * 5.).sin();
    // Two pairs of swifts arc through the gap above the path.
    for i in 0..4 {
        let x = 0.96 - 0.09 * t + 0.082 * i as f32;
        let y = 0.16 + 0.041 * (x * 7. + i as f32).sin() + 0.03 * (i % 2) as f32;
        let lift = 0.012 * (t * 9.4 + i as f32).sin();
        for d in [-1., 1.] {
            p.line([x, y], [x + 0.008 * d, y - 0.007], 0.0026, 0x434259);
            p.line(
                [x + 0.008 * d, y - 0.007],
                [x + d * 0.019, y - lift],
                0.0019,
                0x434259,
            );
        }
    }
    let flower = [0.467, 0.700];
    let reach = smooth(0.44, 3.54, t);
    let up = smooth(3.54, 6.52, t);
    let pass = smooth(6.52, 7.88, t);
    let tuck = smooth(8.06, 10.94, t);
    let lean = reach - up;
    // Rotate a fixed-length torso around the planted hip. In the bent
    // pose the chest stays clear of the front knee.
    let hip = [0.288, 0.622];
    let pitch = 0.36 + 0.42 * lean - 0.085 * up;
    let (sn, cs) = pitch.sin_cos();
    let body = |across: f32, height: f32| {
        [
            hip[0] + (across * cs + height * sn) / 1.7,
            hip[1] + across * sn - height * cs,
        ]
    };
    let shoulder = body(0.013, 0.224);
    let wrist = lerp(
        lerp(lerp([0.403, 0.590], flower, reach), [0.487, 0.476], up),
        [0.412, 0.599],
        pass,
    );
    let receive = lerp(
        lerp([0.586, 0.56], [0.49, 0.442], smooth(4.78, 6.52, t)),
        [0.629, 0.547],
        tuck,
    );
    let release = smooth(10.94, 11.98, t);
    let mut girl = lerp(receive, [0.672, 0.666], release);
    girl[0] += 0.026 * (release * std::f32::consts::PI).sin();
    girl[1] -= 0.034 * (release * std::f32::consts::PI).sin();
    let pocket = [0.631, 0.547];
    p.glow([0.326, 0.844], [0.195, 0.065], 0x153D3A, 0.86);
    p.glow([0.663, 0.821], [0.146, 0.046], 0x173E37, 0.80);
    // Standing child. The far arm, neck and legs are drawn behind the coat.
    // The rear shoe is set back and seen almost end-on. Both cuffs
    // wrap across the local calf axis rather than covering the ankle.
    for (hip, ankle, floor, facing, ink) in [
        (0.672, 0.685, 0.814, -0.67, 0x3B334F),
        (0.625, 0.604, 0.836, -1.0, 0x554266),
    ] {
        let a = [hip, 0.596];
        let b = [ankle, floor - 0.037];
        let strip = |lo, hi, r: f32| {
            let [u, v] = lerp(a, b, lo);
            let [x, y] = lerp(a, b, hi);
            [[u - r, v], [u + r, v], [x + r, y], [x - r, y]]
        };
        let [u, v] = lerp(a, b, 0.44);
        p.polygon(
            &[
                [a[0] - 0.019, a[1]],
                [a[0] + 0.021, a[1]],
                [u + 0.017, v],
                [b[0] + 0.012, b[1]],
                [b[0] - 0.012, b[1]],
                [u - 0.018, v],
            ],
            ink,
        );
        p.line(
            [u - 0.012, v - 0.014],
            [u + 0.003, v - 0.004],
            0.0026,
            0x765371,
        );
        p.polygon(&strip(0.69, 1., 0.015), 0xE9D3BB);
        p.polygon(&strip(0.68, 0.75, 0.017), 0xB84C59);
        shoe(p, ankle, floor, facing);
    }
    let nod = 0.21 + 0.32 * smooth(0., 2.8, t) - 0.44 * up + 0.3 * tuck;
    p.line([0.629, 0.375], [0.594, 0.61], 0.031, 0x8C3445);
    p.oval([0.594, 0.627], [0.013, 0.025], 0xD9936C);
    p.line([0.641, 0.284], [0.642, 0.356], 0.037, 0xDB8A65);
    p.polygon(
        &[
            [0.606, 0.33],
            [0.666, 0.318],
            [0.7, 0.359],
            [0.693, 0.47],
            [0.728, 0.628],
            [0.692, 0.649],
            [0.628, 0.66],
            [0.576, 0.634],
            [0.6, 0.463],
        ],
        0xAC354E,
    );
    p.polygon(
        &[
            [0.611, 0.345],
            [0.66, 0.323],
            [0.675, 0.474],
            [0.691, 0.628],
            [0.589, 0.628],
        ],
        0xDB5260,
    );
    p.polygon(&[[0.681, 0.463], [0.712, 0.62], [0.688, 0.637]], 0x892D47);
    p.line([0.609, 0.401], [0.587, 0.616], 0.0032, 0xF58273);
    p.line([0.587, 0.626], [0.631, 0.641], 0.0026, 0xF08270);
    p.line([0.631, 0.641], [0.688, 0.633], 0.0026, 0xF08270);
    p.line([0.631, 0.352], [0.616, 0.631], 0.004, 0x7C3444);
    for i in 0..4 {
        p.oval(
            [0.632 - i as f32 * 0.003, 0.39 + i as f32 * 0.055],
            [0.004, 0.006],
            0xFFCE8D,
        );
    }
    p.polygon(
        &[
            [0.605, 0.33],
            [0.629, 0.349],
            [0.66, 0.318],
            [0.679, 0.347],
            [0.649, 0.38],
            [0.627, 0.353],
            [0.609, 0.381],
        ],
        0xF8DDBC,
    );
    child_head(p, [0.63 - 0.022 * nod, 0.235 + 0.036 * nod], nod, false, t);
    // The planted foot belongs to the raised knee. The other shin lies
    // along the grass, with its heel raised and the toe flexed underneath.
    p.glow([0.304, 0.834], [0.155, 0.024], 0x173B34, 0.78);
    p.polygon(
        &[
            [0.276, 0.6],
            [0.315, 0.582],
            [0.389, 0.555],
            [0.404, 0.558],
            [0.417, 0.574],
            [0.42, 0.60],
            [0.412, 0.799],
            [0.369, 0.799],
            [0.369, 0.66],
            [0.300, 0.693],
        ],
        0x243D59,
    );
    p.polygon(
        &[
            [0.315, 0.608],
            [0.392, 0.568],
            [0.41, 0.581],
            [0.407, 0.683],
            [0.397, 0.644],
            [0.391, 0.609],
            [0.343, 0.647],
        ],
        0x416380,
    );
    p.line([0.373, 0.767], [0.411, 0.772], 0.009, 0x6C8392);
    shoe(p, 0.392, 0.821, 1.);
    // The sneaker seen from the outside, including the upturned sole.
    p.polygon(
        &[
            [0.231, 0.759],
            [0.212, 0.735],
            [0.181, 0.714],
            [0.165, 0.716],
            [0.164, 0.767],
            [0.172, 0.82],
            [0.186, 0.838],
            [0.209, 0.838],
            [0.21, 0.819],
            [0.202, 0.79],
            [0.224, 0.794],
        ],
        0x1D3048,
    );
    p.polygon(
        &[
            [0.165, 0.715],
            [0.17, 0.716],
            [0.176, 0.774],
            [0.189, 0.824],
            [0.208, 0.829],
            [0.209, 0.84],
            [0.182, 0.84],
            [0.165, 0.786],
            [0.159, 0.725],
        ],
        0xEEE3C8,
    );
    for k in 0..3 {
        let y = 0.779 + 0.013 * k as f32;
        p.line([0.191, y], [0.201, y - 0.008], 0.0023, 0xC3D0C9);
    }
    p.polygon(
        &[
            [0.254, 0.601],
            [0.308, 0.591],
            [0.324, 0.668],
            [0.333, 0.788],
            [0.328, 0.815],
            [0.31, 0.833],
            [0.275, 0.833],
            [0.207, 0.797],
            [0.212, 0.735],
            [0.27, 0.753],
            [0.255, 0.707],
        ],
        0x2C4E70,
    );
    p.polygon(
        &[
            [0.259, 0.642],
            [0.301, 0.631],
            [0.315, 0.726],
            [0.319, 0.782],
            [0.310, 0.799],
            [0.284, 0.796],
            [0.217, 0.771],
            [0.219, 0.747],
            [0.283, 0.764],
        ],
        0x41698A,
    );
    p.line([0.222, 0.748], [0.216, 0.795], 0.006, 0x7694A1);
    p.line([0.274, 0.732], [0.305, 0.758], 0.003, 0x213F5B);
    p.line([0.276, 0.747], [0.297, 0.764], 0.0025, 0x233F58);
    // Far hand steadies the raised leg. Its elbow remains behind the coat.
    let brace = [0.394, 0.561];
    let far = body(0.04, 0.206);
    let far_elbow = bent_arm(far, brace, 1., -0.14 - 0.092 * lean);
    p.line(far, far_elbow, 0.025, 0xAA4E2C);
    p.line(far_elbow, brace, 0.024, 0xBB672F);
    p.line([0.388, 0.56], [0.409, 0.571], 0.014, 0xD78A60);
    p.line(body(0.018, 0.215), body(0.027, 0.292), 0.032, 0xD68862);
    // A short hooded jacket, hem above the thigh. Folds follow the ribs.
    p.polygon(
        &[
            body(-0.081, -0.009),
            body(-0.087, 0.039),
            body(-0.073, 0.169),
            body(-0.053, 0.227),
            body(-0.012, 0.263),
            body(0.049, 0.249),
            body(0.072, 0.212),
            body(0.078, 0.131),
            body(0.064, 0.064),
            body(0.074, 0.004),
            body(0.034, -0.016),
            body(-0.039, -0.02),
        ],
        0xBC582D,
    );
    p.polygon(
        &[
            body(-0.074, 0.006),
            body(-0.074, 0.109),
            body(-0.057, 0.205),
            body(-0.015, 0.251),
            body(0.045, 0.237),
            body(0.062, 0.192),
            body(0.061, 0.091),
            body(0.041, 0.057),
            body(0.067, 0.024),
            body(0.026, 0.003),
        ],
        0xEC9035,
    );
    p.polygon(
        &[
            body(-0.062, 0.191),
            body(-0.099, 0.225),
            body(-0.08, 0.276),
            body(-0.035, 0.283),
            body(0.035, 0.246),
            body(0.012, 0.211),
        ],
        0xAD4B29,
    );
    p.polygon(
        &[
            body(-0.081, 0.224),
            body(-0.075, 0.263),
            body(-0.038, 0.272),
            body(0.024, 0.245),
            body(-0.034, 0.242),
        ],
        0xFFB552,
    );
    p.line(body(-0.07, 0.013), body(0.059, 0.011), 0.006, 0xF9B459);
    p.line(body(-0.067, 0.069), body(-0.029, 0.029), 0.004, 0xBF612B);
    p.line(body(-0.063, 0.086), body(-0.041, 0.059), 0.0031, 0xD57329);
    p.line(body(0.05, 0.236), body(0.074, 0.153), 0.0031, 0xFFDC94);
    let head = body(0.037, 0.337);
    child_head(p, head, 0.22 + lean * 0.44 - up * 0.32, true, t);
    arm(p, shoulder, wrist, true, 0.05 + 0.022 * lean);
    // The giver holds the lower stem and the receiver takes the upper
    // part. At contact these anchors describe exactly the same flower.
    let grip = if t < 3.54 {
        flower
    } else if t < 6.52 {
        wrist
    } else {
        [
            receive[0] - 0.003 * (1. - tuck),
            receive[1] + 0.034 * (1. - tuck),
        ]
    };
    let top = [
        grip[0] + 0.007 + 0.014 * up - 0.018 * tuck,
        grip[1] - 0.068 - 0.042 * up + 0.078 * tuck,
    ];
    let root = [0.461, 0.82];
    p.line(
        root,
        lerp(flower, [0.464, 0.741], smooth(3.54, 4.14, t)),
        0.005,
        0x356A40,
    );
    let pivot = if t < 6.52 {
        [grip[0] + 0.003, grip[1] - 0.034]
    } else {
        receive
    };
    p.line(grip, pivot, 0.004, 0x336331);
    p.line(pivot, top, 0.004, 0x336331);
    if t < 6.52 + 0.2 {
        p.oval([wrist[0], wrist[1] - 0.002], [0.008, 0.006], 0xF3B289);
    }

    daisy(p, top, 0.1 * t, 0.037 - 0.011 * tuck, 0xFFF2C9);
    p.polygon(
        &[
            [pocket[0] - 0.024, pocket[1] - 0.008],
            [0.666, 0.534],
            [0.664, 0.59],
            [0.638, 0.608],
            [0.613, 0.593],
        ],
        0x983049,
    );
    p.line([0.618, 0.584], [0.638, 0.597], 0.0022, 0xD46963);
    p.line([0.638, 0.597], [0.659, 0.582], 0.0022, 0xD46963);
    p.line([0.607, 0.539], [0.666, 0.534], 0.006, 0xF07865);
    arm(
        p,
        [0.66, 0.372],
        girl,
        false,
        0.058 + 0.062 * tuck - 0.09 * release,
    );
    for i in 0..28 {
        let x = -1.98 + 3.89 * hash(i, 97);
        let z = 0.87 + 0.76 * hash(i, 98);
        let [sx, sy] = c.point([x, 0.16, z]);
        if (x + 0.12).abs() < 0.25
            || ((0.158..0.457).contains(&sx) || (0.529..0.73).contains(&sx))
                && (0.70..0.88).contains(&sy)
        {
            continue;
        }
        bloom(
            p,
            c,
            x,
            z,
            0.084 + 0.125 * hash(i, 99),
            gust(x) + 0.031 * (hash(i, 100) - 0.5),
            [0xF1BB62, 0xE76858, 0xFFE9C9, 0xD3799A][i as usize % 4],
        );
    }
}
