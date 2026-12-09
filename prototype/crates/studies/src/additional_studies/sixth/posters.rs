use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::{Painting, Point};
use super::interiors::letters;

// Centre, dimensions, clockwise angle and print design. Ordered from the
// oldest paste layer to the newest. The topmost flyers lift first.
const WALL: [(f32, f32, f32, f32, f32, usize); 26] = [
    (-0.01, 0.06, 0.29, 0.36, -0.13, 3),
    (0.84, 0.97, 0.42, 0.43, 0.11, 4),
    (0.39, 0.013, 0.46, 0.32, 0.07, 5),
    (0.23, 0.979, 0.49, 0.36, -0.19, 7),
    (0.89, 0.01, 0.38, 0.34, 0.05, 2),
    (0.58, 0.90, 0.36, 0.23, -0.01, 6),
    (0.07, 0.48, 0.24, 0.68, -0.08, 4),
    (0.64, 0.02, 0.22, 0.38, -0.18, 7),
    (0.795, 0.522, 0.17, 0.47, -0.24, 4),
    (0.30, 0.87, 0.24, 0.34, 0.20, 0),
    (0.768, 0.135, 0.175, 0.32, 0.29, 0),
    (0.01, 0.80, 0.21, 0.35, -0.20, 2),
    (0.405, 0.52, 0.235, 0.66, 0.072, 6),
    (0.92, 0.79, 0.22, 0.3, -0.23, 1),
    (0.61, 0.177, 0.208, 0.36, -0.12, 1),
    (0.085, 0.17, 0.28, 0.31, -0.16, 7),
    (0.738, 0.485, 0.249, 0.66, -0.10, 5),
    (0.515, 0.927, 0.358, 0.332, -0.13, 2),
    (0.42, 0.16, 0.214, 0.393, 0.25, 3),
    (0.942, 0.46, 0.25, 0.67, 0.11, 3),
    (0.958, 0.20, 0.163, 0.43, 0.16, 6),
    (0.14, 0.807, 0.193, 0.432, 0.17, 5),
    (0.25, 0.45, 0.234, 0.725, 0.034, 1),
    (0.32, 0.752, 0.154, 0.308, -0.31, 7),
    (0.76, 0.87, 0.247, 0.339, 0.26, 3),
    (0.551, 0.476, 0.215, 0.55, -0.17, 0),
];

fn slogan(p: &mut Painting) {
    // Brush skeletons, in the painter's own uneven cap heights.
    let marks: &[&[Point]] = &[
        &[
            [0.075, 0.32],
            [0.173, 0.31],
            [0.166, 0.58],
            [0.15, 0.644],
            [0.107, 0.667],
            [0.073, 0.637],
            [0.059, 0.567],
        ],
        &[
            [0.254, 0.30],
            [0.221, 0.335],
            [0.203, 0.457],
            [0.21, 0.602],
            [0.235, 0.647],
            [0.276, 0.641],
            [0.302, 0.57],
            [0.309, 0.389],
            [0.29, 0.311],
            [0.254, 0.30],
        ],
        &[[0.348, 0.303], [0.339, 0.64]],
        &[
            [0.388, 0.638],
            [0.393, 0.288],
            [0.49, 0.624],
            [0.503, 0.274],
        ],
        &[
            [0.579, 0.282],
            [0.571, 0.519],
            [0.579, 0.596],
            [0.61, 0.635],
            [0.654, 0.603],
            [0.669, 0.516],
            [0.677, 0.266],
        ],
        &[
            [0.813, 0.31],
            [0.777, 0.269],
            [0.733, 0.298],
            [0.708, 0.372],
            [0.718, 0.423],
            [0.79, 0.468],
            [0.8, 0.524],
            [0.786, 0.588],
            [0.735, 0.623],
            [0.695, 0.573],
        ],
        &[[0.87, 0.233], [0.85, 0.502]],
        &[[0.939, 0.241], [0.912, 0.497]],
    ];
    for (i, path) in marks.iter().enumerate() {
        for edge in path.windows(2) {
            let at = |v: f32| {
                let a = edge[0];
                let b = edge[1];
                let y = a[1] + (b[1] - a[1]) * v;
                [
                    a[0] + (b[0] - a[0]) * v + 0.0015 * (y * 50. + i as f32).sin(),
                    y,
                ]
            };
            for k in 0..8 {
                let v = k as f32 / 8.;
                p.line(
                    at(v),
                    at(v + 0.125),
                    0.018 + hash(i as i32, k) * 0.004,
                    0xBB1C30,
                );
                let mut a = at(v);
                let mut b = at(v + 0.125);
                a[0] += 0.009;
                b[0] += 0.009;
                p.line(a, b, 0.0025, 0xDC3240);
            }
        }
    }
    for x in [0.845, 0.905] {
        p.oval([x, 0.597], [0.014, 0.027], 0xBD1E31);
    }
    for (x, y, len) in [
        (0.113, 0.66, 0.081),
        (0.219, 0.62, 0.039),
        (0.39, 0.64, 0.112),
        (0.616, 0.631, 0.06),
        (0.737, 0.622, 0.084),
        (0.903, 0.61, 0.038),
    ] {
        let tip = [x + 0.001, y + len];
        p.line([x, y], tip, 0.0022, 0xBA2031);
        p.oval(tip, [0.0023, 0.005], 0xAA2132);
    }
}

fn release(i: usize) -> f32 {
    0.015 + (WALL.len() - 1 - i) as f32 * 0.223
}

fn sheet(p: &mut Painting, i: usize, t: f32) {
    let (cx, cy, w, h, angle, design) = WALL[i];
    let seed = i as i32;
    let start = release(i);
    let age = (t - start - 0.32).max(0.);
    if age > 1.55 {
        return;
    }
    let curl = smooth(start, start + 0.38, t);
    let drift = hash(seed, 14) - 0.5;
    let (sn, cs) = (angle + drift * age * 1.50).sin_cos();
    let map = |u: f32, v: f32| {
        let fold = curl * v * v * (0.49 + 0.24 * drift * (u - 0.5));
        let turn = age * 3.4;
        let x = (u - 0.5) * w * 1.7 * (1. + 0.19 * fold) + 0.051 * fold;
        let y = h * ((v - 0.5) * (1. - 0.66 * turn.sin().powi(2)) - fold * 0.42);
        [
            cx + (x * cs - y * sn) / 1.7 + drift * age * 0.26,
            cy + x * sn + y * cs + 1.93 * age * age,
        ]
    };
    let (paper, ink, accent) = [
        (0xEAA04F, 0x242237, 0xD73D43),
        (0xE9DAB9, 0x1C3339, 0xE34B32),
        (0x1F4852, 0xF5DFBB, 0x77C2AF),
        (0xB93C47, 0xF9DDA9, 0x332D46),
        (0x273150, 0xE3B2A6, 0xF0744E),
        (0xF4C8AB, 0x923552, 0xD86D79),
        (0xACE0C8, 0x213847, 0x548BB4),
        (0xE9CB5E, 0x3D263B, 0xE55D49),
    ][design];
    let title = [
        "METRO", "POETRY", "NORTH", "TRIO", "STAGE", "SOUND", "MOON", "RAVE", "MUSE", "FILM",
        "RIVER", "CINE", "WAVE", "1968", "BEAT", "CLUB", "OPEN AIR", "35MM", "LIVE", "RUSH",
        "FOLK", "COAST", "ECHO", "BRASS", "RADIO", "NIGHT",
    ][i];
    let (paper, ink, accent) = match i {
        18 => (0x4F3E76, 0xFBD994, 0xC0B9DF),
        19 => (0x174956, 0xEDDDB9, 0xE7544D),
        20 => (0xD4DCA1, 0x27483A, 0xCD7759),
        21 => (0x6595BD, 0xFBE6CE, 0x234D76),
        23 => (0xD14B46, 0x292340, 0xF8D884),
        24 => (0xE5A8B1, 0x552344, 0xDA5831),
        _ => (paper, ink, accent),
    };
    let mut outline = Vec::with_capacity(60);
    for k in 0..=14 {
        outline.push(map(k as f32 / 14., hash(seed, k) * 0.013));
    }
    for k in 1..=16 {
        outline.push(map(1. - 0.009 * hash(seed, 40 + k), k as f32 / 16.));
    }
    for k in (0..14).rev() {
        outline.push(map(k as f32 / 14., 1. - 0.024 * hash(seed, 60 + k)));
    }
    for k in (1..16).rev() {
        outline.push(map(hash(seed, 90 + k) * 0.011, k as f32 / 16.));
    }
    // Avoid a full polygon winding test with sixty edges for each dot.
    let shadow = |u, v| {
        let [x, y] = map(u, v);
        [x + 0.005 + curl * 0.022 * v, y + 0.012 + curl * 0.032 * v]
    };
    if age < 0.24 {
        p.translucent(
            &[
                shadow(0., 0.),
                shadow(1., 0.),
                shadow(1., 1.),
                shadow(0., 1.),
            ],
            0x291937,
            0.39,
        );
    }
    let quad = |p: &mut Painting, x, y, r, b, ink| {
        p.polygon(&[map(x, y), map(r, y), map(r, b), map(x, b)], ink)
    };
    quad(p, 0.008, 0.012, 0.991, 0.976, paper);
    for edge in outline.windows(2) {
        let near = |a: Point| {
            let b = map(0.5, 0.5);
            [a[0] * 0.89 + b[0] * 0.11, a[1] * 0.89 + b[1] * 0.11]
        };
        p.polygon(&[edge[0], edge[1], near(edge[1]), near(edge[0])], paper);
    }
    let label = |p: &mut Painting, txt: &str, x: f32, y: f32, width: f32, height: f32, color| {
        letters(
            p,
            txt,
            |a, b| {
                map(
                    x + a * width / (txt.len() * 6 - 1) as f32,
                    y + b * height / 7.,
                )
            },
            color,
        );
    };
    let disc = |p: &mut Painting, x: f32, y: f32, r: f32, color| {
        let pts = std::array::from_fn::<_, 24, _>(|k| {
            let a = k as f32 * std::f32::consts::TAU / 24.;
            map(x + r * a.cos(), y + r * w * 1.7 / h * a.sin())
        });
        p.polygon(&pts, color);
    };
    let lower = design == 1 || design == 3 || design == 6;
    label(
        p,
        title,
        0.075,
        if lower { 0.678 } else { 0.08 },
        0.85,
        0.17,
        ink,
    );
    let m = if lower { 0.345 } else { 0.541 };
    match design {
        _ if i == 24 || i == 9 => {
            for j in 0..6 {
                disc(
                    p,
                    0.5,
                    m,
                    0.117 - 0.017 * j as f32,
                    if j % 2 == 0 { ink } else { paper },
                );
            }
            for x in [0.12, 0.24, 0.71, 0.83] {
                quad(p, x, m - 0.115, x + 0.044, m + 0.115, ink);
            }
        }
        0 => {
            disc(p, 0.58, m - 0.035, 0.235, accent);
            for j in 0..12 {
                let x = 0.075 + 0.071 * j as f32;
                let top = 0.735 - 0.32 * hash(j, seed);
                quad(p, x, top, x + 0.071, 0.774, ink);
                for k in 0..3 {
                    let y = top + 0.025 + k as f32 * 0.047;
                    if y < 0.745 {
                        quad(p, x + 0.014, y, x + 0.032, y + 0.018, paper);
                    }
                }
            }
        }
        4 => {
            disc(p, 0.49, m, 0.262, accent);
            disc(p, 0.579, m - 0.03, 0.206, ink);
            for k in 0..5 {
                let v = m + 0.06 + 0.034 * k as f32;
                quad(p, 0.09, v, 0.91, v + 0.014, paper);
            }
        }
        1 => {
            for j in 0..5 {
                let r = 0.36 - j as f32 * 0.071;
                let h = r * 0.694;
                p.polygon(
                    &[
                        map(0.5 - r, m),
                        map(0.5, m - h),
                        map(0.5 + r, m),
                        map(0.5, m + h),
                    ],
                    if j % 2 == 0 { ink } else { paper },
                );
            }
            disc(p, 0.5, m, 0.067, accent);
        }
        7 => {
            for j in 0..18 {
                let a = std::f32::consts::TAU * j as f32 / 18.;
                let q = |a: f32, r: f32| map(0.50 + 0.40 * r * a.cos(), m + 0.242 * r * a.sin());
                p.polygon(&[q(a, 0.), q(a, 1.), q(a + 0.16, 1.)], ink);
            }
            disc(p, 0.5, m, 0.16, accent);
            disc(p, 0.5, m, 0.059, paper);
        }
        2 => {
            quad(p, 0.08, 0.32, 0.92, 0.75, ink);
            for j in 0..8 {
                let x = 0.11 + 0.10 * j as f32;
                for y in [0.34, 0.686] {
                    quad(p, x, y, x + 0.067, y + 0.043, paper);
                }
            }
            disc(p, 0.5, 0.535, 0.183, paper);
            p.polygon(
                &[map(0.45, 0.461), map(0.45, 0.609), map(0.61, 0.534)],
                accent,
            );
        }
        6 => {
            for j in 0..5 {
                let theta = j as f32 * 1.257;
                disc(
                    p,
                    0.5 + 0.22 * theta.sin(),
                    m + 0.148 * theta.cos(),
                    0.135,
                    ink,
                );
            }
            disc(p, 0.50, m, 0.114, accent);
        }
        3 => {
            for j in 0..9 {
                let x = j as f32 * 0.087 + 0.105;
                let y = 0.083 + 0.16 * (j as f32 * 0.64).sin().abs();
                p.polygon(
                    &[
                        map(x, y),
                        map(x + 0.060, y),
                        map(x + 0.118, 0.57),
                        map(x + 0.058, 0.57),
                    ],
                    if j % 3 == 0 { accent } else { ink },
                );
            }
        }
        _ => {
            for j in 0..5 {
                let y = 0.335 + j as f32 * 0.092;
                p.polygon(
                    &[
                        map(0.07, y),
                        map(0.4, y + 0.054),
                        map(0.65, y - 0.043),
                        map(0.94, y),
                        map(0.93, y + 0.052),
                        map(0.65, y + 0.02),
                        map(0.4, y + 0.117),
                        map(0.07, y + 0.06),
                    ],
                    if j % 2 == 0 { ink } else { accent },
                );
            }
        }
    }
    label(
        p,
        ["09.12", "FRI 17", "VOL.3", "SUN 21"][i % 4],
        0.075,
        0.88,
        0.39,
        0.060,
        ink,
    );
    for j in 0..3 {
        let y = 0.88 + j as f32 * 0.023;
        quad(p, 0.55, y, 0.91 - hash(seed, j) * 0.12, y + 0.009, ink);
    }
    if i % 3 != 0 {
        p.translucent(
            &[
                map(0.33, -0.024),
                map(0.67, -0.039),
                map(0.65, 0.04),
                map(0.32, 0.048),
            ],
            0xF5EAC8,
            0.65,
        );
    }
    if curl > 0. {
        let lip = 1. - 0.175 * curl;
        p.translucent(
            &[map(0., lip), map(1., lip), map(1., 1.), map(0., 1.)],
            0x65344B,
            0.48 * curl,
        );
        p.polygon(
            &[
                map(0., 1.),
                map(1., 1.),
                map(0.98, 1. - 0.15 * curl),
                map(0.02, 1. - 0.082 * curl),
            ],
            0xE1D2BB,
        );
    }
}
const STRIDE: usize = 6;
pub(super) struct Stack(Vec<Painting>);
impl Stack {
    pub(super) fn new(cols: usize, rows: usize) -> Self {
        let mut paper = Painting::new(cols, rows);
        let p = &mut paper;
        p.wash(|[x, y], _| {
            mix(
                tint(0xC9C4BB),
                tint(0xF6F4E9),
                0.33 + 0.41 * (1. - y) + 0.12 * noise(x * 21., y * 18.),
            )
        });
        slogan(p);
        let mut layers = vec![p.clone()];
        for i in 0..WALL.len() {
            sheet(p, i, 0.);
            if (i + 1) % STRIDE == 0 {
                layers.push(p.clone());
            }
        }
        Self(layers)
    }
    pub(super) fn wall(&self, p: &mut Painting, t: f32) {
        let still = (0..WALL.len()).take_while(|i| t <= release(*i)).count();
        let layer = still / STRIDE;
        p.pixels.copy_from_slice(&self.0[layer].pixels);
        for i in layer * STRIDE..WALL.len() {
            sheet(p, i, t);
        }
    }
}
