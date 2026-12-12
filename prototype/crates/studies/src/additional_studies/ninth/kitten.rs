use super::figure::*;
use super::*;
pub(super) fn floor(p: &mut Art) {
    p.fade(0., 0., 1020., 325., 0x596f75, 0xd1bf9b);
    p.glow(756., 138., 481., 363., 0xffdfaa, 0.79);
    for i in 0..6 {
        let x = i as f32 * 191. - 275.;
        p.veil(
            &[(x, 0.), (x + 46., 0.), (x + 266., 345.), (x + 203., 345.)],
            0x414251,
            0.28,
        );
    }
    p.rect(0., 269., 1020., 7., 0x685949);
    p.fade(0., 275., 1020., 63., 0xefe0bd, 0xb39f82);
    p.rect(0., 282., 1020., 4., 0x9d8974);
    p.rect(0., 328., 1020., 8., 0x524038);
    p.fade(0., 336., 1020., 264., 0x684333, 0xc48651);
    p.area(0., 336., 1020., 600., |x, y, b| {
        let u = (x - 510.) / (y - 160.);
        let v = (y - 335.) / 265.;
        let wood = noise(u * 2., y * 0.69) + 0.48 * noise(u * 0.7, y * 0.16);
        let seam = ease(0.009, 0.001, (u + 0.38).rem_euclid(0.72));
        mul(b, 0.74 + wood * 0.33 - 0.48 * seam + 0.14 * v)
    });
    p.glow(827., 391., 326., 121., 0xffdb85, 0.68);
    p.rect(907., 0., 113., 315., 0x3b2b2c);
    p.rect(926., 0., 15., 368., 0x352125);
    p.rect(921., 0., 7., 368., 0x845236);
    p.rect(941., 0., 79., 326., 0x503026);
    for y in [72., 186., 300.] {
        p.rect(950., y, 70., 6., 0x281820);
        p.rect(950., y + 6., 70., 2., 0x9a6040)
    }
    p.glow(948., 356., 129., 26., 0x211324, 0.88);
    p.egg(929., 369., 25., 3.85, 0., 0x24131b, 0.69);
    p.rect(908., 303., 112., 23., 0x26171c);
    p.rect(921., 323., 19., 45., 0x432124);
    p.rect(921., 326., 5., 39., 0x97603d);
    p.boxa(943., 319., 75., 1.8, 0xc17f44, 0.74);
    p.glow(899., 329., 66., 21., 0x463139, 0.68);

    soften(p, 1.55);
}

// The tracks are measured on the floor. Each stride has a long support
// phase followed by one low arc. Only one paw at a time leaves its track.
fn track(i: usize, d: f32) -> (Pt, f32) {
    let far = i < 2;
    let hind = i % 2 == 0;
    let stride = 124.;
    let home = if hind { 232. } else { 452. };
    let foot = if far { 423. } else { 455. };
    let swing_centre = 15.5 + 31. * i as f32;
    let phase = |at: f32| ease(at - 15.5, at + 15.5, d);
    let u = phase(swing_centre);
    let v = phase(swing_centre + stride);
    let start = home + [-22., -13., 20., 35.][i];
    let mid = home + swing_centre + stride * 0.5;
    let end = home + 248. + [-39., -18., 12., 32.][i];
    let height = ((u + v) * PI).sin().abs() * if hind { 21. } else { 26. };
    let x = lerp(lerp(start, mid, u), end, v);
    let k = if far { FAR } else { 1. };
    ((510. + (x - 510.) * k, foot - k * height), k * height)
}

// A small quadruped made of rigid links. The nearer side projects to
// y=455 and the farther one to y=423, both above the same floor horizon.
const FAR: f32 = (423. - 160.) / (455. - 160.);
const THIGH: f32 = 102.;
const SHIN: f32 = 106.;
struct Pose {
    chassis: Frame,
    head: Frame,
    travel: f32,
    alert: f32,
    lit: f32,
    pitch: f32,
}
impl Pose {
    fn at(t: f32) -> Self {
        let lit = ease(0.55, 0.95, t) * ease(4.95, 3.52, t);
        let look = ease(0.86, 1.9, t) * ease(3.96, 3.43, t);
        let alert = ease(3.48, 4.23, t) * ease(12.37, 10.64, t);
        let step = t - 4.9;
        let ramp = |q: f32| {
            if q < 0. {
                0.
            } else if q < 0.62 {
                q * q / 1.24
            } else {
                q - 0.31
            }
        };
        let travel = ((ramp(step) - ramp(step - 4.96)) * 50.).clamp(0., 248.);
        let phase = travel * TAU / 124.;
        let moving = ease(0., 13., travel) * ease(248., 237., travel);
        let pitch = 0.014 + 0.052 * alert + 0.03 * look + 0.022 * moving * (phase * 2.).sin();
        let lift = 248. + 13. * alert + 3. * look - 3. * moving * (2. * phase - 0.4).cos();
        let chassis = Frame::new((342. + travel, lift), 1., pitch);
        let neck = chassis.at(121., -17.);
        let tilt = -0.88 + 0.97 * look + 0.61 * alert + 0.052 * moving * phase.sin()
            - 0.13 * ease(11.9, 12.61, t);
        let joint = rot(neck.0, neck.1, 83., tilt);
        let head = Frame::new(
            joint,
            1.,
            0.04 + 0.83 * look + 0.16 * alert + 0.047 * moving * phase.cos(),
        );
        Self {
            chassis,
            head,
            travel,
            alert,
            lit,
            pitch,
        }
    }
    fn leg(&self, i: usize) -> Leg {
        let rear = i % 2 == 0;
        let s = if i < 2 { FAR } else { 1. };
        let pos = self.chassis.at(if rear { -110. } else { 110. }, 0.);
        let hip = (510. + s * (pos.0 - 510.), 160. + s * (pos.1 - 160.));
        let (toe, lift) = track(i, self.travel);
        let ankle = shift(toe, -2. * s, -17. * s);
        let knee = elbow(hip, ankle, THIGH * s, SHIN * s, if rear { -1. } else { 1. });
        Leg {
            hip,
            knee,
            ankle,
            toe,
            lift,
            s,
        }
    }
}

struct Leg {
    hip: Pt,
    knee: Pt,
    ankle: Pt,
    toe: Pt,
    lift: f32,
    s: f32,
}

fn bearing(p: &mut Art, j: Pt, r: f32, far: bool) {
    let face = Frame::new(j, r, 0.);
    face.spot(p, 0., 0., 1.05, 1.05, 0x15161a, 1.);
    face.spot(
        p,
        0.,
        -0.07,
        0.92,
        0.93,
        if far { 0x494447 } else { 0x938776 },
        1.,
    );
    face.spot(p, -0.04, 0., 0.78, 0.76, 0x252731, 1.);
    face.spot(
        p,
        0.01,
        -0.02,
        0.52,
        0.52,
        if far { 0x393336 } else { 0x686565 },
        1.,
    );
    face.spot(p, 0., 0.02, 0.38, 0.38, 0x211e21, 1.);
    face.line(p, (-0.23, -0.03), (0.22, 0.04), 0.079, 0xcfbfa2, 0.83);
    if !far {
        p.arc(j.0, j.1, r * 0.97, r * 0.98, 4.29, 6., r * 0.091, 0xf5ddb7);
        p.arc(
            j.0,
            j.1,
            r * 0.78,
            r * 0.78,
            0.89,
            2.77,
            r * 0.083,
            0x4d4642,
        )
    }
}
fn strut(p: &mut Art, a: Pt, b: Pt, w: f32, shell: bool, far: bool) {
    let f = Frame::to(a, b, w);
    let dark = if far { 0x242128 } else { 0x333139 };
    f.shape(
        p,
        &[
            (-0.96, -0.01),
            (-0.83, 0.56),
            (-0.59, 1.02),
            (0.58, 1.02),
            (0.83, 0.56),
            (0.98, -0.01),
        ],
        0x15151c,
    );
    f.shape(
        p,
        &[
            (-0.82, 0.),
            (-0.61, 0.64),
            (-0.48, 0.93),
            (0.43, 0.93),
            (0.69, 0.61),
            (0.89, 0.01),
        ],
        dark,
    );
    f.line(p, (0.74, 0.19), (0.41, 0.89), 0.079, 0xf7debe, 0.72);
    if shell {
        f.shape(
            p,
            &[
                (-1., -0.12),
                (-0.94, 0.37),
                (-0.56, 0.71),
                (0.37, 0.69),
                (0.98, 0.36),
                (0.98, -0.12),
            ],
            if far { 0x675c55 } else { 0xd7c8ad },
        );
        f.wash(
            p,
            &[
                (-1., -0.12),
                (-0.94, 0.37),
                (-0.56, 0.71),
                (0.04, 0.69),
                (-0.49, 0.31),
                (-0.26, -0.1),
            ],
            0x302a31,
            0.34,
        );
        f.line(p, (0.8, 0.12), (0.72, 0.39), 0.104, 0xffe6bc, 0.83);
        f.line(p, (-0.64, 0.53), (0.58, 0.51), 0.09, 0x242630, 0.75);
        f.line(p, (-0.54, 0.56), (0.28, 0.55), 0.067, 0xf9eac9, 0.65);
    } else {
        f.line(
            p,
            (-0.56, 0.25),
            (-0.36, 0.71),
            0.37,
            if far { 0x5c5658 } else { 0x998e82 },
            0.98,
        );
        f.line(p, (-0.45, 0.25), (-0.28, 0.71), 0.083, 0xffe3bd, 0.68);
        f.line(p, (-0.67, 0.76), (0.69, 0.76), 0.22, 0x18181e, 1.);
        f.line(p, (-0.62, 0.8), (0.61, 0.8), 0.095, 0xcf9763, 0.87);
    }
}
impl Leg {
    fn shade(&self, p: &mut Art) {
        let s = self.s;
        let y = self.toe.1 + self.lift;
        p.glow(
            self.toe.0 - 8.,
            y - 2.,
            56. * s,
            9. * s,
            0x170e14,
            0.89 - self.lift * 0.019,
        );
        p.egg(
            self.toe.0 - 1.,
            y,
            22. * s,
            3.91 * s,
            0.,
            0x130e18,
            0.93 * ease(14., 0., self.lift),
        );
    }
    fn draw(&self, p: &mut Art) {
        let far = self.s < 1.;
        let s = self.s;
        strut(p, self.hip, self.knee, 21. * s, true, far);
        strut(p, self.knee, self.ankle, 11.3 * s, false, far);
        let f = Frame::new(self.toe, s, 0.004 * self.lift);
        f.shape(
            p,
            &[
                (-17., -3.),
                (-13., -16.),
                (-6., -21.),
                (7., -17.),
                (19., -8.),
                (21., -2.),
                (13., 0.),
                (-11., 0.),
            ],
            0x17171d,
        );
        f.wash(
            p,
            &[(-13., -9.), (-11., -15.), (6., -15.), (16., -8.), (6., -6.)],
            0x918577,
            if far { 0.4 } else { 0.87 },
        );
        f.line(p, (-13., -4.), (18., -4.), 1.81, 0x554d49, 0.89);
        bearing(p, self.ankle, 8.7 * s, far);
        bearing(p, self.knee, 16.3 * s, far);
        bearing(p, self.hip, 30. * s, far);
    }
}

fn tail(p: &mut Art, root: Pt, t: f32, dip: f32, pitch: f32) {
    let mut a = root;
    for i in 0..15 {
        let u = i as f32 / 14.;
        let angle =
            PI + pitch - 0.4 + 2.35 * u - 0.71 * dip * u + 0.35 * u * (t * 2.7 - u * 3.1).sin();
        let b = rot(a.0, a.1, 14.4, angle);
        let w = 16. - u * 7.7;
        p.line(a, b, w, 0x272327);
        p.line(
            point(a, b, 0.19),
            point(a, b, 0.77),
            w + 1.23,
            if i == 14 { 0xb65f32 } else { 0x585352 },
        );
        p.stroke(
            shift(point(a, b, 0.17), 1., -w * 0.31),
            shift(point(a, b, 0.71), 1., -w * 0.31),
            2.1,
            0xffddb5,
            0.73,
        );
        a = b;
    }
}
fn back(p: &mut Art, f: Frame) {
    f.shape(
        p,
        &[
            (-149., -6.),
            (-136., -50.),
            (-115., -60.),
            (105., -60.),
            (135., -48.),
            (147., -26.),
            (137., 21.),
            (93., 38.),
            (-81., 38.),
            (-136., 22.),
        ],
        0x29272b,
    );
    f.shape(
        p,
        &[
            (-151., -8.),
            (-140., -45.),
            (-112., -64.),
            (97., -64.),
            (136., -50.),
            (151., -25.),
            (141., 11.),
            (106., 19.),
            (-106., 19.),
        ],
        0x938675,
    );
    f.shape(
        p,
        &[
            (-141., -27.),
            (-129., -51.),
            (-111., -60.),
            (100., -60.),
            (132., -47.),
            (145., -28.),
            (137., -13.),
            (36., 2.),
            (-21., 4.),
            (-116., -3.),
        ],
        0xd9ccb5,
    );
    f.wash(
        p,
        &[
            (-130., -47.),
            (-110., -61.),
            (104., -61.),
            (123., -53.),
            (60., -47.),
            (-119., -42.),
        ],
        0xffedc9,
        0.89,
    );
    f.shape(
        p,
        &[(-66., -57.), (51., -57.), (63., -49.), (-71., -49.)],
        0x4d4a47,
    );
    f.line(p, (-134., -36.), (121., -37.), 1.57, 0x79674c, 0.9);
    f.line(p, (-134., -34.), (121., -35.), 1.21, 0xfff6d4, 0.82);
    f.line(p, (-63., -34.), (-50., 7.), 2., 0x5b5757, 0.97);
    f.line(p, (54., -34.), (44., 6.), 2., 0x5b5757, 0.97);
    for j in 0..9 {
        let x = j as f32 * 6. - 34.;
        f.line(p, (x, -22.), (x + 3., -10.), 2.78, 0x343032, 0.95);
    }
    for j in [-1., 1.] {
        f.spot(p, j * 67., -26., 2.8, 2.8, 0x594e41, 1.);
        f.spot(p, j * 67. + 0.65, -27., 1., 1., 0xfce6be, 0.9)
    }
    f.line(p, (-66., 17.), (63., 17.), 4., 0x211d22, 0.89);
    f.line(p, (-51., 23.), (49., 23.), 2.46, 0x8a7563, 0.8);
    f.line(p, (78., -49.), (97., -49.), 4.81, 0xc86d39, 0.89);
}

fn ear(p: &mut Art, f: Frame, far: bool) {
    f.shape(
        p,
        &[
            (-24., 1.),
            (-16., -21.),
            (-3., -46.),
            (2., -49.),
            (8., -41.),
            (21., -4.),
            (15., 6.),
        ],
        0x29272b,
    );
    f.shape(
        p,
        &[
            (-21., 0.),
            (-14., -19.),
            (-3., -44.),
            (2., -46.),
            (15., -6.),
            (13., 0.),
        ],
        if far { 0x81796a } else { 0xd6c6ad },
    );
    f.poly(p, &[(-13., -5.), (0., -37.), (9., -5.)], 0x423e3d);
    for j in 0..4 {
        let y = 6. + 6. * j as f32;
        let x = 9.6 - 1.6 * j as f32;
        f.line(p, (-x, -y), (x * 0.71, -y), 1.81, 0xd78c53, 0.84)
    }
    f.line(p, (2., -45.), (14., -5.), 1.84, 0xffdb9c, 0.91);
    f.spot(p, 0., 0., 18., 7., 0x181a1d, 1.)
}
fn sensor(p: &mut Art, f: Frame, t: f32, dip: f32, lit: f32) {
    let flick =
        ease(3.35, 3.54, t) * ease(4.29, 3.66, t) + ease(10.3, 10.48, t) * ease(11., 10.65, t);
    ear(
        p,
        Frame::new(f.at(27., -37.), 0.91, 0.26 + 0.26 * flick - 0.16 * dip),
        true,
    );
    f.shape(
        p,
        &[
            (-61., -20.),
            (-41., -46.),
            (16., -48.),
            (52., -39.),
            (65., -15.),
            (62., 23.),
            (38., 42.),
            (2., 49.),
            (-32., 35.),
            (-55., 23.),
        ],
        0x797470,
    );
    f.shape(
        p,
        &[
            (-58., -23.),
            (-39., -45.),
            (13., -49.),
            (46., -40.),
            (61., -19.),
            (57., 16.),
            (37., 36.),
            (1., 38.),
            (-38., 25.),
        ],
        0xcebfa5,
    );
    f.wash(
        p,
        &[
            (-55., -21.),
            (-38., -46.),
            (18., -50.),
            (44., -40.),
            (25., -35.),
            (-30., -33.),
        ],
        0xffedcc,
        0.94,
    );
    ear(
        p,
        Frame::new(f.at(-27., -39.), 1., -0.24 - 0.33 * flick - 0.12 * lit),
        false,
    );
    f.curve(p, (-49., -29.), (-23., -28.), (2., -30.), 1.89, 0x776b5e);
    bearing(p, f.at(-31., -1.), 17., false);
    // A convex smoked sensor cover with a single camera and the reflected
    // window. Its angle follows the neck motor, including the phone's light.
    f.shape(
        p,
        &[
            (-4., -25.),
            (9., -33.),
            (47., -34.),
            (65., -21.),
            (66., 10.),
            (51., 25.),
            (11., 29.),
            (-3., 19.),
        ],
        0x5e5956,
    );
    f.shape(
        p,
        &[
            (-1., -23.),
            (12., -30.),
            (48., -31.),
            (64., -18.),
            (64., 9.),
            (49., 22.),
            (13., 25.),
            (0.5, 16.),
        ],
        0x141820,
    );
    f.wash(
        p,
        &[
            (2., -19.),
            (14., -28.),
            (46., -29.),
            (60., -20.),
            (33., -18.),
            (4., -7.),
        ],
        0x8fa3a8,
        0.58,
    );
    f.line(p, (10., -26.), (3., -7.), 2.1, 0xc0cfcb, 0.47);
    f.line(p, (22., -28.), (16., -14.), 2.1, 0xc0cfcb, 0.47);
    let lens = 36. + dip * 6.;
    for (r, col) in [
        (16., 0x060811),
        (14.6, 0x707372),
        (12., 0x151821),
        (9., 0xb57836),
        (6.5, 0x1d2129),
        (4., 0x080c14),
    ] {
        f.spot(p, lens, -2., r * 0.91, r, col, 1.)
    }
    f.spot(p, lens + 2.7, -6.8, 2.4, 2.2, 0xffffe7, 0.96);
    f.spot(p, 12., 11., 2.85, 2.7, 0xf39742, 1.);
    f.line(p, (9., 20.), (49., 18.), 2.9, 0x82c9e8, 0.65 * lit);
    f.line(p, (19., 34.), (39., 33.), 3.8, 0x302a2b, 0.97);
    f.line(p, (43., 30.), (49., 26.), 1.47, 0xffddaa, 0.9);
}
fn phone(p: &mut Art, lit: f32) {
    // All edges, the notification and the floor contact live on one plane.
    // Its horizon coincides with the gaps between the floorboards.
    let project = |x: f32, y: f32, height: f32| {
        let (sn, cs) = 0.395_f32.sin_cos();
        let k = 1060. / (1060. + x * sn - y * cs);
        (
            510. + (129. + x * cs + y * sn) * k,
            160. + (372. - height) * k,
        )
    };
    let outline = |w: f32, h: f32, r: f32, z: f32| {
        std::array::from_fn::<_, 24, _>(|i| {
            let n = i / 6;
            let a = (n as f32 - 1. + (i % 6) as f32 / 5.) * PI * 0.5;
            let (sn, cs) = a.sin_cos();
            let (dx, dy) = [(1., -1.), (1., 1.), (-1., 1.), (-1., -1.)][n];
            project((w - r) * dx + r * cs, (h - r) * dy + r * sn, z)
        })
    };
    let edge = outline(109., 52., 13., 10.);
    let foot = outline(109., 52., 13., 0.);
    for j in (0..6).rev() {
        let q = j as f32;
        p.veil(&foot.map(|v| shift(v, -q * 1.74, 0.65 * q)), 0x1a1123, 0.16);
    }
    // The light in the glass scatters faintly along the nearest board.
    p.glow(638., 538., 168., 56., 0x83c4f2, lit * 0.19);
    p.poly(&foot, 0x181724);
    for i in 0..24 {
        let j = (i + 1) % 24;
        if edge[i].0 <= edge[j].0 {
            continue;
        }
        p.poly(
            &[edge[i], edge[j], foot[j], foot[i]],
            if i < 12 { 0x17121e } else { 0x3a3543 },
        );
    }
    p.poly(&edge, 0x656174);
    p.poly(&outline(108., 50., 12., 10.8), 0x141620);
    let glass = outline(102.7, 46., 10.3, 10.9);
    p.poly(&glass, 0x222535);
    p.veil(&glass, 0x77c4ed, lit);
    let atop = |x: f32, y: f32| project(x, y, 11.);
    p.stroke(atop(-104., -33.), atop(-104., 27.), 1.8, 0xb1bdbe, 0.69);
    p.stroke(atop(71., 49.), atop(-94., 49.), 1.47, 0xb0acb2, 0.79);
    p.veil(
        &[
            atop(-72., -44.),
            atop(-35., -44.),
            atop(19., 44.),
            atop(-17., 44.),
        ],
        0xbfd9e7,
        0.064,
    );
    p.veil(
        &[
            atop(-61., -23.),
            atop(59., -23.),
            atop(59., 21.),
            atop(-61., 21.),
        ],
        0xe8f5fa,
        0.82 * lit,
    );
    p.stroke(atop(-48., -6.), atop(31., -6.), 2.74, 0x304567, 0.95 * lit);
    p.stroke(atop(-48., 7.), atop(14., 7.), 2.37, 0x364872, 0.71 * lit);
    let (x, y) = atop(-96., 0.);
    p.oval(x, y, 2.84, 1.3, 0x0e1523);
    p.stroke(atop(56., 51.), atop(22., 51.), 1.14, 0x908186, 0.43)
}
pub(super) fn watch(p: &mut Art, base: &Art, t: f32) {
    // A small muzzle at floor level gives the change in attention a cause.
    let peek = ease(3.16, 3.68, t) * ease(5.89, 5.25, t);
    let mouse = Frame::new((936. - 39. * peek, 359.), 1., 0.);
    if peek > 0.001 {
        mouse.wash(
            p,
            &[
                (-22., -3.),
                (-11., -14.),
                (-3., -17.),
                (7., -17.),
                (16., -6.),
                (16., -1.),
                (2., 0.),
            ],
            0x33272a,
            0.96,
        );
        mouse.spot(p, -3., -15., 4.1, 5., 0x342229, 1.);
        mouse.spot(p, -12., -8., 1.21, 1.26, 0xb99269, 1.);
        mouse.line(p, (-21., -4.), (-29., -7.), 0.81, 0xc19272, 0.86);
        p.area(920., 320., 959., 372., |x, y, orig| {
            if x >= 921. { base.at(x, y) } else { orig }
        });
    }

    let pose = Pose::at(t);
    let x = pose.chassis.o.0;
    let legs: [Leg; 4] = std::array::from_fn(|i| pose.leg(i));
    p.glow(x - 24., 448., 304., 47., 0x201620, 0.79);
    p.glow(x - 50., 423., 239., 22., 0x1e1321, 0.56);
    p.glow(x - 213., 447., 176., 15., 0x301f26, 0.33);
    for l in &legs {
        l.shade(p)
    }
    tail(p, pose.chassis.at(-133., -25.), t, pose.alert, pose.pitch);
    for l in &legs[..2] {
        l.draw(p)
    }
    let start = pose.chassis.at(121., -17.);
    strut(p, start, pose.head.o, 25., false, false);
    let pivot = point(start, pose.head.o, 0.38);
    bearing(p, pivot, 19., false);
    let pipe = Frame::to(start, pose.head.o, 19.);
    pipe.line(p, (-0.84, 0.22), (-0.84, 0.88), 0.28, 0x473e38, 1.);
    pipe.line(p, (-0.91, 0.31), (-0.91, 0.85), 0.072, 0xe8cda7, 0.92);
    back(p, pose.chassis);
    for l in &legs[2..] {
        l.draw(p)
    }
    sensor(p, pose.head, t, pose.alert, pose.lit);
    p.glow(
        pose.head.o.0 + 25.,
        pose.head.o.1 + 36.,
        85.,
        65.,
        0x83dcff,
        pose.lit * 0.19,
    );
    phone(p, pose.lit)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_pads_but_the_swing_paw_remain_on_the_floor() {
        for n in 0..=496 {
            let d = n as f32 * 0.5;
            assert!((0..4).filter(|&i| track(i, d).1 > 0.001).count() <= 1);
            for i in 0..4 {
                let (foot, h) = track(i, d);
                let (next, h2) = track(i, d + 0.5);
                assert!((foot.1 + h - if i < 2 { 423. } else { 455. }).abs() < 0.001);
                if h.max(h2) < 0.001 {
                    assert!((foot.0 - next.0).abs() < 0.001)
                }
            }
        }
    }

    #[test]
    fn servo_links_have_constant_lengths() {
        for n in 0..=312 {
            let pose = Pose::at(n as f32 / 24.);
            for i in 0..4 {
                let l = pose.leg(i);
                assert!((len(delta(l.knee, l.hip)) - THIGH * l.s).abs() < 0.01);
                assert!(
                    (len(delta(l.knee, l.ankle)) - SHIN * l.s).abs() < 0.01,
                    "paw {i}, frame {n}"
                );
            }
            assert!((len(delta(pose.head.o, pose.chassis.at(121., -17.))) - 83.).abs() < 0.01)
        }
    }
}
