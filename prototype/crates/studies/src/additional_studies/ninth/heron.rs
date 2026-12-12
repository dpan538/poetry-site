//! Close focus on the black-crowned night heron. Coordinates are relative
//! to the toes resting on the old piling. A camera move never enlarges a
//! raster of the bird; the plumage is redrawn at its projected size.
use super::figure::*;
use super::*;
const START: Pt = (641., 414.);
const WIDE: f32 = 0.095;
const CLOSE: f32 = 0.294 * 4.28;
const TIDE: f32 = 72.;

struct View {
    foot: Pt,
    zoom: f32,
    k: f32,
}
impl View {
    fn at(t: f32) -> Self {
        let k = ease(0.77, 15.77, t);
        // Ease in log focal length. Pan and tilt follow the same optical
        // centre as the water, so the piling never drifts over the ripples.
        let zoom = (CLOSE / WIDE).powf(k);
        let framing = (zoom - 1.) / (CLOSE / WIDE - 1.);
        let foot = (
            lerp(START.0, 398., k),
            lerp(START.1, 667., framing) - 30. * (PI * k).sin().powi(2),
        );
        Self { foot, zoom, k }
    }
    fn sample(&self, x: f32, y: f32) -> Pt {
        (
            START.0 + (x - self.foot.0) / self.zoom,
            START.1 + (y - self.foot.1) / self.zoom,
        )
    }
}

// Fill a smooth contour, then brush in local coordinates. Only the newly
// filled area receives the texture; the air and water remain visible in gaps.
fn plumage(p: &mut Art, f: Frame, pts: &[Pt], tone: u32, paint: impl Fn(f32, f32) -> Color) {
    f.shape(p, pts, tone);
    let mut lo = (1020_f32, 600_f32);
    let mut hi = (0_f32, 0_f32);
    for &(x, y) in pts {
        let (u, v) = f.at(x, y);
        lo = (lo.0.min(u), lo.1.min(v));
        hi = (hi.0.max(u), hi.1.max(v))
    }
    let ink = c(tone);
    let xx = 1. / (f.x.0 * f.x.0 + f.x.1 * f.x.1);
    let yy = 1. / (f.y.0 * f.y.0 + f.y.1 * f.y.1);
    p.area(lo.0 - 8., lo.1 - 8., hi.0 + 8., hi.1 + 8., |x, y, b| {
        if (ink[0] - b[0]).abs() + (ink[1] - b[1]).abs() + (ink[2] - b[2]).abs() > 0.006 {
            return b;
        }
        let (dx, dy) = (x - f.o.0, y - f.o.1);
        paint(
            (dx * f.x.0 + dy * f.x.1) * xx,
            (dx * f.y.0 + dy * f.y.1) * yy,
        )
    })
}

fn post(p: &mut Art, f: Frame) {
    for (x, y, w, seed) in [
        (-64., 24., 16., 3),
        (-38., 13., 18., 5),
        (3., 3., 41., 9),
        (45., -5., 21., 17),
    ] {
        let q = Frame::new(f.at(x, y), len(f.x), 0.);
        let h = TIDE - y;
        plumage(
            p,
            q,
            &[
                (-w, h),
                (-w * 0.98, 16.),
                (-w * 0.86, 3.),
                (-w * 0.41, -2.),
                (-w * 0.12, 5.),
                (0.11 * w, 1.),
                (0.64 * w, -2.),
                (0.95 * w, 3.),
                (w, h),
            ],
            0x3c3934,
            |u, v| {
                let fibers =
                    noise(0.46 * u + seed as f32, 0.046 * v) + 0.4 * noise(u * 0.15, v * 0.015);
                let light = ease(0.94, -0.77, u / w) * 0.68 + 0.21 * ease(19., 2., v);
                let bark = grad(0x121921, 0xb0a595, light * (0.29 + fibers * 0.73));
                let moss = noise(u * 0.11, (v + seed as f32) * 0.11);
                let paint = mix(bark, c(0x557061), 0.63 * ease(0.62, 0.95, moss));
                mul(paint, 0.44 + 0.56 * ease(h, h - 32., v))
            },
        );
        q.line(p, (-w * 0.85, 3.), (-w * 0.95, 29.), 1.84, 0xacc5ca, 0.71);
        q.line(p, (w * 0.41, 6.), (w * 0.22, h * 0.57), 1.6, 0x13181f, 0.81);
        q.line(
            p,
            (w * 0.47, 5.),
            (w * 0.29, h * 0.57),
            0.88,
            0x938776,
            0.71,
        );
    }
}

fn shanks(p: &mut Art, f: Frame) {
    for (x, angle, col, light) in [
        (-13., -4., 0x867261, 0xcba776),
        (12., 3., 0xb99770, 0xf5ddb7),
    ] {
        f.shape(
            p,
            &[
                (x - 4., -162.),
                (x + 10., -147.),
                (x + 5., -100.),
                (x + 4.8 + angle, -77.),
                (x + 5. + angle, -19.),
                (x + 7., -4.),
                (x + 12., 1.),
                (x - 3., 1.),
                (x - 6., -15.),
                (x - 7. + angle, -68.),
                (x - 8., -81.),
                (x - 6., -95.),
            ],
            col,
        );
        f.line(p, (x - 4. + angle, -78.), (x - 4., -9.), 4.23, light, 0.59);
        f.line(
            p,
            (x + 3. + angle, -88.),
            (x + 3., -7.),
            2.66,
            0x4c4146,
            0.77,
        );
        for i in 0..14 {
            let k = i as f32 / 14.;
            let a = x + angle * k;
            let y = -9. - k * 64.;
            f.line(p, (a - 4., y), (a + 0.1, y + 0.75), 0.7, 0x685057, 0.48)
        }
        f.curve(p, (x, -3.), (x + 12., -8.), (x + 21., 3.), 4.12, col);
        f.line(p, (x + 20., 2.), (x + 21., 8.), 1.9, 0x211c23, 0.96)
    }
}

// The narrow, trailing primaries emerge from below the broader secondaries.
// Feather lengths reduce towards the shoulder and the overlapping shafts
// curve in the direction of the wing, from upper right to lower left.
fn feather(p: &mut Art, f: Frame, base: Pt, tip: Pt, width: f32, col: u32, light: u32, k: f32) {
    let a = f.at(base.0, base.1);
    let b = f.at(tip.0, tip.1);
    let q = Frame::to(a, b, width * len(f.x));
    q.wash(
        p,
        &[
            (-0.2, 0.0),
            (0.77, 0.15),
            (0.84, 0.6),
            (0.6, 0.81),
            (0.25, 0.97),
            (-0.11, 1.),
            (-0.36, 0.91),
            (-0.49, 0.62),
            (-0.53, 0.28),
        ],
        0x1e2d44,
        k * 0.263,
    );
    q.wash(
        p,
        &[
            (-0.25, -0.021),
            (0.64, 0.16),
            (0.72, 0.49),
            (0.51, 0.77),
            (0.23, 0.94),
            (-0.13, 0.97),
            (-0.4, 0.85),
            (-0.57, 0.48),
            (-0.59, 0.18),
        ],
        col,
        k * 0.83,
    );
    let mid = shift(point(a, b, 0.49), 0.083 * (b.1 - a.1), -0.083 * (b.0 - a.0));
    let end = point(b, mid, 0.13);
    let mut last = a;
    for i in 1..=8 {
        let v = i as f32 / 8.;
        let u = quad(a, mid, end, v);
        p.stroke(last, u, 1.08 * len(f.x), light, k * 0.54 * v);
        last = u
    }
}
fn torso(p: &mut Art, f: Frame, t: f32) {
    let breath = 1.36 * (t * 2.15).sin();
    // Underside of the tail, then the tucked breast and the rump.
    f.shape(
        p,
        &[
            (-127., -204.),
            (-53., -207.),
            (-51., -91.),
            (-117., -56.),
            (-155., -76.),
        ],
        0x38475b,
    );
    plumage(
        p,
        f,
        &[
            (-135., -118.),
            (-125., -237.),
            (-80., -340.),
            (-21., -400.),
            (48., -410.),
            (139., -394.),
            (163. + breath, -376.),
            (151. + breath, -293.),
            (107., -224.),
            (69., -161.),
            (15., -112.),
            (-33., -83.),
            (-91., -76.),
        ],
        0xc0cbda,
        |x, y| {
            let v = ease(-102., -355., y);
            let u = ease(-89., 138., x);
            let barbs = noise((x + 0.4 * y) * 0.74, y * 0.046) - 0.5;
            let tuft = noise(x * 0.067 + y * 0.021, y * 0.024) - 0.5;
            let bright = 0.13 + 0.43 * v + 0.42 * u + tuft * 0.12 + barbs * 0.081;
            let silk = grad(0x283349, 0xd4e2eb, bright);
            mix(silk, c(0xf3f1e7), 0.76 * ease(-272., -363., y) * u)
        },
    );
    for i in 0..204 {
        let k = rnd(i - 17);
        let y = -355. + k * 194.;
        let x = 126. - k * k * 69. - 39. * rnd(i + 47);
        f.line(
            p,
            (x, y),
            (x - 4. - 8. * k, y + 9. + 11. * rnd(i + 13)),
            0.87,
            0x657283,
            0.15 + 0.24 * rnd(i),
        )
    }

    plumage(
        p,
        f,
        &[
            (-4., -393.),
            (67., -385.),
            (106., -336.),
            (105., -273.),
            (73., -201.),
            (18., -145.),
            (-52., -87.),
            (-106., -43.),
            (-143., -37.),
            (-153., -93.),
            (-143., -200.),
            (-114., -291.),
            (-75., -359.),
        ],
        0x657a90,
        |x, y| {
            let k = (x + 0.58 * y + 261.) * 0.008;
            let feather = noise((x + 0.51 * y) * 0.4, y * 0.061) - 0.5;
            let tex = 0.13 * noise(x * 0.023 + y * 0.016, y * 0.083);
            grad(
                0x2a3952,
                0xb5c7d7,
                0.42 + 0.45 * k - 0.42 * k * k + tex + 0.08 * feather,
            )
        },
    );
    for j in 0..9 {
        let k = j as f32 / 8.;
        let base = (-82. + 102. * k, -261. + 19. * k);
        let tip = (
            -142. + 76. * k,
            -42. - 47. * k + 12. * (k * PI).sin() + 14. * rnd(j),
        );
        feather(
            p,
            f,
            base,
            tip,
            18. + 5. * k,
            if j < 4 { 0x617890 } else { 0x5c728b },
            0x9fb3bf,
            0.82,
        );
    }
    for j in 0..9 {
        let k = j as f32 / 8.;
        let base = (-71. + 131. * k, -290. - 44. * k);
        let tip = (-143. + 171. * k, -84. - 62. * k * k + 19. * rnd(j + 64));
        feather(
            p,
            f,
            base,
            tip,
            27.,
            if j < 5 { 0x8597ae } else { 0x9facc2 },
            0xc5d7e3,
            0.61,
        )
    }
    for j in 0..10 {
        let k = j as f32 / 9.;
        let base = (-63. + 147. * k, -337. - 10. * k);
        let tip = (-121. + 193. * k, -135. - 76. * k * k + 25. * rnd(j - 73));
        feather(p, f, base, tip, 36., 0xadbbc9, 0xe2e4e6, 0.53)
    }
    // A soft cover of shorter feathers over the joints of the wing.
    f.wash(
        p,
        &[
            (-101., -277.),
            (-53., -356.),
            (31., -378.),
            (79., -357.),
            (95., -302.),
            (69., -240.),
            (-9., -214.),
            (-88., -193.),
        ],
        0x9cacc1,
        0.29,
    );
    for j in 0..16 {
        let k = j as f32 / 15.;
        let a = (-57. + 129. * k, -339. + 7. * k);
        let b = (-117. + 186. * k, -199. - 67. * k * k + 38. * rnd(j + 57));
        feather(p, f, a, b, 21.3, 0x9eadc3, 0xe4e9f0, 0.28)
    }

    // Fine barbs run obliquely into the primaries. Their angle follows
    // the local sweep of the folded wing rather than a repeating row.
    for j in 0..1620 {
        let v = rnd(j + 731);
        let y = -118. - v * 205.;
        let u = rnd(j * 3 + 71);
        let width = (69. + 174. * v).min(186.);
        let x = -123. + 47. * v.powi(3) + u * (width - 36. * v.powi(2));
        let tilt = 0.32 + 0.32 * u + 0.17 * v;
        let skip = (x + 41. + 0.24 * (y + 300.)) * 0.3;
        let l = (4. + 23. * rnd(j + 176)) * (1. - 0.33 * v);
        let a = (x, y);
        let b = shift(a, l * tilt, -l);
        let col = if skip.sin() * 0.32 + rnd(j + 315) < 0.52 {
            0xdae4ed
        } else {
            0x253455
        };
        f.line(p, a, b, 0.74, col, 0.021 + 0.127 * rnd(j * 3 - 36));
    }
    // The slate back wraps over the pale mantle and tapers into the folded wing.
    plumage(
        p,
        f,
        &[
            (-146., -139.),
            (-130., -250.),
            (-102., -329.),
            (-52., -398.),
            (15., -429.),
            (51., -428.),
            (65., -389.),
            (21., -349.),
            (-41., -307.),
            (-97., -237.),
        ],
        0x293d53,
        |x, y| {
            let rim = ease(0.9, 0.19, ((x + 0.45 * y + 229.) * 0.02).abs());
            let filaments = noise(0.63 * (x + y * 0.63), y * 0.031);
            grad(0x0d1a2c, 0x60809e, 0.22 + 0.38 * rim + 0.25 * filaments)
        },
    );
    for j in 0..13 {
        let k = j as f32 / 12.;
        let (x, y) = (-111. + 146. * k, -273. - 133. * k);
        let ln = 49. + 26. * rnd(j + 52);
        let angle = 1.96 + 0.49 * k;
        feather(
            p,
            f,
            (x, y),
            rot(x, y, ln, angle),
            8.6,
            0x243b51,
            0x8ba9bf,
            0.57,
        )
    }
    for j in 0..106 {
        let u = rnd(j + 773);
        let x = -71. + 119. * u + 8. * rnd(j);
        let y = -327. - 78. * u - 11. * rnd(j + 617);
        let a = rot(x, y, 14. + 29. * rnd(j + 4), 2.02 + 0.39 * u);
        f.line(
            p,
            (x, y),
            a,
            0.71,
            if j % 3 == 0 { 0xa7c1d5 } else { 0x172b46 },
            0.48,
        )
    }
}

fn look(p: &mut Art, f: Frame, t: f32) {
    let watch = ease(4.21, 6.17, t) * ease(8.76, 7.36, t);
    let listen = ease(9.8, 11.38, t) * ease(14.98, 13.4, t);
    let angle = 0.014 + 0.218 * watch - 0.057 * listen + 0.013 * (t * 1.52).sin();
    // Rotate forward about the nape, then extend the neck a few millimetres.
    // The bill, mask, red iris and trailing plumes share that rotation.
    let scale = len(f.x);
    let hinge = f.at(56. + 6. * watch, -410. + 1.72 * (1.73 * t).sin());
    let eye = Frame::new(hinge, scale, angle).at(82., -27.);
    let h = Frame::new(eye, scale, angle);
    for j in 0..2 {
        let a = j as f32;
        let x = -213. + a * 25.;
        let tail = 1.6 * (t * 2.15).sin() + 0.84 * (t * 4.04 + a).cos();
        h.curve(
            p,
            (-78., -9. + a),
            (-171., -9. + 10. * a),
            (x, 59. + tail + 3. * a),
            1.34 - a * 0.28,
            0xe6e1d3,
        )
    }

    plumage(
        p,
        h,
        &[
            (-114., 7.),
            (-83., -5.),
            (-55., -17.),
            (-12., -21.),
            (16., -15.),
            (38., 2.),
            (52., 11.),
            (67., 29.),
            (56., 45.),
            (29., 53.),
            (19., 59.),
            (-8., 78.),
            (-29., 78.),
            (-58., 60.),
            (-111., 31.),
            (-129., 19.),
        ],
        0xc1cfdb,
        |x, y| {
            let down = noise((x - 0.48 * y) * 0.68, y * 0.067) - 0.5;
            let dim = ease(49., 96., y);
            let shade = ease(6., -83., x) * 0.31 + dim * 0.4 + 0.18 * down;
            let white = grad(0xfaf5e7, 0x93acc1, shade);
            let jaw = ease(25., 0., (y - 42. - 0.12 * x).abs()) * ease(-47., 45., x);
            mix(white, c(0x687785), jaw * 0.26)
        },
    );
    // The short light feathers overlap the breast across the fold.
    for i in 0..158 {
        let k = rnd(i + 8991);
        let x = -126. + 71. * k;
        let y = 13. + 44. * k - 7. * rnd(i + 65);
        h.line(
            p,
            (x, y),
            (x - 4. + 8. * k, y + 4.4 + 6. * rnd(i + 273)),
            1.28,
            if i % 3 == 0 { 0x9caec0 } else { 0xe9e9e7 },
            0.31 * rnd(i + 24),
        )
    }
    for i in 0..195 {
        let k = rnd(i + 75);
        let u = -99. + k * 115.;
        let y = 29. + 39. * (k * 1.63).sin() - 17. * rnd(i + 11);
        let dx = 12. - k * 22.;
        let v = 7. + 19. * rnd(i + 540);
        h.line(
            p,
            (u, y),
            (u + dx, y + v),
            0.96,
            if i % 3 == 0 { 0x8097ad } else { 0xe9eff5 },
            0.27 * rnd(i + 85),
        )
    }
    for i in 0..63 {
        let u = -112. + 83. * rnd(i + 192);
        let v = 27. + 22. * rnd(i + 118);
        h.line(
            p,
            (u, v),
            (u + 6., v + 16. + 9. * rnd(i + 63)),
            0.91,
            0x7d8e9f,
            0.143 * rnd(i + 5),
        );
    }
    // A black crown ending in the characteristic white eyebrow.
    plumage(
        p,
        h,
        &[
            (-126., 12.),
            (-94., -8.),
            (-65., -25.),
            (-34., -33.8),
            (-9., -31.),
            (13., -23.),
            (30., -9.),
            (39., 0.49),
            (27., 0.41),
            (13., -9.),
            (-4., -12.),
            (-24., 0.15),
            (-44., -6.),
            (-70., -7.),
            (-92., 1.),
        ],
        0x162336,
        |x, y| {
            let edge = y + 33. - 0.0052 * (x + 33.).powi(2);
            let lines = noise(x * 0.067, 0.82 * edge);
            grad(
                0x071325,
                0x54718c,
                0.22 * lines + 0.78 * ease(14., 0., edge),
            )
        },
    );
    for j in 0..57 {
        let u = -87. + 71. * rnd(133 + j);
        let v = -28. + 0.0065 * (u + 38.).powi(2) + rnd(j + 614) * 10.;
        h.line(
            p,
            (u, v),
            (u - 18., v + 2.7 + 0.17 * (-u - 37.)),
            0.78,
            0x819bb9,
            0.29 * rnd(j + 377),
        )
    }
    h.wash(
        p,
        &[
            (-47., -7.),
            (-22., -3.),
            (-3., -12.),
            (17., -6.),
            (37., 0.96),
            (51., 12.),
            (27., 13.),
            (-3., 9.),
            (-26., 2.8),
        ],
        0xf4eee2,
        0.9,
    );
    h.shape(
        p,
        &[
            (-14., -4.),
            (-3., -10.),
            (11., -8.),
            (23., 3.),
            (49., 7.),
            (57., 24.),
            (37., 19.),
            (19., 21.),
            (-3., 10.),
            (-17., 7.),
        ],
        0x677688,
    );
    h.wash(
        p,
        &[
            (-16., 4.),
            (-4., 11.),
            (11., 8.),
            (24., 5.),
            (36., 12.),
            (32., 19.),
            (2., 11.),
        ],
        0x344759,
        0.82,
    );
    // Straight dagger-like bill, paler along the top plane and its wet tip.
    h.shape(
        p,
        &[
            (15., 12.),
            (32., 7.),
            (68., 13.),
            (110., 24.),
            (139., 38.),
            (127., 39.),
            (89., 36.),
            (52., 33.),
            (32., 22.),
            (8., 18.),
        ],
        0x152033,
    );
    h.shape(
        p,
        &[
            (16., 12.),
            (28., 6.6),
            (47., 6.),
            (83., 16.),
            (119., 29.),
            (136., 36.),
            (91., 27.),
            (46., 18.),
            (16., 16.),
        ],
        0x455975,
    );
    h.wash(
        p,
        &[
            (14., 13.),
            (25., 11.),
            (41., 10.),
            (79., 17.),
            (129., 34.),
            (81., 23.),
            (47., 15.),
        ],
        0x8292a3,
        0.71,
    );
    h.curve(p, (23., 17.), (81., 19.), (138., 37.9), 1.82, 0x101727);
    h.curve(p, (55., 8.5), (99., 18.), (138., 37.), 1.79, 0xb7c9d6);
    h.curve(p, (53., 31.), (79., 35.), (128., 38.), 1.1, 0x647384);
    h.spot(p, 36., 12., 6.1, 1.63, 0x0e1723, 0.92);
    for k in 0..13 {
        let u = 41. + rnd(k + 46) * 58.;
        let v = u * 0.203 + 1. + rnd(k) * 6.;
        h.line(
            p,
            (u, v),
            (u + 4.4, v + 1.6),
            0.98,
            0xacbbcb,
            rnd(k + 42) * 0.74,
        )
    }
    let mut lid = 0_f32;
    for blink in [3.51, 7.87, 12.05, 14.24] {
        lid = lid.max(ease(blink - 0.088, blink, t) * ease(blink + 0.162, blink + 0.02, t))
    }
    let gaze = Frame::rotated(eye, scale, scale * (1. - lid * 0.985), angle);
    h.spot(p, 0., 0., 12.7, 11.94, 0x7b8896, 0.89);
    gaze.spot(p, 0., 0., 11.87, 11.2, 0x171728, 1.);
    gaze.spot(p, 0., 0., 10.17, 9.52, 0xa01526, 1.);
    gaze.spot(p, -0.37, 1.48, 8.35, 7.79, 0xe5312d, 1.);
    gaze.spot(p, 0.9, 0.09 + watch, 6.4, 6.24, 0x070b16, 1.);
    gaze.spot(p, -2.14, -3.04, 2.1, 1.97, 0xe0f3ff, 0.96);
    gaze.spot(p, -4.75, -1.62, 1., 0.86, 0xb6c4df, 0.94);
    h.curve(
        p,
        (-12., 1.),
        (-1., -19. + 19.3 * lid),
        (12.4, 0.),
        2.46,
        0x2d3141,
    );
}

pub(in crate::scene) fn roost(scene: &mut [Sample], w: usize, h: usize, t: f32) {
    let view = View::at(t);
    let zoom = view.zoom;
    let scale = WIDE * zoom;
    let f = Frame::new(view.foot, scale, 0.);
    let mut plate = Art {
        w,
        h,
        unit: 1020. / w as f32,
        px: scene.iter().map(|q| q.color).collect(),
    };
    let focus = ease(0.17, 0.92, view.k);
    if focus > 0. {
        soften(&mut plate, 3.8 * focus);
        soften(&mut plate, 2.83 * focus)
    }
    let mut p = Art::new(w, h);
    p.all(|x, y, _| {
        let (u, v) = view.sample(x, y);
        let lake = plate.at(u, v);
        let dark = mix(mul(lake, 0.49), c(0x0b1821), 0.31);
        mix(lake, dark, focus)
    });
    let tide = f.at(0., TIDE).1;
    if tide < 600. {
        let x0 = view.foot.0;
        p.area(0., tide - scale * 83., 1020., 600., |x, y, b| {
            let u = (x - x0) / scale;
            let v = (y - tide) / scale;
            let r = u.hypot(v * 5.2) + (noise(u * 0.029, v * 0.184 - t * 0.8) - 0.5) * 29.;
            let ring = 0.5 + 0.5 * (0.107 * r - 2.25 * t).cos();
            let fade = ease(350., 70., r) * ease(40., 87., r);
            let dark = mix(b, c(0x0c1826), 0.71 * ease(251., 31., r));
            mix(dark, c(0xadc9dc), ring.powi(6) * fade * 0.39)
        })
    }
    post(&mut p, f);
    shanks(&mut p, f);
    torso(&mut p, f, t);
    look(&mut p, f, t);
    if tide < 600. {
        let face = p.clone();
        let x0 = view.foot.0;
        p.area(
            x0 - 220. * scale,
            tide - 1.,
            x0 + 352. * scale,
            600.,
            |x, y, col| {
                let v = (y - tide) / scale;
                let u = (x - x0) / scale;
                let wave = noise(u * 0.037, v * 0.23 - t * 1.62) - 0.5;
                let d = u + wave * (24. + v * 0.13);
                let beam = face.at(x0 + d * scale, tide - (v + wave * 11.) * scale);
                let alpha = ease(242., 96., (d - 32.).abs()) * ease(598., 92., v);
                let reflection = mix(col, mul(beam, 0.69), alpha * 0.77);
                mix(
                    reflection,
                    c(0xa6c8d8),
                    0.44 * ease(3., 0.05, (v - wave * 4.).abs()) * ease(125., 71., u.abs()),
                )
            },
        )
    }
    for (sample, color) in scene.iter_mut().zip(p.px) {
        *sample = Sample::new(color, Material::Solid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_pull_keeps_the_perch_fixed_in_the_lake() {
        let opening = View::at(0.);
        let closing = View::at(16.);
        let height = 455. * WIDE * opening.zoom;
        assert!((36. ..52.).contains(&height));
        assert!((closing.zoom * WIDE - CLOSE).abs() < 0.001);
        let mut last = 0.;
        for n in 0..=384 {
            let cam = View::at(n as f32 / 24.);
            // No clamped borders should enter the shot at any focal length.
            let (left, top) = cam.sample(0., 0.);
            let (right, bottom) = cam.sample(1020., 600.);
            assert!(left >= -0.001 && top >= -0.001 && right <= 1020.001 && bottom <= 600.001);
            let water = cam.sample(cam.foot.0, cam.foot.1 + WIDE * cam.zoom * TIDE);
            assert!(len(delta(water, shift(START, 0., WIDE * TIDE))) < 0.001);
            assert!(cam.zoom >= last);
            last = cam.zoom;
        }
    }
}
