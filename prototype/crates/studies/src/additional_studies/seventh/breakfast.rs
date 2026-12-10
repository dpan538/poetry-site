//! North Station. The terrace, seat spacing and breakfast service share one level camera.
use super::{ink::*, stage::*};
fn view() -> Camera {
    Camera::new(1.285, 252., 625., -0.392)
}
const WOOD: u32 = 0x945736;
const TOP: f32 = 0.765;
const EDGE: f32 = -2.52;
fn city(s: &mut Set) {
    // Glass behind the outside rail, and several depths of rooftops.
    for i in 0..16 {
        let x = -82. + i as f32 * 6.6;
        let z = 62. + 25. * rnd(i + 785);
        let h = 3. + 11. * rnd(i + 77);
        let width = 5.9 + 3.1 * rnd(i + 711);
        s.block(
            (x, -21., z),
            (width, h + 21., 9.),
            [0x71879f, 0x65768a, 0x93786d, 0x93989b][i as usize % 4],
        );
        s.block((x + 1., h, z + 1.), (width * 0.48, 1.3, 4.), 0x747f89);
        for j in 0..11 {
            let y = h - 0.9 - j as f32 * 2.85;
            for k in 0..4 {
                s.block(
                    (x + 0.41 + k as f32 * width * 0.244, y - 1.6, z - 0.1),
                    (width * 0.169, 1.62, 0.12),
                    if hash(j, i + k) > 0.54 {
                        0x9eb7c8
                    } else {
                        0x495969
                    },
                );
            }
        }
    }
    for i in 0..8 {
        let x = -40. + i as f32 * 6.7;
        let h = 1. + rnd(i + 94) * 4.7;
        let z = 25. + rnd(i + 94) * 8.;
        s.block(
            (x, -19., z),
            (6.68, h + 19., 5.),
            [0x8c4c56, 0xcd765b, 0x88393c, 0x553950][i as usize % 4],
        );
        s.block((x - 0.06, h - 0.13, z - 0.13), (6.78, 0.24, 5.1), 0xffbf89);
        for j in 0..5 {
            for k in 0..3 {
                let y = h - 2.37 - j as f32 * 3.1;
                let l = x + 0.45 + 2.18 * k as f32;
                s.block((l, y, z - 0.05), (1.2, 1.75, 0.07), 0x283144);
                s.block(
                    (l + 0.071, y + 0.77, z - 0.065),
                    (1.05, 0.9, 0.03),
                    0x695878,
                );
                s.block((l - 0.085, y, z - 0.15), (1.39, 0.14, 0.18), 0xd2c1ad);
            }
        }
    }
}
fn terrace(s: &mut Set) {
    s.block((-5.1, -0.12, 0.96), (2.58, 0.12, 6.35), 0xaa7c6f);
    for i in 0..19 {
        let z = 1. + i as f32 * 0.35;
        s.rod((-5., 0.004, z), (EDGE, 0.004, z), 0.009, 0x8c8275);
        if i % 3 == 0 {
            s.rod((-4.98, 0., z), (-4.98, 1.06, z), 0.033, 0x4d565d)
        }
    }
    s.rod((-4.98, 1.06, 1.), (-4.98, 1.06, 8.), 0.047, 0x373f44);
    for z in [3.3, 5.91] {
        s.lathe((-3.83, 0.012, z), 0.24, 0.23, 0.031, 0x474748);
        s.lathe((-3.83, 0.04, z), 0.032, 0.032, 0.7, 0x3c4041);
        s.lathe((-3.83, 0.74, z), 0.39, 0.39, 0.028, 0xdfd7c8);
        for dz in [-0.63, 0.63] {
            let x = -3.76;
            let j = z + dz;
            let red = 0xe64329;
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    s.rod(
                        (x + 0.23 * a, 0.0, j + 0.21 * b),
                        (x + 0.19 * a, 0.46, j + 0.18 * b),
                        0.019,
                        red,
                    )
                }
            }
            for k in 0..11 {
                let u = k as f32 / 10. - 0.5;
                let xx = x + 0.43 * u;
                s.rod(
                    (xx, 0.44, j - 0.31 * dz),
                    (xx, 0.44, j + 0.31 * dz),
                    0.011,
                    red,
                );
                s.rod(
                    (xx, 0.44, j + 0.31 * dz),
                    (xx, 0.84 - 0.21 * u * u, j + 0.49 * dz),
                    0.012,
                    red,
                );
                if k < 10 {
                    s.rod(
                        (xx, 0.84 - 0.21 * u * u, j + 0.49 * dz),
                        (xx + 0.043, 0.84 - 0.21 * (u + 0.1).powi(2), j + 0.49 * dz),
                        0.021,
                        red,
                    )
                }
            }
        }
    }
    for i in 0..6 {
        let z = 1.05 + i as f32 * 1.29;
        s.block((EDGE, 0., z), (0.075, 3.8, 0.062), 0x212329);
        s.block((EDGE + 0.075, 0.03, z), (0.009, 3.7, 0.012), 0x636363)
    }
    s.block((EDGE, 0., 0.9), (0.096, 0.048, 6.68), 0x292a2b);
    // The curtain folds project at the same depth as the last panel.
    for k in 0..92 {
        let u = k as f32 / 92.;
        let z = 6.26 + u * 1.05;
        let x = EDGE + 0.12 + 0.046 * (38. * u).cos();
        s.face(
            [
                (x, 0.034, z),
                (x, 0.034, z + 0.019),
                (x, 3.78, z + 0.019),
                (x, 3.78, z),
            ],
            mul(
                c(0xebe0cb),
                0.92 + 0.094 * (u * 38.).sin() + 0.035 * (u * 72.).cos(),
            ),
        )
    }
}
fn chair(s: &mut Set, x: f32, z: f32, dir: f32, col: u32) {
    let leg = 0x342f2b;
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            s.rod(
                (x + 0.206 * a, 0., z + 0.209 * b),
                (x + 0.137 * a, 0.438, z + 0.148 * b),
                0.026,
                leg,
            );
            s.rod(
                (x + 0.186 * a, 0.112, z + 0.19 * b),
                (x - 0.11 * a, 0.395, z + 0.14 * b),
                0.009,
                leg,
            );
        }
    }
    // Curved timber shell and rounded seat.
    for i in 0..24 {
        let part = |k: i32, h: f32| {
            let v = k as f32 / 12. - 1.;
            let d = v * v;
            (
                x + dir * (0.183 + 0.099 * h - 0.068 * d),
                0.451 + h * (0.403 - 0.024 * d - 0.032 * d.powi(6)),
                z + 0.225 * v * (1. - 0.077 * h),
            )
        };
        let a = part(i, 0.);
        let b = part(i + 1, 0.);
        let l = part(i, 1.);
        let r = part(i + 1, 1.);
        s.face(
            [a, b, r, l],
            mul(c(col), 0.86 + 0.12 * (i as f32 * 0.15).cos()),
        );
        s.rod(l, r, 0.014, col);
        let edge = |q: V| {
            (
                x - dir * (0.223 - 0.046 * ((q.2 - z) / 0.225).powi(4)),
                0.449,
                q.2,
            )
        };
        s.face([a, b, edge(b), edge(a)], mul(c(col), 1.11));
        s.rod(edge(a), edge(b), 0.025, col);
    }
}
fn shelf(s: &mut Set) {
    s.block((-2.52, 0., 7.21), (6.6, 5.2, 0.107), 0x6a5343);
    s.block((-1.26, 0., 7.14), (5.5, 5.2, 0.1), 0x242123);
    for j in 0..6 {
        let y = j as f32 * 0.55 + 0.08;
        s.block((-1.16, y, 6.71), (3.1, 0.032, 0.43), 0x383430);
        for i in 0..4 {
            let x = -1.14 + i as f32 * 0.77;
            s.block((x, y, 6.71), (0.028, 0.55, 0.44), 0x343032);
            let seed = i + 4 * j;
            if seed % 5 == 1 || seed % 7 == 3 {
                s.lathe((x + 0.39, y + 0.032, 6.93), 0.11, 0.145, 0.2, 0xa46a49);
                for k in 0..38 {
                    let u = rnd(seed * 51 + k) * TAU;
                    let h = y + 0.27 + rnd(k + seed) * 0.24;
                    let l = x + 0.39 + 0.29 * u.cos();
                    let v = 6.86 + 0.16 * u.sin();
                    let end = if k % 3 == 0 {
                        (l, h - 0.24 - 0.46 * rnd(k), 6.57)
                    } else {
                        (l, h, v)
                    };
                    s.rod((x + 0.39, y + 0.2, 6.93), (l, h, v), 0.014, 0x686b34);
                    s.rod((l, h, v), end, 0.021, 0x3b5027);
                    for w in 0..5 {
                        let a = w as f32 * 0.2;
                        let d = lerp(h, end.1, a);
                        let e = lerp(v, end.2, a);
                        s.face(
                            [
                                (l, d, e),
                                (l - 0.038, d - 0.055, e - 0.016),
                                (l + 0.023, d - 0.117, e - 0.056),
                                (l + 0.045, d - 0.054, e - 0.034),
                            ],
                            grad(0x23482d, 0x9ca34b, hash(k + w, seed)),
                        );
                    }
                }
            } else if seed % 4 == 0 {
                s.lathe((x + 0.37, y + 0.04, 6.92), 0.09, 0.143, 0.18, 0xc0ad8e);
                s.lathe((x + 0.37, y + 0.22, 6.92), 0.143, 0.047, 0.09, 0xdacdb9);
                s.lathe((x + 0.37, y + 0.31, 6.92), 0.048, 0.052, 0.091, 0xdacdb9);
            } else {
                for k in 0..11 {
                    let l = x + 0.07 + 0.048 * k as f32;
                    let h = 0.209 + 0.166 * hash(k, seed);
                    s.block(
                        (l, y + 0.033, 6.77 + 0.045 * hash(seed, k)),
                        (0.046, h, 0.22),
                        [
                            0xa04634, 0xdacca7, 0xf7ebd8, 0x365867, 0x65534a, 0xd3964a, 0x443335,
                        ][(k + seed * 3) as usize % 7],
                    );
                    s.block(
                        (l + 0.005, y + h - 0.028, 6.768),
                        (0.032, 0.009, 0.038),
                        0xd8c6ae,
                    );
                }
            }
        }
    }
    s.block((1.94, 0., 6.71), (0.03, 3.4, 0.43), 0x323234);
}

fn service(s: &mut Set) {
    for row in 0..15 {
        for col in 0..8 {
            s.block(
                (1.98 + col as f32 * 0.257, 0.04 + row as f32 * 0.201, 6.99),
                (0.252, 0.197, 0.09),
                if (col + row) % 3 == 0 {
                    0xcebfaa
                } else {
                    0xd6c6b5
                },
            );
        }
    }
    s.block((1.38, 0., 3.83), (0.97, 0.924, 2.44), WOOD);
    s.block((1.32, 0.924, 3.77), (1.09, 0.076, 2.56), 0xe1b07d);
    s.block((1.42, 0.156, 3.82), (0.88, 0.7, 0.01), 0x433831);
    for j in 0..2 {
        let y = 0.163 + j as f32 * 0.35;
        s.block((1.42, y, 3.79), (0.88, 0.032, 0.31), WOOD);
        for i in 0..3 {
            for k in 0..8 - i {
                s.lathe(
                    (1.572 + i as f32 * 0.286, y + 0.034 + k as f32 * 0.026, 3.9),
                    0.103,
                    0.125,
                    0.024,
                    0xf6ebdc,
                )
            }
        }
    }
    for i in 0..2 {
        let z = 4.25 + 0.64 * i as f32;
        s.block((1.44, 1., z - 0.254), (0.46, 0.114, 0.51), 0xb2834c);
        for j in 0..16 {
            let x = 1.51 + 0.297 * hash(j, i);
            let y = 1.075 + rnd(i * 17 + j) * 0.084;
            let v = z - 0.16 + 0.32 * rnd(j);
            s.lathe((x, y, v), 0.056, 0.079, 0.065, 0xc58237);
            s.lathe((x, y + 0.065, v), 0.079, 0.039, 0.037, 0xe6a45e)
        }
    }
    s.block((1.43, 1., 5.46), (0.58, 0.062, 0.61), 0x393638);
    s.block((1.57, 1.05, 5.46), (0.44, 0.411, 0.61), 0xb43124);
    s.block((1.4, 1.29, 5.46), (0.58, 0.155, 0.61), 0xa42522);
    for z in [5.58, 5.89] {
        s.lathe((1.481, 1.056, z), 0.045, 0.066, 0.094, 0xfffcf8);
        s.rod((1.477, 1.281, z), (1.477, 1.19, z), 0.039, 0xbfb8ab)
    }
    for z in [4.1, 5.18, 6.23] {
        s.rod((1.68, 2.13, z), (1.68, 3.79, z), 0.012, 0x211f20);
        s.lathe((1.68, 1.986, z), 0.2, 0.068, 0.181, 0x222122);
        s.lathe((1.68, 1.972, z), 0.195, 0.194, 0.015, 0xffda94)
    }
}
const PENDANTS: [(f32, f32); 3] = [(2.62, 0.34), (4.12, 0.31), (5.41, 0.295)];
fn lamp(s: &mut Set, z: f32, r: f32) {
    let x = -0.48;
    let y = 1.99;
    s.rod((x, y, z), (x, 3.91, z), 0.009, 0x554843);
    for i in 0..42 {
        let a = PI * (i as f32 / 42. - 0.5);
        let b = a + PI / 42.;
        s.lathe(
            (x, y + r * a.sin(), z),
            r * a.cos(),
            r * b.cos(),
            r * (b.sin() - a.sin()),
            if i % 3 == 0 { 0xedceb0 } else { 0xffedce },
        );
    }
}
fn tray(s: &mut Set, x: f32, z: f32, sun: &mut Sunlight) {
    let y = TOP + 0.015;
    s.block((x - 0.265, TOP, z - 0.165), (0.53, 0.015, 0.33), 0x29272b);
    // A stoneware rim around a slightly recessed, grey-green glazed well.
    let center = x - 0.061;
    s.lathe((center, y, z), 0.105, 0.142, 0.018, 0xaab4af);
    s.lathe((center, y + 0.018, z), 0.142, 0.141, 0.003, 0x405e65);
    s.lathe((center, y + 0.021, z), 0.135, 0.133, 0.001, 0xc0c7bf);
    s.lathe((center, y + 0.022, z), 0.108, 0.106, 0.001, 0x969e94);
    let dish = y + 0.023;
    // Leave toast, a fan of avocado and one roasted tomato on the plate
    // even at the end of the time lapse. The two tables have different clocks.
    let tomato = |s: &mut Set, dx: f32, dz: f32| {
        let u = center + dx;
        let v = z + dz;
        s.lathe((u, dish, v), 0.022, 0.025, 0.014, 0x92221c);
        s.lathe((u, dish + 0.014, v), 0.025, 0.019, 0.014, 0xcd2c20);
        s.lathe((u, dish + 0.028, v), 0.019, 0.011, 0.006, 0xe34926);
        s.lathe((u - 0.007, dish + 0.034, v), 0.004, 0.002, 0.001, 0xffac69);
    };
    let toast = |s: &mut Set, dx: f32, dz: f32, h: f32| {
        let u = center + dx;
        let v = z + dz;
        let corners = [
            (-0.049, -0.025),
            (0.038, -0.034),
            (0.051, 0.026),
            (-0.038, 0.036),
        ];
        let top = corners.map(|(a, b)| (u + a, dish + h, v + b));
        for j in 0..4 {
            let (a, _, b) = top[j];
            let (c1, _, d) = top[(j + 1) % 4];
            s.face(
                [(a, dish, b), (c1, dish, d), top[(j + 1) % 4], top[j]],
                c(0x783719),
            );
        }
        s.face(top, c(0xc87833));
        for j in 0..5 {
            let a = -0.033 + j as f32 * 0.016;
            s.rod(
                (u + a - 0.005, dish + h + 0.001, v - 0.021),
                (u + a + 0.004, dish + h + 0.001, v + 0.022),
                0.004,
                0x86441c,
            );
        }
    };
    let avocado = |s: &mut Set, i: i32| {
        let u = center - 0.071 + i as f32 * 0.015;
        for j in 0..10 {
            let f = |v: f32| {
                let arc = (PI * v).sin();
                (
                    u + 0.015 * arc,
                    dish + 0.003 + 0.023 * arc,
                    z - 0.071 + 0.071 * v,
                )
            };
            let l = f(j as f32 / 10.);
            let r = f((j + 1) as f32 / 10.);
            s.face(
                [
                    l,
                    r,
                    (r.0 + 0.018, r.1 + 0.003, r.2),
                    (l.0 + 0.018, l.1 + 0.003, l.2),
                ],
                grad(0x366321, 0xa4be42, j as f32 / 11.),
            );
            s.rod(l, r, 0.0045, 0x254920);
        }
    };
    toast(s, -0.036, 0.044, 0.029);
    tomato(s, 0.055, -0.045);
    for i in 0..3 {
        avocado(s, i);
    }
    // Build the servings back to front. Save the actual surface under each
    // piece, including partially covered bites and all four edge samples.
    let (cx, cy, k) = s.cam.project((center, dish, z));
    let unit = s.p.unit;
    let width = s.p.w;
    let bounds = |u: f32| ((u / unit) as usize) & !1;
    let mut tile = Vec::new();
    for j in (bounds(cy - 83. * k)..bounds(cy + 55. * k).min(s.p.h)).step_by(2) {
        for i in (bounds(cx - 105. * k)..bounds(cx + 105. * k).min(width)).step_by(2) {
            let id = j * width + i;
            tile.push((
                [id, id + 1, id + width, id + width + 1],
                j / 2 * (width / 2) + i / 2,
            ));
        }
    }
    let resolve = |s: &Set, ids: [usize; 4]| {
        let [a, b, c1, d] = ids.map(|id| s.p.px[id]);
        mix(mix(a, b, 0.5), mix(c1, d, 0.5), 0.5)
    };
    for (layer, at) in [12.6, 9.3, 6.6, 4.1].into_iter().enumerate() {
        let before: Vec<_> = tile.iter().map(|&(ids, _)| resolve(s, ids)).collect();
        match layer {
            0 => tomato(s, 0.078, 0.002),
            1 => {
                for i in 3..5 {
                    avocado(s, i);
                }
            }
            2 => toast(s, -0.019, 0.049, 0.047),
            _ => tomato(s, 0.055, 0.048),
        }
        for (&(ids, index), under) in tile.iter().zip(before) {
            if resolve(s, ids) != under {
                let glaze = mix(mul(under, 0.76), c(0x432838), 0.12);
                sun.breakfast
                    .push((index, glaze, at + if z > 3. { 1.35 } else { 0. }));
            }
        }
    }
    s.lathe((x + 0.145, y, z + 0.024), 0.045, 0.062, 0.104, 0xfff7e9);
    s.lathe(
        (x + 0.145, y + 0.104, z + 0.024),
        0.054,
        0.054,
        0.001,
        0x663722,
    );
    for i in 0..16 {
        let a = PI * i as f32 / 16.;
        let b = a + PI / 16.;
        let dot = |v: f32| {
            (
                x + 0.195 + 0.041 * v.sin(),
                y + 0.056 + 0.034 * v.cos(),
                z + 0.026,
            )
        };
        s.rod(dot(a), dot(b), 0.012, 0xfff8ec)
    }
    s.rod(
        (x - 0.225, y + 0.008, z - 0.11),
        (x - 0.225, y + 0.008, z + 0.073),
        0.009,
        0xd1d2cc,
    );
    for j in 0..4 {
        let l = x - 0.237 + 0.008 * j as f32;
        s.rod(
            (l, y + 0.009, z + 0.065),
            (l, y + 0.009, z + 0.112),
            0.004,
            0xfaf1da,
        );
    }
}
#[derive(Default)]
pub(super) struct Sunlight {
    sky: Vec<bool>,
    pendant_light: Vec<f32>,
    panes: Vec<(usize, f32, f32, f32, f32)>,
    // Index, occluded surface and time at which it becomes visible.
    breakfast: Vec<(usize, Color, f32)>,
}
fn skyline(x: f32) -> f32 {
    172. + hash((x / 21.).floor() as i32, 8) * 53.
}
pub(super) fn interior(p: &mut Art, sunlight: &mut Sunlight) {
    let mut big = Art::new(p.w * 2, p.h * 2);
    let cam = view();
    let mut s = Set::new(&mut big, cam);
    s.p.fade(0., 0., 1020., 300., 0x726688, 0xffc293);
    s.ground(EDGE, 7.16, |x, z| {
        let u = x / 0.29;
        let v = z / 0.29;
        if x > 1.16 && z > 3.1 {
            return if (u.floor() + v.floor()).rem_euclid(2.) < 1. {
                c(0x443f3d)
            } else {
                c(0xe4d8c6)
            };
        }
        let shade = 0.98
            - 0.32 * ease(1.47, 0.48, (x + 0.51).abs()) * ease(1., 1.45, z)
            - 0.13 * ease(6., 7., z);
        mul(
            grad(
                0x875338,
                0xd7a36c,
                0.32 + 0.33 * noise(x * 72., z * 1.67) + 0.25 * rnd((x * 6.).floor() as i32),
            ),
            shade - 0.16 * ease(0.018, 0., (x * 6.).rem_euclid(1.)),
        )
    });
    s.p.glow(160., 124., 370., 215., 0xff9f68, 0.87);

    for j in 0..44 {
        s.p.glow(
            rnd(j) * 720.,
            hash(j, 34) * 167.,
            35. + 167. * hash(j, 77),
            1. + 11. * rnd(j + 23),
            0xffd5aa,
            0.21,
        );
    }
    // Haze softens the far side of the terrace before the nearer rooflines.
    for i in 0..31 {
        let x = i as f32 * 21. - 3.;
        let y = skyline(x + 4.);
        s.p.fade(x, y, 23., 200., 0x9c7076, 0xdfa98b);
        if i % 4 == 0 {
            s.p.line((x + 7., y), (x + 7., y - 17.), 1.8, 0x96686b);
        }
        for j in 0..8 {
            s.p.boxa(x + 3., y + 5. + j as f32 * 8., 14., 3., 0xefbc99, 0.42);
        }
    }
    city(&mut s);
    terrace(&mut s);
    shelf(&mut s);
    service(&mut s);
    s.block((-1.195, TOP - 0.083, 1.43), (1.405, 0.083, 4.52), WOOD);
    for a in [-1.12, 0.061] {
        for z in [1.58, 5.74] {
            s.block((a, 0., z), (0.094, TOP - 0.08, 0.093), 0x473b32)
        }
    }
    for i in 0..5 {
        let z = 1.86 + i as f32 * 0.89;
        chair(
            &mut s,
            -1.514 + 0.095 * rnd(i),
            z,
            -1.,
            [0xac362c, 0xa5734a, 0x24262b, 0x8e2c29, 0xc49052][i as usize],
        );
        chair(
            &mut s,
            0.48 + 0.105 * rnd(i + 5),
            z + 0.12,
            1.,
            [0x262427, 0xb88a59, 0x962d26, 0x262429, 0xd19455][i as usize],
        );
    }
    tray(&mut s, -0.61, 1.85, sunlight);
    tray(&mut s, -0.19, 3.62, sunlight);
    for z in [2.67] {
        s.lathe((-0.49, TOP, z), 0.085, 0.06, 0.203, 0x76887e);
        s.lathe((-0.49, TOP + 0.203, z), 0.06, 0.045, 0.086, 0xd0ceac);
        for i in 0..13 {
            let a = rnd(i + 7) * TAU;
            let h = 1.14 + 0.24 * rnd(i);
            let x = -0.49 + 0.18 * a.cos();
            let v = z + 0.13 * a.sin();
            s.rod((-0.49, 1.02, z), (x, h, v), 0.005, 0x5c682f);
            s.lathe(
                (x, h, v),
                0.011,
                0.023,
                0.026,
                if i % 3 == 0 { 0xf6f3dd } else { 0xf4c243 },
            )
        }
    }
    for (z, r) in PENDANTS {
        lamp(&mut s, z, r);
    }
    // Reconstruct the world point for sunlight, wood grain and window occlusion.
    let w = s.p.w;
    let scale = s.p.unit;
    sunlight.sky.resize(p.px.len(), false);
    sunlight.pendant_light.resize(p.px.len(), 0.);
    for (i, pix) in s.p.px.iter_mut().enumerate() {
        let inv = s.depth[i];
        if inv <= 0. {
            let x = (i % w) as f32 * scale;
            if i % 2 == 0
                && (i / w) % 2 == 0
                && x < 554.
                && (i / w) as f32 * scale < skyline(x + 3.)
            {
                sunlight.sky[i / w / 2 * p.w + (i % w) / 2] = true;
            }
            continue;
        }
        let ray = cam.ray(
            (i % w) as f32 * scale + 0.5 * scale,
            (i / w) as f32 * scale + 0.5 * scale,
        );
        let (x, y, z) = (ray.0 / inv, cam.eye + ray.1 / inv, ray.2 / inv);
        if z > 18. {
            let light = ease(372., 19., ((i % w) as f32 * scale - 160.).abs());
            let haze = if z > 44. { 0.47 } else { 0.079 };
            *pix = mix(*pix, grad(0xb97e86, 0xffac78, light), haze + 0.18 * light);
            if z < 44. && pix[2] > pix[0] * 0.89 && noise(x * 1.3, y * 0.5) > 0.74 {
                *pix = mix(*pix, c(0xffb258), 0.62);
            }
            continue;
        }
        if x < EDGE {
            let streak = ease(0.024, 0.23, ((z + 0.45 * x).rem_euclid(1.05) - 0.525).abs());
            let shadow = ease(0.88, 0.52, y) * ease(-3.1, -4.75, x);
            *pix = mix(*pix, c(0x301c46), 0.42 * shadow * streak);
            continue;
        }
        if y > 1.61 && (x + 0.48).abs() < 0.35 && z < 5.8 {
            let bulb = 0.32 + 0.65 * ease(0.344, 0.04, (y - 2.031).hypot(x + 0.48));
            *pix = mix(*pix, grad(0xb85939, 0xffe399, bulb), 0.91);
            continue;
        }
        // The three opal globes light the dining room independently of the sky.
        // Integrate over the same four samples as the geometry at object edges.
        let fall = (1.99 - y).max(0.1);
        let mut pool = 0.;
        for (center, r) in PENDANTS {
            let d2 = (x + 0.48).powi(2) + (z - center).powi(2) + fall * fall;
            pool += (r / 0.34).powi(2) * fall / (d2 + 0.28).powf(1.5);
        }
        let at = (i / w / 2) * p.w + (i % w) / 2;
        let under_table = y < TOP - 0.084 && (-1.19..0.21).contains(&x);
        sunlight.pendant_light[at] +=
            0.25 * (pool * 1.77 + 0.12).min(1.) * if under_table { 0.24 } else { 1. };
        let pane = z + 0.56 * (x - EDGE);
        let through_glass = ease(7.21, 6.04, pane) * ease(3.75, 2.85, y + 0.64 * (x - EDGE));
        // Cache the actual light-ray intersection at the glass, including cups,
        // chair backs and the floor. Every plane receives its own moving shadow.
        if through_glass > 0.001 && i % w % 2 == 0 && (i / w) % 2 == 0 {
            // Limit the direct exposure on the two place settings. The white
            // glaze, egg folds and fruit should retain their separate tones.
            let place = (TOP + 0.001..TOP + 0.15).contains(&y)
                && [(-0.61, 1.85), (-0.19, 3.62)]
                    .into_iter()
                    .any(|(cx, cz)| (x - cx).abs() < 0.27 && (z - cz).abs() < 0.17);
            sunlight.panes.push((
                at,
                pane,
                through_glass * if place { 0.14 } else { 1. },
                x,
                if (y - TOP).abs() < 0.0001 { z } else { -1. },
            ));
        }
        let mut shade = 0.82;
        if z > 6.56 && x > -1.17 && x < 1.92 {
            shade *= 0.87 + 0.16 * ease(0.24, 0.02, (z - 6.74).abs())
        }
        if x > 1.3 && y > 1.95 && y < 2.02 && z < 6.56 {
            *pix = mix(*pix, c(0xffedb5), 0.72)
        }
        if y.abs() < 0.0001 {
            shade *= 0.98
                - 0.18 * ease(0.4, 0.02, (x + 0.53).abs())
                - 0.52
                    * ease(1.48, 0.21, (x - 0.46).abs())
                    * ease(
                        0.44,
                        0.063,
                        ((z - 1.98 + 0.445).rem_euclid(0.89) - 0.445).abs(),
                    )
                - 0.31 * ease(0.68, 0.02, (x + 1.47).abs());
        }
        if (y - TOP).abs() < 0.0001 {
            let u = x * 8.;
            shade *= 1.
                + 0.103 * (noise(x * 174. + 0.68 * (z * 7.).sin(), z * 4.) - 0.5)
                + 0.08 * (rnd(u.floor() as i32) - 0.5)
                - 0.14 * ease(0.009, 0., u.rem_euclid(1.));
            for (a, b, r) in [
                (-0.61, 1.85, 0.29),
                (-0.19, 3.62, 0.29),
                (-0.49, 2.67, 0.11),
            ] {
                shade -= 0.3
                    * ease(
                        r + 0.085,
                        r - 0.017,
                        ((x - a - 0.052) * 0.88).hypot((z - b + 0.027) * 1.45),
                    );
            }
        }
        if (y - TOP).abs() < 0.0001 {
            shade *= 0.73 + 0.3 * ease(0.08, 1.23, z - 1.42);
        }
        let env = grad(0x271f3d, 0x57293a, through_glass);
        *pix = mix(mul(*pix, shade), env, 0.27 - 0.11 * through_glass);
    }
    s.finish(p);
    for (z, _) in PENDANTS {
        let (x, y, k) = cam.project((-0.48, 1.99, z));
        p.glow(x, y, k * 360., k * 360., 0xffb75f, 0.39);
    }
    p.glow(157., 131., 237., 193., 0xffb067, 0.32);
    p.glow(174., 198., 142., 100., 0xffdc90, 0.26);
    p.all(|x, y, b| {
        let shadow = ease(319., 633., y) * 0.21 + ease(275., 584., (x - 470.).abs()) * 0.19;
        let grain = hash((x * 1.67) as i32, (y * 1.67) as i32);
        mul(
            mix(b, c(0x211331), shadow),
            0.941 + 0.1 * grain + 0.047 * noise(x * 0.11, y * 0.1),
        )
    });
}
pub(super) fn dining(p: &mut Art, t: f32, sunlight: &Sunlight) {
    let camera = view();
    // Celestial time is accelerated. The bird, coffee, voile and flight
    // continue on the original clock.
    let dawn = ease(0., 13.9, t);
    let warm = ease(1.7, 11.8, t);
    let sx = lerp(103., 160., dawn);
    let sy = lerp(289., 124., dawn);
    let direct = ease(5.5, 10.6, t);
    for &(k, under, bite) in sunlight.breakfast.iter().rev() {
        p.px[k] = mix(p.px[k], under, ease(bite - 0.125, bite + 0.125, t));
    }
    let unit = p.unit;
    for (k, b) in p.px.iter_mut().enumerate() {
        let x = (k % p.w) as f32 * unit;
        let y = (k / p.w) as f32 * unit;
        if sunlight.sky[k] {
            let d = (x - sx).hypot(y - sy);
            let hue = grad(0x263e6a, 0x9cb6cb, ease(-26., 208., y));
            let sky = mix(hue, *b, warm);
            let halo = ease(223., 22., d) * ease(1., 8., t);
            let v = noise(x * 0.008 - t * 0.18, y * 0.087);
            let sky = mix(sky, c(0xffbf84), halo * 0.44);
            let sky = mix(sky, c(0xffeed1), ease(37.8, 35.9, d));
            *b = mul(
                mix(sky, c(0xffe6d3), ease(0.49, 0.97, v) * 0.21),
                0.95 + 0.1 * hash(x as i32, y as i32),
            );
        } else {
            let blue = [b[0] * 0.37 + 0.022, b[1] * 0.55 + 0.05, b[2] * 0.86 + 0.125];
            let bulb = if x > 520. && y < 220. {
                ease(0.49, 0.86, b[0]) * ease(0.065, 0.24, b[0] - b[2])
            } else {
                0.
            };
            let lamp = sunlight.pendant_light[k];
            let lit = [
                (b[0] * 1.35 + 0.055).min(0.96),
                (b[1] * 1.08 + 0.028).min(0.86),
                b[2] * 0.87 + 0.015,
            ];
            let morning = mix(blue, lit, lamp);
            *b = mix(morning, *b, warm + (1. - warm) * bulb);
        }
    }
    let bearing = lerp(0.87, 0.43, dawn);
    for &(k, pane, transmission, x, z) in &sunlight.panes {
        let ray = pane + (bearing - 0.56) * (x - EDGE);
        let d = ((ray - 1.05 + 0.645).rem_euclid(1.29) - 0.645).abs();
        let cloud = ease(0.13, 1.22, (pane + 2.7 - t * 0.59).abs());
        let mut shaft = ease(0.025, 0.16, d) * transmission * (0.31 + 0.57 * cloud) * direct;
        if z > 0. {
            for (a, b, r, h) in [
                (-0.49, 2.67, 0.074, 0.29),
                (-0.465, 1.874, 0.052, 0.11),
                (-0.045, 3.644, 0.052, 0.11),
                (-0.67, 1.85, 0.126, 0.04),
                (-0.25, 3.62, 0.126, 0.04),
            ] {
                let dx = x - a;
                let ds = (z - b + bearing * dx).abs();
                let len = h / (0.067 + 0.28 * dawn);
                shaft *= 1.
                    - 0.94
                        * ease(-0.025, 0.032, dx)
                        * ease(len + 0.063, len - 0.018, dx)
                        * ease(r + 0.038, r - 0.009, ds);
            }
        }
        let b = p.px[k];
        p.px[k] = std::array::from_fn(|i| {
            b[i] + (1. - b[i]) * (shaft * [1.32, 0.93, 0.58][i] * b[i] * 2.05).min(0.95)
        });
    }
    // A gull rests on the outside rail. The feet stay planted as the head turns.
    let (gx, gy, _) = camera.project((-4.98, 1.06, 5.98));
    let turn = ease(2.1, 2.95, t) - ease(7.5, 8.65, t);
    let bob = 3.2 * (ease(4.1, 4.71, t) - ease(4.71, 5.37, t)) + 0.63 * (t * 2.7).sin();
    for dx in [-2., 2.] {
        p.line((gx + dx, gy - 0.7), (gx + dx - 1., gy - 8.), 1.4, 0xba7b42)
    }
    p.egg(gx, gy - 11., 14., 6.6, -0.18, 0xece9df, 1.);
    p.poly(
        &[
            (gx + 4., gy - 16.),
            (gx - 20., gy - 8.),
            (gx - 9., gy - 9.),
            (gx + 2., gy - 11.),
        ],
        0x52667c,
    );
    p.egg(gx - 2., gy - 13., 10., 3.7, -0.31, 0x8997a2, 1.);
    let hx = gx + 10. - turn * 3.;
    let hy = gy - 19. + bob;
    p.line((gx + 7., gy - 12.), (hx, hy), 8., 0xf7f6ec);
    p.oval(hx, hy, 4.7, 4.9, 0xfffdf3);
    let dir = 1. - turn * 2.;
    p.line(
        (hx + dir * 3., hy + 1.),
        (hx + dir * 10., hy + 1.8),
        1.85,
        0xd18c3e,
    );
    p.oval(hx + dir * 1.5, hy - 0.4, 1.1, 1.1, 0x242e37);
    p.area(gx - 22., gy - 30., gx + 23., gy + 1., |x, y, b| {
        mix(
            b,
            [b[0] * 0.53, b[1] * 0.69, b[2] * 0.94],
            (1. - warm) * ease(22., 9., (x - gx).hypot(y - gy + 13.)) * ease(0.58, 0.88, b[0]),
        )
    });
    // The projected depth mask hides the plane behind mullions, even in blue light.
    let width = p.w;
    let ax = 465. - t * 34.;
    let ay = 113. - t * 5.2;
    p.area(ax - 24., ay - 11., ax + 24., ay + 12., |x, y, b| {
        if !sunlight.sky[(y / unit) as usize * width + (x / unit) as usize] {
            return b;
        }
        let u = x - ax;
        let v = y - ay - 0.18 * u;
        let body = (u / 16.).powi(2) + (v / 1.94).powi(2) < 1.;
        let wing = (v.abs() < 10. && (u - 0.63 * v.abs()).abs() < 2.6 - 0.15 * v.abs())
            || (u > 9. && u < 15. && v < 0. && v > -6. && u + v * 0.49 > 9.);
        if wing || body {
            mix(b, c(0x182439), 0.84)
        } else {
            b
        }
    });

    voile(p, t, warm);
    let (x, y, _) = camera.project((-0.465, 0.884, 1.874));
    for j in 0..32 {
        let v = (j as f32 / 32. + t * 0.42).fract();
        p.glow(
            x + 6. * (t * 3. + v * 6.).sin() + v * 11.,
            y - 6. - 69. * v,
            7. + 9. * v,
            10.,
            0xfff6e5,
            0.068 * (PI * v).sin() * ease(16., 5., t),
        )
    }
}

// A brief side breeze pushes the hanging fabric. Each gust is a pair of
// responses to a step in pressure, with a damped return under gravity.
// The pose depends only on elapsed time, including when seeking backwards.
fn voile(p: &mut Art, t: f32, warm: f32) {
    let step = |age: f32| {
        if age <= 0. {
            return 0.;
        }
        let (sn, cs) = (age * 2.52).sin_cos();
        1. - (-age * 1.21).exp() * (cs + 1.21 / 2.52 * sn)
    };
    let gust = |start: f32, duration: f32| step(t - start) - step(t - start - duration);
    let sweep = 14. * gust(0.35, 1.35)
        + 8. * gust(4.36, 0.98)
        + 17. * gust(7.05, 1.85)
        + 10. * gust(11.9, 1.07);
    let pixel = p.unit;
    p.area(0., 0., 116., 600., |x, y, b| {
        let h = (y / 600.).clamp(0., 1.);
        // All the pleats follow the same lateral displacement. No texture
        // travels along the drop. The gathers stay clamped at the rail.
        let shift = sweep * h * h * (1.55 - 0.55 * h);
        let cloth_x = x - shift;
        let edge = 77. - 5. * h - 2.8 * h * h;
        let dist = edge - cloth_x;
        let coverage = ease(-0.65 * pixel, 0.65 * pixel, dist);
        if coverage <= 0. {
            return b;
        }
        let phase = cloth_x * (0.232 - 0.013 * h) + 0.29 * (cloth_x * 0.094).sin();
        let fold = 0.5 + 0.38 * phase.sin() + 0.1 * (phase * 2. - 0.65).sin();
        let hem = ease(4., 1., dist);
        let tint = mix(
            grad(0x475476, 0xb6c4dc, fold),
            grad(0xc9afa2, 0xffefd7, fold),
            warm,
        );
        let opacity = 0.23 + 0.34 * fold + 0.21 * hem + 0.024 * noise(cloth_x * 0.5, y * 0.45);
        mix(b, tint, opacity * coverage)
    });
}
