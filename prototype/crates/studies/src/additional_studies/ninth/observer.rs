//! At supper, the near side of the glass belongs to the candles. The
//! silhouettes behind it share a pavement and a seated viewer's eye line.
use super::figure::*;
use super::*;

const EYE: f32 = 251.;
const SILL: f32 = 355.;
const LEFT: f32 = 76.;
const RIGHT: f32 = 944.;
const TOP: f32 = 34.;

pub(super) fn street(p: &mut Art) {
    p.fade(0., 0., 1020., 392., 0x11223e, 0x82b5c7);
    p.glow(533., 201., 454., 244., 0x457b9a, 0.87);
    for (x, y, w, h) in [
        (0., 101., 266., 287.),
        (223., 137., 109., 255.),
        (307., 184., 187., 220.),
        (469., 144., 117., 225.),
        (618., 188., 135., 184.),
        (734., 73., 272., 296.),
    ] {
        p.rect(x, y, w, h, 0x162e44);
        p.rect(x + 14., y - 11., w * 0.44, 17., 0x1d3847);
        p.rect(x - 6., y, w + 9., 6., 0x102138);
        p.rect(x + 47., y - 25., 12., 20., 0x22445a);
        for i in 0..(w / 29.) as i32 {
            let u = x + 13. + i as f32 * 29.;
            for j in 0..6 {
                let v = y + 14. + j as f32 * 37.;
                let key = hash(i + x as i32, 413 + j);
                let light = if key > 0.84 {
                    0xffc271
                } else if key < 0.26 {
                    0x4e7d93
                } else {
                    0x101c2e
                };
                p.rect(u, v, 14., 21., light);
                p.rect(u + 6.1, v, 1.8, 21., 0x1c3546);
                p.rect(u, v + 7., 14., 1.4, 0x183047);
                if key > 0.88 {
                    p.glow(u + 6., v + 6., 32., 31., 0xffb75f, 0.41)
                }
            }
        }
        p.glow(x + w * 0.4, 243., 234., 189., 0x5598ad, 0.67)
    }
    for j in 0..62 {
        let x = rnd(j) * 1020.;
        let y = 159. + rnd(j + 24) * 132.;
        let r = 2. + rnd(j + 312) * 7.;
        let lamp = if j % 3 == 0 { 0xffc273 } else { 0x94e1f3 };
        p.egg(x, y, r, r, 0.0, lamp, 0.93);
        p.glow(x, y, r * 5., r * 5., lamp, 0.42)
    }
    p.glow(371., 153., 208., 219., 0x9ac4cb, 0.28);
    p.area(0., 0., 1020., 377., |_, y, b| {
        mul(b, 0.65 + 0.16 * ease(35., 281., y))
    });
    soften(p, 4.3);
    soften(p, 2.4);
}
// Shoulder level and head height share the camera height of the table.
// The outside pavement is a step lower than the floor of the room.
fn watchers(p: &mut Art, t: f32) {
    let people = [
        (366., 168., 1.43),
        (840., 175., 1.59),
        (158., 174., 1.76),
        (548., 164., 1.73),
        (717., 187., 2.08),
        (239., 162., 2.11),
        (451., 181., 2.37),
    ];
    for (i, (x, height, s)) in people.into_iter().enumerate() {
        let j = i as f32;
        let pause = 1.6 * j + 0.8;
        let lean = ease(pause, pause + 1.93, t) * ease(pause + 6.65, pause + 3.46, t);
        let direction = if x > 510. { -1. } else { 1. };
        let air = (t * (1.16 + j * 0.07) + j * 1.72).sin();
        let k = direction * (1.3 * air + 5. * lean);
        let shoulder = EYE - (height - 30. - 132. + 0.38 * air) * s;
        let f = Frame::new((x, shoulder), s, 0.);
        let ink = [
            0x0d1520, 0x0a1018, 0x0b111c, 0x060911, 0x070912, 0x03050b, 0x04070c,
        ][i];
        let w = [0.88, 0.97, 1.04, 1.06, 1.01, 1.06, 1.11][i];
        let dx = k * 0.44;
        f.shape(
            p,
            &[
                (-6. + dx, -5.),
                (-15. * w + dx, -1.),
                (-22. * w + dx, 3.),
                (-24. * w + dx, 12.),
                (-23. * w, 48.),
                (-19. * w, 58.),
                (-20. * w, 111.),
                (20. * w, 111.),
                (19. * w, 58.),
                (24. * w, 47.),
                (23. * w + dx, 12.),
                (20. * w + dx, 3.),
                (15. * w + dx, -0.6),
                (5. + dx, -5.),
            ],
            ink,
        );
        f.poly(
            p,
            &[
                (-5.3 + k, -14.),
                (5.3 + k, -14.),
                (5.7 + dx, 1.),
                (-6. + dx, 1.),
            ],
            ink,
        );
        let h = Frame::new(
            f.at(k, -18.),
            s * (0.99 + 0.04 * w),
            direction * (lean * 0.16 + 0.028 * air),
        );
        h.shape(
            p,
            &[
                (-8.8, -1.),
                (-7.3, -8.4),
                (-2., -11.),
                (4.6, -10.),
                (8.7, -5.7),
                (8.5, 2.),
                (7., 6.),
                (3., 10.),
                (-3., 10.),
                (-7., 6.),
            ],
            ink,
        );
        if i == 2 || i == 4 {
            h.shape(
                p,
                &[
                    (-10., -3.),
                    (-8.6, -13.),
                    (-3., -14.),
                    (8., -13.),
                    (10., -3.),
                ],
                ink,
            );
            h.spot(p, 0., -3.5, 15., 1.65, ink, 1.);
        } else if i == 0 || i == 3 {
            h.shape(
                p,
                &[
                    (-8.6, -6.),
                    (-11., 2.),
                    (-13., 17.),
                    (11., 17.),
                    (10., 2.),
                    (7., -8.),
                ],
                ink,
            );
        } else if i == 4 {
            for j in 0..7 {
                let a = 3.1 + j as f32 * 0.47;
                h.spot(p, 7.3 * a.cos(), 8.3 * a.sin() - 1., 2.8, 3.5, ink, 1.)
            }
        }
        f.line(
            p,
            (-15. * w + dx, -1.),
            (-21. * w + dx, 3.),
            0.74,
            0x7ca9bb,
            0.47,
        );
        f.line(
            p,
            (14. * w + dx, -0.6),
            (20. * w + dx, 3.),
            0.54,
            0x91c3cd,
            0.52,
        );
    }
}
fn glazing(p: &mut Art, t: f32) {
    watchers(p, t);
    soften(p, 0.85);
    // Rain falls outside. On the pane, droplets collect, release, then
    // slide along the same narrow trails. Their lenses sample the scene.
    for i in 0..272 {
        let down = t * (342. + rnd(i + 8) * 225.) + 315. * rnd(i);
        let y = 12. + down.rem_euclid(373.);
        let length = 12. + 7. * rnd(i);
        let wind = 2.9 / length;
        let x = 78. + hash(i + 123, (down / 373.).floor() as i32) * 937. - (y - 12.) * wind;
        p.stroke(
            (x, y),
            (x - length * wind, y + length),
            0.78,
            0xb2e4ef,
            0.22,
        );
    }
    for (cx, cy, k) in [(410., 373., 0), (616., 391., 1)] {
        let sx = 510. + (cx - 510.) * 0.63;
        let sy = EYE + (cy - EYE) * 0.63;
        let glow = fire(t, k);
        p.glow(sx, sy, 36., 38., 0xff9542, 0.23 * glow);
        p.egg(sx, sy, 2.27, 6.4, -0.13, 0xffca6c, 0.56 * glow);
        p.line((sx, sy + 7.), (sx, sy + 37.), 4., 0x5b4443);
    }
    let glass = p.clone();
    for i in 0..286 {
        let r = 0.91 + 2.81 * rnd(i - 15).powi(2);
        let u = (rnd(i + 822) + t * (0.036 + 0.049 * rnd(i + 2))).fract();
        let travel = ease(0.12, 0.93, u);
        let y = TOP + 354. * travel;
        let track = |a: f32| 85. + rnd(i) * 853. + 1.33 * (a * 0.087 + 12. * rnd(i + 1)).sin();
        let x = track(y);
        let k = ease(0., 0.18, u) * ease(0.99, 0.84, u);
        if r > 1.8 {
            for j in 0..7 {
                let v = y - j as f32 * r * 2.;
                p.stroke(
                    (track(v), v),
                    (track(v - r * 2.), v - r * 2.),
                    r * 0.48,
                    0xc9e5ec,
                    0.15 * (1. - j as f32 * 0.12) * k,
                );
            }
        }
        p.area(x - r, y - r * 1.6, x + r, y + 1.4 * r, |a, b, c0| {
            let dx = (a - x) / r;
            let dy = (b - y) / (1.42 * r);
            let u = (dx * dx + dy * dy).sqrt();
            let highlight = ease(0.56, 0., (dx + 0.18).hypot(dy - 0.44));
            let shine = mix(
                mul(glass.at(x - 6. * dx, y - 8. * dy), 0.77 + 0.29 * dy),
                c(0xe2e9f6),
                highlight,
            );
            mix(c0, shine, k * ease(1.05, 0.72, u))
        })
    }
    p.area(LEFT, TOP, RIGHT, SILL, |x, y, b| {
        let haze = 0.066 + 0.096 * noise(x * 0.013, y * 0.019) * ease(231., 348., y);
        // Faint warm return from the interior separates the wool from
        // the night outside, while leaving the background lamps unaltered.
        let dark = ease(0.47, 0.05, b[1]);
        let candle = (1. - ((x - 502.) / 431.).powi(2)).max(0.) * ease(88., 329., y);
        let low = mix(
            mul(b, 1. + 0.33 * dark),
            c(0x7b5537),
            (0.012 + 0.037 * candle) * dark,
        );
        mix(low, c(0x435f7a), haze * 0.64)
    });
    // Frame edges after the rain. Foreground jambs and sill mask every
    // figure; no sleeve or fingertip can protrude into the dining room.
    for (x, y, w, h) in [
        (0., 0., LEFT, 600.),
        (RIGHT, 0., 1020. - RIGHT, 600.),
        (0., 0., 1020., TOP),
        (0., SILL, 1020., 600. - SILL),
    ] {
        p.fade(x, y, w, h, 0x221b24, 0x392427);
    }
    for (x, w) in [(55., 23.), (296., 14.), (623., 13.), (941., 23.)] {
        p.rect(x, TOP - 2., w, 325., 0x111421);
        p.rect(x + 2., TOP, w * 0.19, 321., 0x6f5143);
        p.rect(x + w - 2., TOP, 1.7, 319., 0x866754);
        p.rect(x + w - 4., TOP, 1.5, 318., 0x2c252d)
    }
    p.rect(54., 17., 911., 18., 0x10131e);
    p.rect(55., 15., 908., 3., 0x573d30);
    p.rect(47., SILL - 5., 924., 13., 0x201e26);
    p.rect(42., SILL + 7., 938., 14., 0x14141d);
    p.fade(38., SILL + 2., 947., 9., 0x88533a, 0x4c302a);
    p.rect(42., SILL + 8., 933., 1.75, 0xce8552);
}
fn fire(t: f32, i: i32) -> f32 {
    0.82 + 0.095 * (t * 3.24 + i as f32 * 2.28).sin()
        + 0.06 * (4.97 * t + i as f32 * 0.27).sin()
        + 0.07 * (8.56 * t + i as f32).sin()
}

fn glass(p: &mut Art, x: f32, y: f32, s: f32, lean: f32) {
    let f = Frame::new((x, y), s, 0.);
    f.spot(p, 0., 0., 15., 3.6, 0x58312c, 0.86);
    f.spot(p, 0., -1., 13., 3.4, 0xfee3b3, 0.42);
    f.spot(p, -1., -2., 9., 2.1, 0x6d392c, 0.35);
    f.line(p, (-0.8, -1.), (-0.8, -33.), 2.3, 0xffda9e, 0.74);
    f.line(p, (0.62, -2.), (0.62, -33.), 1.51, 0x6b3c2c, 0.59);
    f.wash(
        p,
        &[
            (-1., -29.),
            (-16., -41.),
            (-16., -61.),
            (-12., -70.),
            (12., -70.),
            (17., -49.),
            (14., -39.),
            (4., -32.),
        ],
        0xbec4bf,
        0.33,
    );
    f.wash(
        p,
        &[
            (-15., -52.),
            (15., -52.),
            (12., -40.),
            (1., -33.),
            (-10., -38.),
        ],
        0x4f1622,
        0.95,
    );
    f.spot(p, 0., -52., 15.4, 3.65, 0x74232c, 1.);
    f.spot(p, lean * 8., -52., 5., 2.25, 0xe15b32, 0.76);
    for i in [-1., 1.] {
        let col = if i == lean { 0xffeed4 } else { 0xad9b8d };
        f.curve(
            p,
            (i * 12., -70.),
            (i * 25., -38.),
            (i * 1., -31.),
            1.42,
            col,
        );
        f.line(p, (i * 11., -64.), (i * 12., -46.), 1.73, col, 0.69);
    }
    p.arc(
        x,
        y - 70. * s,
        12.4 * s,
        3.5 * s,
        0.,
        TAU,
        1.18 * s,
        0xffebc8,
    );
    f.spot(p, lean * 12., -50., 1.7, 4.89, 0xffe6ac, 1.);
}

fn candle(p: &mut Art, x: f32, y: f32, s: f32, t: f32, i: i32) {
    let energy = fire(t, i);
    let q = Frame::new((x, y), s, 0.);
    let dx = (t * 4.3 + i as f32 * 4.).sin() * 1.76 + (2. * t).sin();
    q.spot(p, 0., 0.5, 28., 5.6, 0x533127, 0.69);
    q.spot(p, 0., -1., 23., 5., 0x3f2722, 1.);
    q.spot(p, 0., -3., 21., 4.3, 0xbb7741, 1.);
    q.spot(p, 0., -4., 17., 3.47, 0x76402d, 1.);
    q.spot(p, 0., -7., 10., 4.6, 0x3b211e, 1.);
    q.shape(
        p,
        &[
            (-7., -5.),
            (-6., -14.),
            (-10., -19.),
            (-10., -23.),
            (10., -23.),
            (6., -12.),
            (8., -5.),
        ],
        0x6e3922,
    );
    q.line(p, (-4., -20.), (-3., -6.), 3., 0xf8ce75, 0.82);
    q.line(p, (-9., -22.), (9., -22.), 2., 0xf2ae52, 0.94);
    q.poly(
        p,
        &[(-6., -22.), (-6., -80.), (6., -80.), (5.4, -22.)],
        0xf7cb85,
    );
    q.line(p, (4., -22.), (4., -79.), 2.4, 0x9d5636, 0.69);
    q.line(p, (-3., -61.), (-3., -26.), 2., 0xffeba2, 0.9);
    q.line(p, (-5., -79.), (-6.5, -63.), 2.6, 0xffedbe, 0.98);
    q.spot(p, 0.0, -80., 6., 2.1, 0xe6be8d, 1.);
    q.line(p, (0., -80.), (-1., -86.), 1.4, 0x442415, 0.97);
    let a = q.at(0., -93.);
    p.glow(a.0, a.1, 129. * s, 154. * s, 0xff9636, 0.21 * energy);
    p.glow(a.0, a.1, 58. * s, 69. * s, 0xffba43, 0.36 * energy);
    p.glow(a.0, a.1, 20. * s, 28. * s, 0xffe272, 0.59 * energy);
    q.shape(
        p,
        &[
            (-0.8, -82.),
            (-5., -90.),
            (-4., -95.),
            (dx, -91. - 17. * energy),
            (4., -94.),
            (4., -87.),
        ],
        0xffba43,
    );
    q.shape(
        p,
        &[
            (0., -84.),
            (-3., -89.),
            (dx * 0.7, -88. - 12. * energy),
            (2.9, -89.),
        ],
        0xffffd2,
    );
    q.spot(p, 0., -86., 2., 3., 0xffedd2, 0.8)
}

// Same room and horizon. Place the two pairs along the two long edges.
// Invert the table's projection once for each row and project its rims,
// so even the cutlery and the near side of a plate obey the same sightline.
const HEIGHT: f32 = 39.;
const FOCAL: f32 = 920.;
const ROWS: [f32; 2] = [202., 124.];
fn table(x: f32, z: f32) -> Pt {
    (510. + FOCAL * x / z, EYE + HEIGHT * FOCAL / z)
}
fn setting(p: &mut Art, side: f32, z: f32) {
    let k = FOCAL / z;
    let center = side * 48.;
    // Project rings as horizontal circles, including their far & near rims.
    let rim = |p: &mut Art, r: f32, h: f32, col: u32, shift: f32| {
        let mut pts = [(0., 0.); 40];
        for (i, q) in pts.iter_mut().enumerate() {
            let theta = i as f32 * TAU / 40.;
            let depth = z + r * theta.sin();
            let x = center + r * theta.cos() + side * shift;
            *q = (510. + FOCAL * x / depth, EYE + (HEIGHT - h) * FOCAL / depth);
        }
        p.poly(&pts, col)
    };
    rim(p, 13.9, 0., 0x361f21, 1.9);
    rim(p, 13.2, 1.4, 0x8e5840, 0.1);
    rim(p, 13.4, 2.1, 0xf5c990, 0.);
    rim(p, 11.8, 2.1, 0x936344, 0.);
    rim(p, 11.35, 2.08, 0xffdba6, 0.);
    rim(p, 9.6, 1.5, 0xc69169, 0.);
    rim(p, 8.7, 1.45, 0xe9b781, 0.);
    let meal = Frame::rotated(table(center, z), -side * k, k, 0.);
    // A small portion, slightly below the lip of the dish at the far side.
    meal.spot(p, -0.4, -1.92, 7.53, 7.5 * HEIGHT / z, 0xac6840, 0.8);
    for n in 0..4 {
        let x = -6.1 + 1.74 * n as f32;
        let y = -2.56 + (n as f32 * 1.83).sin() * 0.29;
        meal.shape(
            p,
            &[
                (x - 1.11, y + 0.52),
                (x - 0.83, y - 1.23),
                (x + 0.91, y - 1.76),
                (x + 1.49, y - 0.6),
                (x + 1.5, y + 0.81),
                (x, y + 0.97),
            ],
            0x723925,
        );
        meal.spot(p, x + 0.37, y - 1.04, 1.08, 0.67, 0xb85727, 1.);
        meal.line(
            p,
            (x - 0.28, y - 1.27),
            (x + 0.54, y - 1.57),
            0.22,
            0xffdb94,
            0.76,
        );
    }
    for n in 0..20 {
        let rad = 3.1 * hash(n, z as i32).sqrt();
        let x = 4.2 + rad * (2.4 * n as f32).cos();
        let y = rad * HEIGHT / z * (2.4 * n as f32).sin() - 3.14;
        let fill = [0x495324, 0xb3441a, 0x61712f, 0x752d19, 0xa98937][n as usize % 5];
        meal.spot(p, x, y, 1.11, 0.74, fill, 1.);
        meal.line(p, (x, y - 0.45), (x + 0.39, y - 0.71), 0.19, 0xffe994, 0.71);
    }
    // The utensils run away from the person's elbow, parallel to the
    // short side of the table. The glass belongs to that same setting.
    for sign in [-1., 1.] {
        let d = z + if sign > 0. { 15.6 + z * 0.074 } else { -16. };
        let k = FOCAL / d;
        let (x, y) = table(side * 58., d);
        let (u, _) = table(side * 38., d);
        p.stroke((x, y), (u, y), 1.69 * k, 0x351e1c, 0.89);
        p.line((x, y - k * 0.51), (u, y - k * 0.51), 1.1 * k, 0xbc8e67);
        p.line((x, y - k * 0.83), (u, y - k * 0.83), 0.39 * k, 0xffe6b6);
        if sign == side {
            for j in -1..=1 {
                let v = y - k * (0.62 + 0.6 * j as f32);
                p.line(
                    (u + side * 2. * k, v),
                    (u - side * 2.7 * k, v),
                    0.44 * k,
                    0xffda97,
                )
            }
        } else {
            p.poly(
                &[
                    (u + side * k * 6., y),
                    (u + side * k * 6., y - k * 1.65),
                    (u - side * 2.3 * k, y - 1.47 * k),
                    (u - side * 3.2 * k, y - 0.51 * k),
                ],
                0xeac292,
            )
        }
    }
}
fn bottle(p: &mut Art) {
    let f = Frame::new((808., 476.), 1., 0.);
    f.spot(p, 8., 2., 31., 6.3, 0x2b1e27, 0.77);
    f.shape(
        p,
        &[
            (-20., -4.),
            (-20., -68.),
            (-17., -79.),
            (-9., -88.),
            (-7., -125.),
            (7., -125.),
            (9., -88.),
            (19., -76.),
            (21., -63.),
            (21., -4.),
            (10., 0.5),
            (-11., 0.5),
        ],
        0x111821,
    );
    f.poly(
        p,
        &[(-8., -123.), (-9., -133.), (9., -133.), (8., -123.)],
        0x3f1821,
    );
    f.line(p, (-8., -129.), (8., -129.), 1.6, 0xdf8640, 0.81);
    f.wash(
        p,
        &[
            (-17., -4.),
            (-16., -73.),
            (-7., -83.),
            (-5., -118.),
            (-4., -83.),
            (-12., -70.),
            (-9., -8.),
        ],
        0x866542,
        0.87,
    );
    f.line(p, (-17., -70.), (-17., -12.), 1.33, 0xffb359, 0.8);
    f.shape(
        p,
        &[
            (-17., -53.),
            (16., -53.),
            (16., -20.),
            (8., -18.),
            (-16., -21.),
        ],
        0xb1875f,
    );
    f.line(p, (-15., -50.), (14., -50.), 1.5, 0x512a1e, 0.96);
    f.line(p, (-15., -23.), (14., -22.), 1.34, 0x5f2625, 0.87);
    f.spot(p, -2., -39., 7.3, 8.96, 0x703332, 0.93);
    f.spot(p, -3., -40., 4.67, 6., 0xe0a750, 0.78);
    for j in 0..3 {
        f.line(
            p,
            (-10., -31. + j as f32 * 2.7),
            (10., -31. + j as f32 * 2.7),
            1.11,
            0x652e1e,
            0.94,
        )
    }
}
pub(super) fn supper(p: &mut Art, _: &Art, t: f32) {
    glazing(p, t);
    let a = fire(t, 0);
    let b = fire(t, 1);
    // Linen, lit from two separate heights. The two near place settings
    // follow the same vanishing point as the far edge of the table.
    p.area(0., 393., 1020., 600., |x, y, col| {
        let q = (y - 391.) / (391. - EYE);
        let u = (x - 510.) / (1. + q);
        if u.abs() > 273. {
            return col;
        }
        let fold = 0.796
            + noise(u * 0.029, y * 0.009) * 0.112
            + 0.016 * (u * 0.132 + noise(u * 0.027, y * 0.024)).sin();
        let v = grad(0x8c6254, 0xffd394, 0.24 + 0.77 * fold);
        let lamp =
            |cx: f32, cy: f32| 1. / (1. + ((x - cx) / 160.).powi(2) + ((y - cy) / 87.).powi(2));
        let flick = a * lamp(410., 466.) + b * lamp(616., 490.);
        let border = (u.abs() - 238.).abs();
        let cloth = if border < 2. || (5.0..7.).contains(&border) {
            mul(v, 0.56)
        } else {
            v
        };
        mul(cloth, (0.20 + 0.021 * noise(x, y) + 0.62 * flick) * fold)
    });
    for side in [-1., 1.] {
        setting(p, side, ROWS[0]);
        let (x, y) = table(side * 32., ROWS[0] + 12.);
        glass(p, x, y, 0.81, -side);
    }
    p.veil(
        &[(798., 479.), (826., 467.), (941., 514.), (934., 548.)],
        0x1d1721,
        0.33,
    );
    bottle(p);
    candle(p, 410., 465., 1., t, 0);
    candle(p, 616., 481., 0.987, t, 1);
    for side in [-1., 1.] {
        setting(p, side, ROWS[1]);
        let (x, y) = table(side * 26., ROWS[1] + 13.);
        glass(p, x, y, 1.26, -side);
    }
    let q = Frame::new((512., 506.), 1., 0.);
    q.spot(p, 1., 4., 87., 14., 0x5b322b, 0.75);
    q.spot(p, 1., 0., 73., 13., 0xf5c984, 0.9);
    q.spot(p, 0., 0., 57., 9., 0x773e2a, 0.82);
    q.shape(
        p,
        &[
            (-64., -28.),
            (-57., -9.),
            (-32., 1.),
            (31., 1.),
            (57., -11.),
            (63., -28.),
        ],
        0xab6140,
    );
    q.wash(
        p,
        &[(-59., -24.), (-39., -8.), (18., 0.16), (-46., -6.)],
        0xffc783,
        0.68,
    );
    q.spot(p, 0., -28., 64., 14., 0xffdfa1, 1.);
    q.spot(p, 0., -28., 59., 11., 0x7d3421, 1.);
    q.spot(p, 1., -26., 57., 9., 0xc5551e, 1.);
    q.spot(p, -16., -26., 24., 2.42, 0xf99842, 0.88);
    for i in 0..17 {
        let x = 29. * (i as f32 * 2.72).cos();
        let y = -26. + rnd(i + 52) * 6.;
        q.spot(p, x, y, 2.7, 1.32, 0x544021, 0.87);
    }
    p.area(437., 363., 587., 479., |x, y, color| {
        let h = (479. - y) / 116.;
        let dr = (t * 1.83 - 8. * h).sin() * (15. * h);
        let u = x - 514. - dr;
        let steam = steam_density(u, h, t);
        mix(color, c(0xffebcd), steam * 0.52)
    })
}
fn steam_density(x: f32, h: f32, t: f32) -> f32 {
    let intensity = noise(x * 0.078 + t * 0.43, 6. * h - t * 1.22);
    let w = 24. + 28. * h;
    let v = (x + (9. * h + 1.5 * t).sin() * 24. * h).abs();
    ease(w, 2., v) * ease(0.99, 0.08, h) * ease(0.0, 0.11, h) * intensity
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_place_settings_stay_inside_the_table_edges() {
        for z in ROWS {
            for side in [-1., 1.] {
                for dx in [-14., 14.] {
                    for dz in [-14., 14.] {
                        let (x, y) = table(side * 48. + dx, z + dz);
                        let edge = 273. * (y - EYE) / (391. - EYE);
                        assert!((x - 510.).abs() < edge && (393. ..600.).contains(&y));
                    }
                }
            }
        }
    }
}
