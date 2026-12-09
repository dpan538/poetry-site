use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::Painting;
use super::camera::{Camera, Vec3};
use super::interiors::letters;

const TABLE: f32 = 0.735;
const CUP: [f32; 2] = [0.52, 0.153];
const R: f32 = 0.219;
const TOP: f32 = 1.139;
const WATER: f32 = 1.046;

fn view() -> Camera {
    Camera::new([0.025, 1.52, -1.44], [0.038, 0.94, 1.26], 1.27)
}

fn plate(p: &mut Painting, c: Camera, center: Vec3, radius: [f32; 2], ink: u32) {
    let edge = std::array::from_fn::<_, 32, _>(|i| {
        let a = i as f32 * std::f32::consts::TAU / 32.;
        [
            center[0] + radius[0] * a.cos(),
            center[1],
            center[2] + radius[1] * a.sin(),
        ]
    });
    c.polygon(p, edge, ink);
}

fn cafe(p: &mut Painting, c: Camera) {
    // A recessed window above a plaster wall. Posts, sill and the
    // counter are parallel in world space, viewed from the breakfast table.
    let z = 4.36;
    p.wash(|uv, _| {
        let ([x, y, _], _) = c.plane(uv, 2, z).unwrap();
        let sky = mix(tint(0x7EA4BA), tint(0xF5D6B2), smooth(2.94, 1.43, y));
        let glass = mix(sky, tint(0xE8D6BC), 0.11 * noise(x * 5., y * 5.));
        if x < 1.37 {
            glass
        } else {
            mix(tint(0x374D54), tint(0x647A71), smooth(0.94, 2.54, y))
        }
    });
    for i in -5..2 {
        let x = i as f32 * 1.14;
        let h = 1.73 + hash(i, 6) * 0.85;
        c.plate(
            p,
            x,
            0.,
            z,
            1.14,
            h,
            [0xAC9592, 0x927F81, 0x7C818D, 0xBBAB9C][(i + 8) as usize % 4],
        );
        c.plate(p, x - 0.017, h, z, 1.17, 0.065, 0x656373);
        c.plate(p, x + 0.14, h, z, 0.14, 0.19, 0x746A72);
        for col in 0..4 {
            for j in 0..4 {
                let u = x + 0.07 + col as f32 * 0.268;
                let v = h - 0.36 - j as f32 * 0.42;
                c.plate(p, u, v, z, 0.164, 0.257, 0x526576);
                c.plate(p, u + 0.014, v + 0.115, z, 0.132, 0.117, 0xA7BEC4);
                c.plate(p, u - 0.019, v - 0.029, z, 0.20, 0.029, 0xE1CCC0);
            }
        }
    }
    for i in 0..55 {
        let x = -3.6 + hash(i, 4) * 2.12;
        let y = 1.13 + 0.56 * hash(i, 2) + 0.4 * (x + 2.18).abs();
        let s = c.scale([x, y, z]);
        p.oval(
            c.point([x, y, z]),
            [0.136 * s, 0.178 * s],
            [0x547563, 0x466459, 0x708C65, 0x839870][i as usize % 4],
        );
    }
    c.plate(p, 1.46, 0., z - 0.017, 3.6, 3.65, 0x385459);
    for x in [-3.62, -2.36, -1.10, 0.16, 1.42] {
        c.plate(p, x, 0.74, z - 0.04, 0.099, 2.9, 0x33444A);
        c.plate(p, x + 0.083, 0.74, z - 0.05, 0.024, 2.9, 0x957366);
    }
    for y in [1.01, 2.11] {
        c.plate(p, -4.88, y, z - 0.06, 6.36, 0.071, 0x3B4D50);
    }
    // A single plaster reveal sits behind the projecting wooden sill.
    c.plate(p, -4.88, 0., z - 0.078, 6.45, 1.03, 0xAC9386);
    c.plate(p, -4.88, 0.893, z - 0.083, 6.45, 0.14, 0x806860);
    c.floor(p, [-4.82, z - 0.39, 1.5, z], 1.03, 0xD6B38F);
    c.plate(p, -4.82, 0.954, z - 0.39, 6.32, 0.076, 0x85584A);
    c.plate(p, -4.82, 0.998, z - 0.392, 6.32, 0.017, 0xAF8062);
    // One terracotta pot is supported by the sill.
    let x = -1.89;
    let d = z - 0.22;
    for i in 0..11 {
        let a = i as f32 * 2.4;
        let tip = [
            x + 0.29 * a.cos(),
            1.42 + 0.17 * a.sin(),
            d + 0.086 * a.sin(),
        ];
        c.line(p, [x, 1.15, d], tip, 0.011, 0x456148);
        c.line(
            p,
            tip,
            [tip[0] + 0.081 * a.cos(), tip[1] + 0.09, tip[2]],
            0.052,
            [0x416050, 0x647D46, 0x758D5B][i % 3],
        );
    }
    c.polygon(
        p,
        [
            [x - 0.11, 1.03, d],
            [x + 0.11, 1.03, d],
            [x + 0.15, 1.235, d],
            [x - 0.15, 1.235, d],
        ],
        0xAA5941,
    );
    c.plate(p, x - 0.16, 1.195, d - 0.01, 0.32, 0.06, 0xC47856);
    c.plate(p, 1.32, 0., 3.46, 3.7, 1.08, 0x674A4E);
    for i in 0..25 {
        c.plate(p, 1.35 + i as f32 * 0.12, 0., 3.452, 0.095, 1.032, 0x986952);
    }
    c.floor(p, [1.26, 3.38, 4.95, 4.32], 1.087, 0xD5B290);
    c.plate(p, 1.26, 1.021, 3.37, 3.69, 0.067, 0xA18469);
    for y in [1.42, 1.965] {
        c.plate(p, 1.53, y, 4.03, 3., 0.059, 0xB28767);
        for j in 0..8 {
            let x = 1.65 + j as f32 * 0.292;
            let h = 0.135 + hash(j, 8) * 0.21;
            c.plate(
                p,
                x,
                y + 0.059,
                4.06,
                0.186,
                h,
                if j % 3 == 0 { 0x9A6652 } else { 0xE5D1B4 },
            );
            c.plate(p, x - 0.004, y + h + 0.05, 4.055, 0.196, 0.041, 0x6B5151);
            c.plate(p, x + 0.023, y + 0.108, 4.048, 0.135, 0.045, 0xAD855E);
        }
    }
    for x in [-2.64, 0.69] {
        c.line(p, [x, 3.7, 3.08], [x, 2.11, 3.08], 0.012, 0x392F34);
        c.polygon(
            p,
            [
                [x - 0.078, 2.13, 3.08],
                [x + 0.078, 2.13, 3.08],
                [x + 0.301, 1.92, 3.08],
                [x - 0.301, 1.92, 3.08],
            ],
            0x793F38,
        );
        plate(p, c, [x, 1.92, 3.08], [0.299, 0.225], 0xFBD197);
        p.glow(c.point([x, 1.884, 3.08]), [0.084, 0.154], 0xFFBD67, 0.43);
    }
}

fn shortcake(p: &mut Painting, c: Camera) {
    let x = -0.456;
    let z = -0.066;
    for (dy, r, color) in [
        (0.007, 0.239, 0x704F52),
        (0.019, 0.235, 0xE4D9C6),
        (0.023, 0.217, 0x719599),
        (0.025, 0.211, 0xF7EAD8),
        (0.026, 0.165, 0xE3D0C2),
    ] {
        plate(p, c, [x, TABLE + dy, z], [r, r * 0.84], color);
    }
    let at = |u: f32, h: f32, v: f32| [x + u, TABLE + 0.028 + h, z + v];
    let a = |h| at(-0.141, h, -0.044);
    let b = |h| at(0.102, h, -0.085);
    let d = |h| at(0.119, h, 0.094);
    for (lo, hi, ink, shade) in [
        (0., 0.044, 0xCA854A, 0xAA603F),
        (0.044, 0.059, 0xFFF0D0, 0xE8CAAE),
        (0.059, 0.074, 0xAD3750, 0x923342),
        (0.074, 0.113, 0xDA9551, 0xAC653D),
        (0.113, 0.139, 0xFFF2D7, 0xE7C3A8),
    ] {
        c.polygon(p, [b(lo), d(lo), d(hi), b(hi)], shade);
        c.polygon(p, [a(lo), b(lo), b(hi), a(hi)], ink);
    }
    c.polygon(p, [a(0.139), b(0.139), d(0.139)], 0xFFF2DF);
    let fruit = at(0.042, 0.177, 0.);
    let s = c.scale(fruit);
    let [u, v] = c.point(fruit);
    for j in 0..6 {
        let a = j as f32 * 1.047;
        p.oval(
            [u + 0.024 * a.cos(), v + 0.026 + 0.012 * a.sin()],
            [0.011, 0.017],
            0xFBDEBC,
        );
    }
    p.oval([u, v], [0.024 * s, 0.05 * s], 0xB42F47);
    p.glow([u - 0.006, v - 0.015], [0.018, 0.033], 0xFF9B79, 0.64);
    for j in 0..5 {
        let a = j as f32 * 1.257;
        p.line(
            [u, v - 0.033],
            [u + 0.018 * a.cos(), v - 0.038 + 0.012 * a.sin()],
            0.004,
            0x426049,
        );
    }
    for i in 0..6 {
        p.oval(
            [
                u + 0.024 * (hash(i, 7) - 0.5),
                v + 0.036 * (hash(i, 8) - 0.5),
            ],
            [0.0015, 0.0025],
            0xFFD692,
        );
    }
}

fn chapter(p: &mut Painting, c: Camera) {
    // Each half of the bound volume arches away from the gutter. The
    // print, page edges, ribbon and cover all use the same local axes.
    let at = |u: f32, v: f32, h: f32| {
        [
            -0.455 + 0.502 * u - 0.098 * (v - 0.5),
            TABLE + h,
            1.116 - 0.655 * v - 0.075 * u,
        ]
    };
    let page = |u: f32, v: f32| {
        at(
            u,
            v,
            0.062 + 0.048 * (u.abs() * std::f32::consts::PI).sin() - 0.012 * u.abs(),
        )
    };
    let bound = |l, r, top, bottom, h| {
        [
            at(l, top, h),
            at(r, top, h),
            at(r, bottom, h),
            at(l, bottom, h),
        ]
    };
    c.translucent(p, bound(-1.01, 1.08, -0.01, 1.082, 0.), 0x442C43, 0.38);
    c.polygon(p, bound(-1.035, 1.035, -0.025, 1.034, 0.015), 0x293F55);
    for side in [-1., 1.] {
        c.polygon(
            p,
            [
                at(side, 0., 0.015),
                at(side, 1., 0.015),
                page(side, 1.),
                page(side, 0.),
            ],
            0xBFA183,
        );
        for j in 0..18 {
            let a = side * j as f32 / 18.;
            let b = side * (j + 1) as f32 / 18.;
            c.polygon(
                p,
                [at(a, 1., 0.014), at(b, 1., 0.014), page(b, 1.), page(a, 1.)],
                0xCDB49A,
            );
            for k in 1..4 {
                let edge = |u: f32| {
                    at(
                        u,
                        1.,
                        0.015 + (page(u, 1.)[1] - TABLE - 0.015) * k as f32 / 4.,
                    )
                };
                c.line(p, edge(a), edge(b), 0.0024, 0xF5DFB9);
            }
            c.polygon(
                p,
                [page(a, 0.), page(b, 0.), page(b, 1.), page(a, 1.)],
                if j == 0 {
                    0xC6AD96
                } else if j < 3 {
                    0xE2CCAF
                } else if side < 0. {
                    0xF5E9D1
                } else {
                    0xFFF4DC
                },
            );
        }
        for row in 0..13 {
            if side > 0. && (row < 3 || row > 9) {
                continue;
            }
            let v = 0.105 + row as f32 * 0.063;
            for k in 0..6 {
                if (row == 9 || row == 12) && k >= 3 {
                    continue;
                }
                let u = 0.106 + 0.135 * k as f32;
                c.line(
                    p,
                    page(side * u, v),
                    page(side * (u + 0.077 + hash(k, row) * 0.041), v),
                    0.0029,
                    0x796061,
                );
            }
        }
    }
    letters(
        p,
        "XIV",
        |x, y| c.point(page(0.37 + x * 0.016, 0.098 + y * 0.017)),
        0x4F3F4A,
    );
    c.line(p, page(0., 0.01), page(0., 1.), 0.006, 0x876B56);
    c.polygon(
        p,
        [
            page(0., 0.76),
            page(0.061, 0.76),
            at(0.20, 1.12, 0.006),
            at(0.153, 1.08, 0.006),
            at(0.118, 1.13, 0.006),
        ],
        0xAC3441,
    );
}

fn teaspoon(p: &mut Painting, c: Camera) {
    // A folded linen napkin between the two saucers, and a teaspoon with
    // an oval bowl and a narrow neck, oriented along the same axis.
    let at = |x: f32, z: f32, h: f32| {
        [
            -0.037 + 0.969 * x - 0.247 * z,
            TABLE + h,
            0.021 + 0.247 * x + 0.969 * z,
        ]
    };
    for (dx, dz, h, ink) in [
        (0.01, -0.014, 0., 0x775452),
        (0., 0., 0.01, 0xE1CDB3),
        (-0.005, 0.012, 0.016, 0xF7EAD5),
    ] {
        c.polygon(
            p,
            [
                at(-0.113 + dx, -0.288 + dz, h),
                at(0.113 + dx, -0.288 + dz, h),
                at(0.113 + dx, 0.283 + dz, h),
                at(-0.113 + dx, 0.283 + dz, h),
            ],
            ink,
        );
    }
    for z in [-0.244, -0.222, 0.238] {
        c.line(
            p,
            at(-0.114, z, 0.017),
            at(0.108, z, 0.017),
            0.003,
            0x7C9C97,
        );
    }
    for (shift, y, ink) in [
        (0.008, 0.017, 0xAC9187),
        (0., 0.024, 0x575360),
        (0., 0.032, 0xB1BEC1),
    ] {
        let q = |x: f32, v: f32| at(x + shift, v, y);
        c.polygon(
            p,
            [
                q(-0.011, 0.098),
                q(-0.01, -0.06),
                q(-0.022, -0.177),
                q(-0.017, -0.201),
                q(0., -0.211),
                q(0.018, -0.2),
                q(0.023, -0.177),
                q(0.009, -0.06),
                q(0.011, 0.098),
            ],
            ink,
        );
        let rim = std::array::from_fn::<_, 28, _>(|k| {
            let a = k as f32 * std::f32::consts::TAU / 28.;
            q(
                0.052 * a.cos() * (1. + 0.19 * a.sin()),
                0.149 + 0.079 * a.sin(),
            )
        });
        c.polygon(p, rim, ink);
    }
    let bowl = std::array::from_fn::<_, 22, _>(|k| {
        let a = k as f32 * std::f32::consts::TAU / 22.;
        at(0.042 * a.cos(), 0.15 + 0.062 * a.sin(), 0.034)
    });
    c.polygon(p, bowl, 0x6B737C);
    c.line(
        p,
        at(-0.011, -0.174, 0.034),
        at(-0.005, 0.079, 0.034),
        0.0038,
        0xFFF5DC,
    );
    c.line(
        p,
        at(-0.028, 0.158, 0.035),
        at(-0.012, 0.191, 0.035),
        0.008,
        0xF8EDDA,
    );
}

pub(super) fn tea_background(p: &mut Painting) {
    let c = view();
    cafe(p, c);
    p.wash(|uv, base| {
        let Some(([x, _, z], _)) = c.plane(uv, 1, TABLE) else {
            return base;
        };
        if x.abs() > 1.62 || !(-2.40..1.47).contains(&z) {
            return base;
        }
        let grain = noise(x * 6.4, z * 13.9) * 0.17;
        let warm = smooth(0.94, -0.73, x) * 0.45;
        let shade = (z * 4.82 - 0.14 * x).rem_euclid(1.);
        let seam = smooth(0.011, 0.035, shade);
        mix(
            tint(0x88666D),
            tint(0xBC9083),
            0.17 + grain + warm * 0.46 + 0.16 * seam,
        )
    });
    c.line(
        p,
        [-1.60, TABLE, 1.47],
        [1.60, TABLE, 1.47],
        0.012,
        0xC19B93,
    );
    chapter(p, c);
    teaspoon(p, c);
    shortcake(p, c);
    plate(
        p,
        c,
        [CUP[0] + 0.021, TABLE + 0.004, CUP[1] + 0.05],
        [R * 1.63, R * 1.53],
        0x8B6C7A,
    );
    plate(
        p,
        c,
        [CUP[0], TABLE + 0.011, CUP[1]],
        [R * 1.56, R * 1.42],
        0xD6C1C1,
    );
    plate(
        p,
        c,
        [CUP[0], TABLE + 0.016, CUP[1]],
        [R * 1.41, R * 1.30],
        0xE7D5CE,
    );
    // A dark contact ring locates the clear base on the saucer.
    plate(
        p,
        c,
        [CUP[0], TABLE + 0.018, CUP[1]],
        [R * 1.045, R * 1.025],
        0xBBAB9D,
    );
    plate(
        p,
        c,
        [CUP[0], TABLE + 0.019, CUP[1]],
        [R * 0.98, R * 0.97],
        0xE2DCC7,
    );
    let curve = |a: f32| {
        [
            CUP[0] + 0.185 + 0.194 * a.sin(),
            TABLE + 0.211 + 0.123 * a.cos(),
            CUP[1] + 0.011,
        ]
    };
    // Finish a whole arc before its highlight so later segments do not
    // punch a dotted line through the reflection.
    for (dy, radius, ink) in [
        (0., 0.028, 0x8B9990),
        (0.004, 0.023, 0xC4CCC1),
        (0.014, 0.006, 0xFDF0D9),
    ] {
        let edge = |i: usize| {
            let mut q = curve(-0.08 + i as f32 * 3.23 / 40.);
            q[1] += dy;
            q
        };
        for i in 0..40 {
            c.line(p, edge(i), edge(i + 1), radius, ink);
        }
    }
}

fn along_ray(origin: Vec3, ray: Vec3, d: f32) -> Vec3 {
    std::array::from_fn(|i| origin[i] + d * ray[i])
}

fn tea_leaves(p: &mut Painting, c: Camera, t: f32) {
    // Far leaves are drawn first. The lamina opens along its central
    // vein, turns in the convection current and lies flat on settling.
    let leaves = [
        (-0.063, 0.103, 0.10, 0.42, 5.8),
        (0.071, 0.091, 1.3, -0.26, 9.3),
        (0.008, 0.048, 2.1, 0.62, 6.6),
        (-0.117, 0.002, 2.8, -0.58, 10.8),
        (0.115, -0.008, 1.56, 0.71, 7.8),
        (-0.014, -0.032, 3.8, -0.46, 12.4),
        (0.054, -0.075, 0.8, 0.30, 8.7),
        (-0.069, -0.109, 2.4, -0.15, 6.1),
    ];
    for (j, (x, z, phase, angle, end)) in leaves.into_iter().enumerate() {
        let sink = smooth(phase * 0.87, end, t);
        let floating = 1. - sink;
        let swell = smooth(0., end * 0.76, t);
        let wobble = t * 1.63 + phase;
        let length = 0.038 + 0.018 * swell + 0.006 * phase.sin();
        let width = (0.012 + 0.009 * swell) * (0.86 + 0.12 * phase.cos());
        let y = TABLE
            + 0.044
            + 0.007 * (j % 3) as f32
            + floating * (0.163 + 0.024 * phase.sin() + 0.014 * wobble.cos());
        let (sn, cs) = (angle + floating * 0.92 * (wobble * 0.83).sin()).sin_cos();
        let lean = 0.63 * floating * (wobble + 0.5).cos();
        let mid = [
            CUP[0] + x + floating * 0.022 * wobble.sin(),
            y,
            CUP[1] + z + floating * 0.017 * wobble.cos(),
        ];
        let point = |u: f32, side: f32| {
            let spine = length * u;
            let v = width * side * (1. - u * u).max(0.) * (1. - 0.20 * u);
            let bend = 0.008 * (1. - u * u);
            [
                mid[0] + cs * spine - sn * v,
                mid[1] + spine * lean + bend + v * (0.61 + 0.26 * phase.cos()),
                mid[2] + sn * spine + cs * v,
            ]
        };
        let (light, shade) = if j < 3 {
            (0x829A4F, 0x52773B)
        } else if j % 2 == 0 {
            (0x779B3F, 0x315A32)
        } else {
            (0x598334, 0x244D30)
        };
        for k in 0..9 {
            let u = k as f32 / 4.5 - 1.;
            let v = u + 1. / 4.5;
            for (s, color) in [(-1., light), (1., shade)] {
                c.polygon(
                    p,
                    [point(u, 0.), point(v, 0.), point(v, s), point(u, s)],
                    color,
                );
            }
            c.line(p, point(u, 0.), point(v, 0.), 0.0016, 0xA1B85D);
        }
        c.line(p, point(-1.16, 0.), point(-0.86, 0.), 0.0026, shade);
    }
}

pub(super) fn tea(p: &mut Painting, t: f32) {
    let c = view();
    let steep = smooth(0.75, 11.44, t);
    p.wash(|uv, base| {
        if !(0.51..0.87).contains(&uv[0]) || !(0.29..0.93).contains(&uv[1]) {
            return base;
        }
        let d = c.ray(uv);
        let [a, b] = [c.eye[0] - CUP[0], c.eye[2] - CUP[1]];
        let aa = d[0] * d[0] + d[2] * d[2];
        let bb = d[0] * a + d[2] * b;
        let det = bb * bb - aa * (a * a + b * b - R * R);
        if det <= 0. {
            return base;
        }
        let delta = det.sqrt();
        let lower = (TABLE + 0.019 - c.eye[1]) / d[1];
        let upper = (TOP - c.eye[1]) / d[1];
        let enter = ((-bb - delta) / aa).max(upper.min(lower));
        let exit = ((-bb + delta) / aa).min(upper.max(lower));
        if exit <= enter || enter < 0. {
            return base;
        }
        let [x, y, _] = along_ray(c.eye, d, enter);
        let boundary = (x - CUP[0]) / R;
        let fresnel = smooth(0.74, 1.0, boundary.abs());
        let bar = 1. - smooth(0.013, 0.102, (boundary + 0.58).abs());
        let level = (WATER - c.eye[1]) / d[1];
        let length = (exit - enter.max(level)).max(0.);
        let opacity = smooth(0.007, 0.30, length) * (0.46 + 0.45 * steep);
        let midpoint = along_ray(c.eye, d, 0.5 * (enter.max(level) + exit));
        let seed = 1.
            - smooth(
                0.018,
                0.27,
                ((midpoint[0] - CUP[0]).powi(2) + (midpoint[2] - CUP[1]).powi(2)).sqrt(),
            );
        let dye = smooth(0.2, 3.5, t) * (1. - smooth(0.78, 1.06, y)) * seed;
        let liquid = mix(tint(0xDCE6C2), tint(0x86A743), 0.60 * steep + 0.31 * dye);
        let glass = mix(base, liquid, opacity);
        mix(
            glass,
            tint(0xE8DCDC),
            (0.57 * fresnel + 0.40 * bar + 0.08).min(0.92),
        )
    });
    tea_leaves(p, c, t);
    for (h, r, ink) in [
        (TOP, R, 0xEADFD9),
        (WATER, R * 0.96, 0xCECBB5),
        (TABLE + 0.023, R, 0xD8C6BC),
    ] {
        let ring = |a: f32| [CUP[0] + r * a.cos(), h, CUP[1] + r * a.sin()];
        for i in 0..55 {
            let a = i as f32 * std::f32::consts::TAU / 55.;
            if h != TOP && a.sin() > 0. {
                continue;
            }
            c.line(
                p,
                ring(a),
                ring(a + std::f32::consts::TAU / 55.),
                0.0058,
                ink,
            );
        }
    }
    for i in 0..8 {
        let age = (t * 0.48 + i as f32 / 8.).fract();
        let point = [
            CUP[0] + (age * 5. + t * 0.58).sin() * 0.085 * age,
            TOP + age * 0.37,
            CUP[1] + 0.032 * (i as f32 * 0.95).sin(),
        ];
        let l = c.scale(point);
        p.glow(
            c.point(point),
            [(0.034 + 0.061 * age) * l / 1.7, (0.046 + 0.069 * age) * l],
            0xE5D5C7,
            smooth(0., 0.15, age) * (1. - age) * 0.17,
        );
    }
}
