use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::Painting;
use super::camera::{Camera, Vec3, mix3};

const NEAR: Vec3 = [2.62, 0., 1.05];
const FAR: Vec3 = [-3.70, 0., 6.85];

fn view() -> Camera {
    Camera::new([0., 3.27, -3.33], [0., 0.02, 3.71], 1.39)
}

fn wave(x: f32, z: f32, t: f32) -> f32 {
    (x * 4.8 + z * 2.2 - t * 5.2).sin() * 0.028 + (x * 8.6 - z * 4.3 - t * 6.7).sin() * 0.010
}

fn rail_height(u: f32, t: f32) -> f32 {
    let curve = (u.clamp(0., 1.) * std::f32::consts::PI).sin();
    0.79 - 0.49 * curve + 0.023 * (t * 2.7 + u * 5.).sin() * curve
}

fn mesh(u: f32, depth: f32, t: f32) -> Vec3 {
    let [x, _, z] = mix3(NEAR, FAR, u);
    let load = (u.clamp(0., 1.) * std::f32::consts::PI).sin();
    let x = x + load * (0.25 + 0.59 * depth + (t * 1.75 + u * 7.).sin() * 0.045);
    let z = z + load * depth * (0.18 + (u * 10. - t * 1.8).sin() * 0.10);
    let y = rail_height(u, t) - depth * 1.78;
    [x, if y >= 0. { y } else { 0.72 * y }, z]
}

fn surface(u: f32, t: f32) -> Vec3 {
    let depth = rail_height(u, t) / 1.78;
    let [x, _, z] = mesh(u, depth, t);
    [x, 0.023 + wave(x, z, t), z]
}

fn pile(p: &mut Painting, cam: Camera, [x, _, z]: Vec3, near: bool, t: f32) {
    let foot = cam.point([x, 0.015, z]);
    let s = cam.scale([x, 0., z]);
    p.glow(foot, [0.81 * s / 1.7, 0.20 * s], 0x156D65, 0.76);
    // The pile continues down to the bottom rope. Water attenuates
    // both the wood and the tie instead of leaving free ends below it.
    cam.translucent(
        p,
        [
            [x - 0.11, 0., z],
            [x + 0.12, 0., z],
            [x + 0.11, -0.81, z],
            [x - 0.105, -0.81, z],
        ],
        0x285657,
        0.61,
    );
    let anchor = mesh(if near { 0. } else { 1. }, 1., t);
    cam.line(p, anchor, [x, 0., z], 0.014, 0x53817B);
    cam.line(
        p,
        [x - 0.107, anchor[1], z],
        [x + 0.117, anchor[1], z],
        0.019,
        0x63877D,
    );
    let outline = [
        [x - 0.11, 0., z],
        [x + 0.12, 0., z],
        [x + 0.12, 0.77, z],
        [x - 0.10, 0.78, z],
    ];
    cam.polygon(p, outline, 0x9B6553);
    cam.polygon(
        p,
        [
            [x - 0.10, 0., z],
            [x - 0.002, 0., z],
            [x, 0.78, z],
            [x - 0.10, 0.78, z],
        ],
        0xCF9C68,
    );
    cam.polygon(
        p,
        [
            [x - 0.10, 0.78, z],
            [x + 0.12, 0.77, z],
            [x + 0.09, 0.79, z + 0.19],
            [x - 0.11, 0.79, z + 0.19],
        ],
        0xE2B07A,
    );
    cam.polygon(
        p,
        [
            [x + 0.12, 0., z],
            [x + 0.10, 0., z + 0.20],
            [x + 0.09, 0.79, z + 0.19],
            [x + 0.12, 0.77, z],
        ],
        0x724C51,
    );
    for o in [-0.071, -0.030, 0.037, 0.079] {
        cam.line(
            p,
            [x + o, 0.04, z - 0.003],
            [x + o + 0.012, 0.73, z - 0.003],
            0.008,
            0x966B56,
        );
    }
    cam.line(
        p,
        [x - 0.108, 0.076, z - 0.01],
        [x + 0.119, 0.076, z - 0.01],
        0.029,
        0x6E554D,
    );
    for i in 0..2 {
        let r = 0.194 + i as f32 * 0.151 + 0.039 * (t * 3.1 + i as f32).sin();
        let q = |j: f32| {
            let a = 0.13 + 2.86 * j / 18.;
            [x + r * a.cos(), 0.012, z - r * 0.53 * a.sin()]
        };
        for j in 0..18 {
            cam.line(
                p,
                q(j as f32),
                q((j + 1) as f32),
                0.008,
                if i == 0 { 0x86BCAB } else { 0x609F97 },
            );
        }
    }
}

fn plastic(p: &mut Painting, cam: Camera, t: f32) {
    let run = smooth(0., 4.35, t);
    let along = 0.47 - 0.60 * smooth(6.7, 11.86, t);
    let drift = (t - 11.86).max(0.);
    let [x, y, z] = surface(along, t);
    let head = [
        x - 3.78 * (1. - run) + 0.87 * drift,
        y,
        z - 0.15 * (1. - run) - 0.07 - 0.34 * drift - 0.49 * (1. - smooth(0., 0.20, along.abs())),
    ];
    let load = smooth(3.9, 4.7, t) * (1. - smooth(7.7, 10.6, t));
    let point = |u: f32, v: f32| {
        let length = 1.83 - 0.37 * load;
        let x = head[0] - u * length - v * 0.26;
        let z = head[2]
            + u * 0.15
            + v * (1.13 + 0.05 * load)
            + u * u * (t * 3.65 - u * 5.1).sin() * (0.26 - 0.11 * load);
        [
            x,
            0.026 + wave(x, z, t) + u * (0.033 + (v * 6. + t * 4. + u * 9.).sin() * 0.030),
            z,
        ]
    };
    // A folded scrap of cellophane. A travelling bend separates the
    // two trailing corners into a tail without drawing a literal fish.
    let rim = [
        point(0., 0.),
        point(0.096, -0.18),
        point(0.25, -0.293),
        point(0.42, -0.30),
        point(0.63, -0.207),
        point(0.815, -0.064),
        point(1.09, -0.345),
        point(1.013, 0.002),
        point(1.105, 0.34),
        point(0.811, 0.071),
        point(0.618, 0.199),
        point(0.42, 0.317),
        point(0.236, 0.273),
        point(0.082, 0.169),
    ];
    cam.translucent(p, rim, 0xF32C59, 0.81);
    for side in [-1., 1.] {
        cam.translucent(
            p,
            [
                point(0.09, 0.),
                point(0.41, side * 0.3),
                point(0.63, side * 0.173),
                point(0.82, 0.),
            ],
            if side < 0. { 0xB41144 } else { 0xFF7662 },
            0.68,
        );
        cam.translucent(
            p,
            [
                point(0.34, 0.),
                point(0.59, side * 0.41),
                point(0.53, side * 0.064),
            ],
            0xFE637B,
            0.55,
        );
        cam.line(
            p,
            point(0.83, 0.),
            point(1.073, 0.284 * side),
            0.013,
            0xFF9C93,
        );
    }
    for i in 0..rim.len() {
        cam.line(p, rim[i], rim[(i + 1) % rim.len()], 0.01, 0xFE9794);
    }
    for (a, b) in [(0.064, 0.27), (0.29, 0.54), (0.55, 0.82)] {
        cam.line(p, point(a, 0.), point(b, 0.), 0.015, 0xFFB098);
    }
}

fn bank(p: &mut Painting, cam: Camera, t: f32) {
    // Reflections fall below the same stones that occlude the waterline.
    for i in 0..72 {
        let x = -8. + i as f32 * 0.23;
        let z = 8.40 + 0.42 * (x * 1.83).sin() + 0.20 * hash(i, 5);
        let h = 0.11 + 0.32 * hash(i, 14);
        let s = cam.scale([x, 0., z]);
        let xy = cam.point([x, 0., z]);
        p.glow(xy, [0.58 * s, 0.88 * s], 0x143B40, 0.80);
        let q = cam.point([x, h * 0.25, z]);
        p.oval(
            q,
            [s * h * 0.92, s * h * 0.70],
            [0x454954, 0x746663, 0x675E61, 0x525E5E][i as usize % 4],
        );
        p.glow(
            [q[0], q[1] - 0.38 * s * h],
            [0.91 * s * h, 0.44 * s * h],
            0xD6BCA7,
            0.65,
        );
        if i % 7 < 4 {
            for j in 0..11 {
                let ht = 0.23 + hash(i, j + 48) * 1.02;
                let tip = x + 0.78 * (hash(i, j + 12) - 0.5) + 0.09 * (t * 2.3 + x).sin();
                let a = [x + 0.11 * hash(i, j), 0.03, z - 0.18];
                let mid = [x + (tip - x) * 0.31, ht * 0.71, z - 0.17];
                let b = [tip, ht, z - 0.16];
                let ink = [0x4A7855, 0x748C63, 0xB4B07D, 0x335D50][j as usize % 4];
                cam.line(p, a, mid, 0.016, ink);
                cam.line(p, mid, b, 0.011, ink);
                if j % 5 == 1 {
                    cam.line(p, b, [tip + 0.026, ht + 0.19, z - 0.16], 0.032, 0x905E51);
                }
            }
        }
    }
}

pub(super) fn river(p: &mut Painting, t: f32) {
    let cam = view();
    p.wash(|uv, _| {
        let Some(([x, _, z], _)) = cam.plane(uv, 1, 0.) else {
            return tint(0x2F514E);
        };
        let far = 8.55 + 0.42 * (x * 1.83).sin();
        if z > far {
            return mix(
                tint(0x203D3A),
                tint(0x668169),
                noise(x * 1.6, z * 0.95) * 0.75 + noise(x * 8., z * 4.) * 0.20,
            );
        }
        let a = x - t * 0.70;
        let swell = noise(a * 0.79, z * 2.8);
        let drift = noise(a * 1.53, z * 8.9 + 1.6 * swell);
        let chop = noise(a * 4.2, z * 22. + drift * 4.);
        let glint = smooth(0.62, 0.87, drift * 0.60 + chop * 0.4);
        let shade = smooth(5.5, far, z) * noise(x * 2., drift * 2.);
        let c = mix(
            tint(0x123F48),
            tint(0x54A699),
            0.16 + swell * 0.49 + drift * 0.33 - shade,
        );
        mix(
            c,
            tint(0xC8ECE0),
            glint * 0.79 + 0.33 * smooth(0.65, 0.98, chop),
        )
    });
    bank(p, cam, t);
    // Specular streaks follow the current and flatten towards the far bank.
    for i in 0..280 {
        let z = 0.14 + hash(i, 92) * 7.82;
        let x = (hash(i, 7) * 13. + t * 0.69).rem_euclid(13.) - 6.5;
        let q = [x, 0.013, z];
        let k = cam.scale(q);
        let a = 0.46 + 0.30 * (t * 2.86 + i as f32).sin();
        p.glow(
            cam.point(q),
            [(0.026 + hash(i, 23) * 0.25) * k, 0.018 * k],
            0xD8F5E9,
            a,
        );
    }
    let rope_color = |a: Vec3, b: Vec3| {
        let y = (a[1] + b[1]) * 0.5;
        if y > 0.22 {
            0xC9D0C9
        } else if y > 0.015 {
            0xACBFB9
        } else if y > -0.24 {
            0x89B8A7
        } else if y > -0.49 {
            0x648F83
        } else {
            0x437875
        }
    };
    for col in 0..18 {
        let u = col as f32 / 18.;
        let v = (col + 1) as f32 / 18.;
        cam.translucent(
            p,
            [
                mesh(u, 0., t),
                mesh(v, 0., t),
                mesh(v, 1., t),
                mesh(u, 1., t),
            ],
            0x426C69,
            0.35,
        );
    }
    // Two families of diagonal cords share every knot. Below the
    // surface the fibres lose contrast progressively with depth.
    for col in 0..36 {
        for j in 0..12 {
            let a = col as f32 / 36.;
            let b = (col + 1) as f32 / 36.;
            let v = j as f32 / 12.;
            let w = (j + 1) as f32 / 12.;
            let (lo, hi) = if (col + j) % 2 == 0 { (a, b) } else { (b, a) };
            let start = mesh(lo, v, t);
            let end = mesh(hi, w, t);
            let ink = if start[1] < -0.18 {
                0x59988C
            } else {
                rope_color(start, end)
            };
            cam.line(
                p,
                start,
                end,
                if start[1] < 0. { 0.010 } else { 0.014 },
                ink,
            );
            if j == 11 {
                cam.line(p, mesh(a, w, t), mesh(b, w, t), 0.017, 0x457A71);
            }
        }
    }
    pile(p, cam, FAR, false, t);
    for col in 0..30 {
        let a = mesh(col as f32 / 30., 0., t);
        let b = mesh((col + 1) as f32 / 30., 0., t);
        cam.line(p, a, b, 0.026, 0xDED5BF);
        if col % 3 == 1 {
            let m = surface((col as f32 + 0.49) / 30., t);
            let s = cam.scale(m);
            let [x, y] = cam.point([m[0], m[1] + 0.044, m[2]]);
            p.oval([x, y], [0.099 * s / 1.7, 0.069 * s], 0xE39B69);
            p.oval(
                [x - 0.010 * s, y - 0.022 * s],
                [0.071 * s / 1.7, 0.034 * s],
                0xF1A588,
            );
            p.glow(
                [x + 0.04 * s, y + 0.078 * s],
                [0.27 * s / 1.7, 0.080 * s],
                0xBADACA,
                0.47,
            );
        }
    }
    pile(p, cam, NEAR, true, t);
    // The film is on the viewer's side of the net. At the near post
    // it passes over the submerged wood, not behind that underwater edge.
    plastic(p, cam, t);
    for i in 0..30 {
        let age = (hash(i, 35) + t * (0.09 + 0.09 * hash(i, 36))).fract();
        let x = -3.6 + age * 6.95;
        let z = 0.53 + 7.6 * hash(i, 38) - age * 0.40;
        let alpha = smooth(0., 0.12, age) * (1. - smooth(0.86, 1., age));
        let s = cam.scale([x, 0., z]);
        p.glow(
            cam.point([x, 0.012, z]),
            [0.15 * s, 0.030 * s],
            0xE2F0C0,
            alpha * 0.58,
        );
    }
}
