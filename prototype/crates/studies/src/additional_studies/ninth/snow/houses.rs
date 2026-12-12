//! All measurements inside a house use one frame. A point is (distance
//! along the facade, depth away from the door, height above the snow).
use super::*;
type Point = (f32, f32, f32);
#[derive(Clone, Copy)]
pub(super) struct House {
    site: Pt,
    pub(super) scale: f32,
    yaw: f32,
    half: f32,
    depth: f32,
    eaves: f32,
    peak: f32,
    cladding: u32,
    trim: u32,
    pub(super) style: i32,
}
pub(super) const ROW: [House; 4] = [
    House {
        site: (410., 264.),
        scale: 0.51,
        yaw: -0.39,
        half: 75.,
        depth: 86.,
        eaves: 64.,
        peak: 121.,
        cladding: 0x915742,
        trim: 0x442438,
        style: 3,
    },
    House {
        site: (492., 287.),
        scale: 0.79,
        yaw: 0.54,
        half: 78.,
        depth: 101.,
        eaves: 85.,
        peak: 156.,
        cladding: 0x506969,
        trim: 0x25313b,
        style: 2,
    },
    House {
        site: (304., 309.),
        scale: 0.82,
        yaw: 0.43,
        half: 67.,
        depth: 103.,
        eaves: 68.,
        peak: 124.,
        cladding: 0xe1bb93,
        trim: 0x53343c,
        style: 1,
    },
    House {
        site: (157., 341.),
        scale: 1.12,
        yaw: -0.70,
        half: 70.,
        depth: 137.,
        eaves: 90.,
        peak: 156.,
        cladding: 0x954c39,
        trim: 0x45303a,
        style: 0,
    },
];

impl House {
    fn project(self, (u, v, z): Point) -> Pt {
        let (sin, cos) = self.yaw.sin_cos();
        let k = 1. / (1. + self.scale * (v * cos - u * sin) / 1100.);
        (
            510. + (self.site.0 - 510. + self.scale * (u * cos + v * sin)) * k,
            191. + (self.site.1 - 191. - self.scale * z) * k,
        )
    }
    fn face(self, p: &mut Art, q: [Point; 4], dye: u32, opacity: f32) {
        p.veil(&q.map(|pt| self.project(pt)), dye, opacity)
    }
    fn stroke(self, p: &mut Art, a: Point, b: Point, w: f32, col: u32, alpha: f32) {
        p.stroke(self.project(a), self.project(b), self.scale * w, col, alpha)
    }
    fn wall(self, p: &mut Art, l: f32, r: f32, v: f32, lo: f32, hi: f32, col: u32) {
        self.face(p, [(l, v, lo), (r, v, lo), (r, v, hi), (l, v, hi)], col, 1.);
    }
    fn sash(self, p: &mut Art, u: f32, lo: f32, w: f32, h: f32, on: bool) {
        let l = u - w * 0.5;
        let r = u + w * 0.5;
        let top = lo + h;
        self.wall(p, l - 3., r + 3., -0.8, lo - 3., top + 3., self.trim);
        self.wall(p, l - 1., r + 1., -1., lo - 1., top + 1., 0xdbc699);
        self.wall(p, l, r, -1., lo, top, if on { 0xb4542a } else { 0x35435c });
        if on {
            let (x, y) = self.project((u, 0., lo + h * 0.44));
            p.glow(x, y, self.scale * w * 0.95, self.scale * h, 0xff9836, 0.42);
            for j in 0..15 {
                let z = lo + h * j as f32 / 15.;
                self.stroke(
                    p,
                    (l + 1., -1., z + 0.9),
                    (r - 1., -1., z + 0.9),
                    h / 15. + 0.7,
                    0xffe185,
                    0.89 * (0.39 + 0.61 * ((j as f32 + 1.) * 0.18).sin()),
                );
            }
            for (a, b) in [(l, l + w * 0.19), (r, r - w * 0.19)] {
                self.face(
                    p,
                    [
                        (a, -1., lo),
                        (a, -1., top),
                        (b, -1., top),
                        (lerp(a, b, 0.26), -1., lo + 6.),
                    ],
                    0x9b442e,
                    0.57,
                )
            }
        } else {
            self.face(
                p,
                [
                    (l, -1., lo + h * 0.35),
                    (r, -1., lo + h * 0.61),
                    (r, -1., lo + h * 0.94),
                    (l, -1., lo + h * 0.54),
                ],
                0xabc8da,
                0.61,
            );
        }
        self.stroke(p, (u, -1., lo), (u, -1., top), 1.75, 0x523034, 1.);
        for k in [0.35, 0.69] {
            let z = lo + h * k;
            self.stroke(p, (l, -1., z), (r, -1., z), 1.38, 0x4c3230, 1.);
        }
        self.stroke(
            p,
            (l - 5., -2., lo - 3.),
            (r + 5., -2., lo - 3.),
            4.,
            self.trim,
            1.,
        );
        self.stroke(
            p,
            (l - 5., -3., lo - 1.),
            (r + 5., -3., lo - 1.),
            2.2,
            0xfff8ec,
            1.,
        );
        self.stroke(
            p,
            (l - 4., -2., top + 3.),
            (r + 4., -2., top + 3.),
            3.1,
            self.trim,
            1.,
        );
    }
    fn shell(self, p: &mut Art) {
        let (a, d, h, peak) = (self.half, self.depth, self.eaves, self.peak);
        let side = a * self.yaw.signum();
        // Masonry plinth; side and front share their entire corner.
        self.face(
            p,
            [(side, 0., 0.), (side, d, 0.), (side, d, h), (side, 0., h)],
            0x553f43,
            1.,
        );
        self.wall(p, -a, a, 0., 0., h + 0.4, self.cladding);
        p.poly(
            &[
                self.project((-a, 0., h)),
                self.project((0., 0., peak)),
                self.project((a, 0., h)),
            ],
            self.cladding,
        );
        for j in 0..(peak / 5.) as i32 {
            let z = 5. * j as f32;
            let w = a * ((peak - z) / (peak - h)).min(1.);
            if self.style != 1 {
                self.stroke(p, (-w, 0., z), (w, 0., z), 1.1, 0x2d2331, 0.41);
                self.stroke(p, (-w, 0., z + 1.), (w, 0., z + 1.), 0.78, 0xffbb7a, 0.25);
            }
            if z < h {
                self.stroke(p, (side, 0., z), (side, d, z), 1.2, 0x2b1d30, 0.44);
            }
        }
        for j in 0..3 {
            let z = j as f32 * 4.;
            for k in -6..=5 {
                let l = (k as f32 + 0.5 * (j % 2) as f32) * 14.;
                if l >= a || l + 14. < -a {
                    continue;
                }
                self.stroke(
                    p,
                    (l.max(-a), 0., z),
                    ((l + 13.).min(a), 0., z),
                    4.21,
                    if hash(j, k) < 0.48 {
                        0x6a6270
                    } else {
                        0x584551
                    },
                    1.,
                )
            }
        }
        for i in [0.27, 0.71] {
            let v = i * d;
            self.face(
                p,
                [
                    (side, v - 13., 23.),
                    (side, v + 13., 23.),
                    (side, v + 13., 54.),
                    (side, v - 13., 54.),
                ],
                0x2c232e,
                1.,
            );
            self.face(
                p,
                [
                    (side, v - 10., 26.),
                    (side, v + 10., 26.),
                    (side, v + 10., 51.),
                    (side, v - 10., 51.),
                ],
                if i < 0.6 { 0xffb653 } else { 0x517186 },
                1.,
            );
            self.stroke(p, (side, v, 24.), (side, v, 53.), 1.79, self.trim, 1.);
            for z in [24., 36., 46.] {
                self.stroke(
                    p,
                    (side, v - 11., z),
                    (side, v + 11., z),
                    1.63,
                    self.trim,
                    1.,
                );
            }
            self.stroke(
                p,
                (side, v - 15., 23.),
                (side, v + 15., 23.),
                2.54,
                0xe9eff5,
                1.,
            );
        }
        self.face(
            p,
            [
                (side, 0., h),
                (side, d, h),
                (side, d, h - 21.),
                (side, 0., h - 14.),
            ],
            0x161b30,
            0.54,
        );
        for sign in [-1., 1.] {
            let x = sign * (a - 2.);
            self.stroke(p, (x, 0., h), (x, 0., 8.), 5., self.trim, 1.);
            self.stroke(p, (x, 0., h - 2.), (0., 0., peak - 4.), 9., 0x292039, 0.51);
            if self.style == 1 {
                self.stroke(
                    p,
                    (sign * 19., 0., h),
                    (sign * 19., 0., 4.),
                    4.6,
                    self.trim,
                    1.,
                );
                self.stroke(
                    p,
                    (sign * 20., 0., h),
                    (sign * 20., 0., peak - 19.),
                    4.3,
                    self.trim,
                    1.,
                );
                self.stroke(
                    p,
                    (sign * 22., 0., h),
                    (sign * 44., 0., h + 18.),
                    4.4,
                    self.trim,
                    1.,
                );
                self.stroke(
                    p,
                    (sign * 20., 0., 10.),
                    (sign * 62., 0., 28.),
                    4.2,
                    self.trim,
                    1.,
                );
            }
            let u = sign * a * 0.61;
            for k in [-1., 1.] {
                let v = u + k * 18.;
                self.stroke(p, (v, 0., 23.), (v, 0., 52.), 6.2, 0x263937, 1.);
                for j in 0..7 {
                    let z = 26. + 4. * j as f32;
                    self.stroke(p, (v - 2.9, 0., z), (v + 2.9, 0., z), 1., 0x587067, 0.81);
                }
            }
            self.sash(p, u, 22., 22., 31., self.style != 2 || sign < 0.);
        }
        self.stroke(p, (-a, 0., h), (a, 0., h), 5., self.trim, 1.);
        if self.style == 1 || self.style == 3 {
            self.sash(p, 0., h + 6., 19., 23., true)
        } else {
            for sign in [-1., 1.] {
                self.sash(p, sign * 13., h + 5., 17., 24., true);
            }
        }
        for j in 0..3 {
            let z = peak - 14. - j as f32 * 3.1;
            self.stroke(p, (-5., 0., z), (5., 0., z), 1.6, self.trim, 1.)
        }
    }

    fn roof_point(self, u: f32, v: f32) -> Point {
        (
            u,
            v,
            self.peak - u.abs() * (self.peak - self.eaves) / self.half,
        )
    }
    fn chimney(self) -> Point {
        let v = self.depth * if self.style == 0 { 0.56 } else { 0.47 };
        let (u, _, z) = self.roof_point(18. * self.yaw.signum(), v);
        (u, v, z + 36.)
    }
    fn roof(self, p: &mut Art) {
        let e = (self.half + 10.) * self.yaw.signum();
        let d = self.depth + 9.;
        let front = -9.;
        let slope = |u, v| self.roof_point(u, v);
        self.face(
            p,
            [slope(0., front), slope(0., d), slope(e, d), slope(e, front)],
            0xd6e0ed,
            1.,
        );
        for i in 0..79 {
            let u = e * i as f32 / 79.;
            let color = if self.style == 0 { 0xfff0ce } else { 0x9eb7d3 };
            self.stroke(
                p,
                slope(u, front),
                slope(u, d),
                2.3,
                color,
                0.12 + 0.38 * rnd(i / 5 + 32),
            );
            let v = rnd(i + 382) * d;
            self.stroke(
                p,
                slope(u, v - 7.),
                slope(u, v + 5.),
                1.84,
                0x829aba,
                0.17 * rnd(i),
            );
        }
        self.stroke(p, slope(0., front), slope(0., d), 5., 0xfff9ea, 1.);
        let (u, v, z) = self.chimney();
        self.face(
            p,
            [
                slope(u - 6., v - 6.),
                slope(u + 6., v - 6.),
                slope(u + 17. * self.yaw.signum() + 6., v + 2.),
                slope(u + 17. * self.yaw.signum() - 6., v + 2.),
            ],
            0x526387,
            0.44,
        );
        let edge = u + 6. * self.yaw.signum();
        self.face(
            p,
            [
                (edge, v - 7., z),
                (edge, v + 7., z),
                slope(edge, v + 7.),
                slope(edge, v - 7.),
            ],
            0x452a34,
            1.,
        );
        self.face(
            p,
            [
                (u - 6., v - 7., z),
                (u + 6., v - 7., z),
                slope(u + 6., v - 7.),
                slope(u - 6., v - 7.),
            ],
            0x804034,
            1.,
        );
        for i in 1..8 {
            let h = z - 3.8 * i as f32;
            self.stroke(
                p,
                (u - 6., v - 7., h),
                (u + 6., v - 7., h),
                0.94,
                0xdda678,
                0.64,
            );
            self.stroke(
                p,
                (u + 1., v - 7., h),
                (u + 1., v - 7., h + 3.),
                0.82,
                0xdb956b,
                0.47,
            );
        }
        self.stroke(
            p,
            (u - 8., v - 7., z),
            (u + 8., v - 7., z),
            4.,
            0x342332,
            1.,
        );
        self.stroke(
            p,
            (u - 8., v - 7., z + 2.),
            (u + 8., v - 7., z + 2.),
            2.3,
            0xfffcf6,
            1.,
        );
        self.stroke(p, (edge, v - 7., z), (edge, v + 7., z), 4.3, 0x341e29, 1.);
        self.stroke(
            p,
            (edge, v - 7., z + 2.),
            (edge, v + 7., z + 2.),
            2.3,
            0xc0cfe2,
            1.,
        );
        self.stroke(
            p,
            slope(u - 7., v - 7.),
            slope(u + 7., v - 7.),
            2.3,
            0xeaf0f3,
            1.,
        );
        self.stroke(p, slope(e, front), slope(e, d), 6.4, self.trim, 1.);
        for k in 0..41 {
            let v = lerp(front, d, k as f32 / 41.);
            let a = self.project(slope(e, v));
            let r = self.scale;
            p.egg(
                a.0,
                a.1 - 3. * r,
                3.8 * r,
                (1.6 + 1.6 * rnd(k)) * r,
                0.,
                0xf4f5f6,
                1.,
            );
            if rnd(k + 8) > 0.68 {
                p.stroke(
                    a,
                    shift(a, 0., r * (4. + rnd(k + 772) * 7.)),
                    1.28 * r,
                    0xd2e1ee,
                    0.89,
                )
            }
        }
        for side in [-e, e] {
            let a = slope(0., front);
            let b = slope(side, front);
            self.stroke(p, a, b, 8.2, self.trim, 1.);
            self.stroke(p, a, b, 1.33, 0xcb9966, 0.58);
            self.stroke(
                p,
                (0., front, a.2 + 6.),
                (side, front, b.2 + 6.),
                5.64,
                0xfff8ea,
                1.,
            );
            for k in 1..18 {
                let t = k as f32 / 18.;
                let (u, v, h) = slope(side * t, front);
                self.stroke(
                    p,
                    (u, v, h + 4.),
                    (u, v, h + 7.),
                    3.8 * rnd(k),
                    0xf5f9fe,
                    0.94,
                );
            }
        }
    }
    fn entrance(self, p: &mut Art) {
        let size = if self.style == 2 { 65. } else { 22. };
        self.wall(p, -15., 15., -1., 5., 58., 0x32212a);
        self.wall(
            p,
            -11.,
            11.,
            -2.,
            7.,
            54.,
            if self.style == 0 { 0x345054 } else { 0x633125 },
        );
        for k in [-1., 1.] {
            self.wall(p, k * 8., k * 2., -3., 12., 31., 0x29212d);
            self.wall(p, k * 7., k * 3., -4., 14., 30., 0x553538);
        }
        self.sash(p, 0., 36., 13., 14., self.style == 2);
        let handle = self.project((8., -3., 30.));
        p.oval(
            handle.0,
            handle.1,
            self.scale * 1.39,
            self.scale * 1.39,
            0xffb03a,
        );
        // Slabs step down as they extend toward the viewer.
        for j in 0..4 {
            let z = 8. - j as f32 * 2.;
            let a = -19. - j as f32 * 4.;
            let w = if j == 0 {
                size + 2.
            } else {
                17. + j as f32 * 1.45
            };
            self.wall(p, -w, w, a, z - 2., z, 0x433743);
            let back = if j == 0 { 0. } else { a + 4. };
            self.face(
                p,
                [(-w, back, z), (w, back, z), (w, a, z), (-w, a, z)],
                0x8e8090,
                1.,
            );
            self.stroke(p, (-w, a, z), (w, a, z), 1.25, 0xf4efe7, 0.97);
        }
        if self.style == 1 || self.style == 3 {
            return;
        }
        self.face(
            p,
            [
                (-size, 0., 70.),
                (size, 0., 70.),
                (size, 0., 48.),
                (-size, 0., 54.),
            ],
            0x221628,
            0.51,
        );
        for u in [-size, size] {
            self.stroke(p, (u, -17., 8.), (u, -17., 60.), 4., self.trim, 1.);
            self.stroke(p, (u, -17., 8.), (u, -17., 15.), 6., 0x544049, 1.);
            self.stroke(p, (u, -17., 43.), (u * 0.52, -17., 60.), 3., self.trim, 1.);
            self.stroke(p, (u, -17., 44.), (u, 0., 62.), 2.7, self.trim, 1.);
        }
        let w = size + 5.;
        self.face(
            p,
            [(-w, 0., 72.), (w, 0., 72.), (w, -21., 60.), (-w, -21., 60.)],
            0xdde8eb,
            1.,
        );
        self.stroke(p, (-w, -21., 60.), (w, -21., 60.), 4.5, self.trim, 1.);
        self.stroke(p, (-w, -21., 63.), (w, -21., 63.), 3.2, 0xffffee, 1.);
        let (x, y) = self.project((0., -13., 55.));
        p.glow(x, y, 14. * self.scale, 15. * self.scale, 0xff932d, 0.62);
        p.oval(x, y, 1.65 * self.scale, 2.4 * self.scale, 0xffec8d)
    }
    pub(super) fn paint(self, p: &mut Art) {
        let (x, y) = self.site;
        let s = self.scale;
        p.egg(x - 22. * s, y, 125. * s, 18. * s, 0., 0x405e85, 0.34);
        self.shell(p);
        self.roof(p);
        self.entrance(p);
        // Snow accumulates beside the steps but leaves the tread visible.
        for j in 0..44 {
            let u = (rnd(j + 83) * 2. - 1.) * self.half;
            if u.abs() < 26. {
                continue;
            }
            let (a, b) = self.project((u, -7., 1.));
            p.egg(
                a,
                b,
                s * (4. + rnd(j + 401) * 12.),
                s * (2. + rnd(j) * 4.),
                0.03,
                0xd1dcec,
                0.93,
            );
            p.egg(a, b - 2. * s, 8. * s, 2.41 * s, -0.05, 0xf4f4ed, 0.94);
        }
    }
}

impl House {
    pub(super) fn vent(self) -> Pt {
        let (u, v, z) = self.chimney();
        self.project((u, v, z + 2.))
    }
    // Activity is confined to the lit pane, behind its jamb and muntins.
    pub(super) fn occupant(self, p: &mut Art, lens: &Lens, t: f32) {
        if !matches!(self.style, 0 | 2) {
            return;
        }
        let near = self.style == 0;
        // The red cottage enters the frame later, as the view opens to the left.
        let t = if near { t - 5.8 } else { t + 3.1 };
        let x = if near {
            self.half * 0.61
        } else {
            -self.half * 0.61
        };
        let center = if near {
            -19. + 15. * ease(0., 2.7, t) + 23. * ease(5.2, 8.2, t)
        } else {
            20. - 42. * ease(4.1, 10.5, t)
        };
        if center.abs() > 18. {
            return;
        }
        let head = 21.5 + 0.52 * (t * 4.).sin();
        let wave = ease(2.2, 3.2, t) * ease(5.3, 4.2, t);
        let glass = |u: f32, v: f32| {
            let (a, b) = self.project((x + u, -1., 22. + v));
            lens.screen(a, b)
        };
        let a = glass(-11., 31.);
        let b = glass(11., 0.);
        let c0 = glass(11., 31.);
        let c1 = glass(-11., 0.);
        let segment = |u: f32, v: f32, a: Pt, b: Pt| {
            let d = delta(b, a);
            let k = (((u - a.0) * d.0 + (v - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0., 1.);
            len(delta((u, v), point(a, b, k)))
        };
        let hand = (9. + 1.8 * wave * (t * 7.).sin(), 6. + 16. * wave);
        p.area(a.0, a.1.min(c0.1), b.0, b.1.max(c1.1), |i, j, col| {
            let f = (i - a.0) / (b.0 - a.0);
            let v = 31. * (lerp(c1.1, b.1, f) - j) / (lerp(c1.1, b.1, f) - lerp(a.1, c0.1, f));
            let u = f * 22. - 11.;
            if u.abs() < 0.94
                || u.abs() >= 10.9
                || !(0.4..30.7).contains(&v)
                || (v - 10.85).abs() < 0.82
                || (v - 21.39).abs() < 0.82
            {
                return col;
            }
            let dx = u - center;
            let face = (dx * 1.12).hypot(v - head) - 4.21;
            let shoulder = (dx * 1.29).hypot((v - 4.) * 0.78) - 9.8;
            let neck = (dx.abs() - 2.).max((v - 16.).abs() - 3.);
            let mut sdf = face.min(neck).min(shoulder);
            if near {
                let elbow = (7.4, 8. + 6. * wave);
                sdf = sdf
                    .min(segment(dx, v, (3., 13.), elbow) - 1.9)
                    .min(segment(dx, v, elbow, hand) - 1.44)
                    .min((dx - hand.0).hypot(v - hand.1) - 1.9);
            }
            mix(col, c(0x302336), 0.87 * ease(1.12, -0.83, sdf))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ridge_and_walls_meet_and_the_vent_sits_over_the_roof() {
        for house in ROW {
            for side in [-house.half, house.half] {
                assert_eq!(house.roof_point(side, 0.).2, house.eaves);
                assert_eq!(house.roof_point(side, house.depth).2, house.eaves);
            }
            let (u, v, z) = house.chimney();
            assert!(u.abs() + 6. < house.half && v > 7. && v + 7. < house.depth);
            assert!(z > house.roof_point(u, v).2);
        }
    }
}
