//! Side view of a shopper on the pavement, drawn at life-size in centimetres.
//! Integrate several moments of a stride over the camera exposure. The very
//! same coverage intercepts sunlight on the pavement and the shutter.
use super::walk::{Leg, Walk};
use super::*;

const ORIGIN: Pt = (78., 183.);
const WORLD_PER_CM: f32 = 1.73;

const SIZE: (usize, usize) = (156, 200);
const EXPOSURES: usize = 3;

struct Walker {
    coverage: Art,
    instant: Art,
    offset: f32,
    tone: u32,
    lateral: f32,
    lean: f32,
    hem: f32,
    centre: f32,
    depth: f32,
    facing: f32,
    height: f32,
    breadth: f32,
    ink: Color,
}

#[derive(Clone, Copy)]
struct Profile {
    zoom: f32,
    vanishing_x: f32,
    eye: f32,
    depth_step: f32,
    offset: f32,
}
impl Profile {
    fn at(self, side: f32, forward: f32, height: f32) -> Pt {
        let ratio = self.zoom / (self.zoom + side * self.depth_step);
        (
            ORIGIN.0 + (forward + self.offset + self.vanishing_x) * ratio - self.vanishing_x,
            ORIGIN.1 + (self.eye - height) * ratio - self.eye,
        )
    }
}

fn along(a: Pt, b: Pt, t: f32, offset: f32) -> Pt {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy).max(0.001);
    (
        a.0 + t * dx + dy / len * offset,
        a.1 + t * dy - dx / len * offset,
    )
}

impl Walker {
    pub(super) fn new() -> Self {
        let mut coverage = Art::new(SIZE.0, SIZE.1);
        coverage.unit = 1.;
        Self {
            instant: coverage.clone(),
            coverage,
            offset: 0.,
            tone: 0xffffff,
            lateral: 0.,
            lean: 0.,
            hem: 0.,
            centre: 0.,
            depth: 0.,
            facing: 1.,
            height: 1.,
            breadth: 1.,
            ink: c(0x46433e),
        }
    }

    fn profile(&self) -> Profile {
        let zoom = 1. + 0.32 * self.depth;
        Profile {
            zoom,
            vanishing_x: (self.centre - 510.) * self.facing * zoom / self.breadth,
            eye: 254. / self.height,
            depth_step: self.height * 0.32 / (175. / 0.75),
            offset: self.offset,
        }
    }
    fn silhouette(&mut self, knots: &[Pt]) {
        // Interpolate the outside edge before combining the parts in a single mask.
        let n = knots.len();
        let camera = self.profile();
        let mut outline = Vec::with_capacity(n * 5);
        for j in 0..n {
            let a = knots[(j + n - 1) % n];
            let b = knots[j];
            let c = knots[(j + 1) % n];
            let d = knots[(j + 2) % n];
            for k in 0..5 {
                let t = k as f32 / 5.;
                let axis = |a, b, c, d| {
                    b + 0.5
                        * t
                        * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
                };
                let h = -axis(a.1, b.1, c.1, d.1);
                let f = axis(a.0, b.0, c.0, d.0) + self.lean * ease(78., 158., h);
                outline.push(camera.at(self.lateral, f, h));
            }
        }
        self.instant.poly(&outline, self.tone);
    }

    fn leg(&mut self, leg: Leg, pelvis: Pt, near: bool) {
        self.lateral = if near { -7.7 } else { 7.7 };
        let shoe = leg.shoe;
        let (f, h) = shoe.ankle();
        let ankle = (f, -h);
        let camera = self.profile();
        let lateral = self.lateral;
        shoe.paint(
            &mut self.instant,
            |across, forward, height| camera.at(lateral + across, forward, height),
            near,
        );
        for ((along, h), radius) in shoe.contacts() {
            let weight = ease(5., 0., h) / EXPOSURES as f32;
            if weight < 0.001 {
                continue;
            }
            let (x, y) = camera.at(lateral, along, 0.);
            let w = radius + 2.;
            let d = 1.9 + 0.35 * h;
            self.coverage
                .area(x - w, y - d, x + w, y + d, |u, v, mut b| {
                    let r = ((u - x) / w).powi(2) + ((v - y) / d).powi(2);
                    b[2] = (b[2] + weight * ease(1., 0., r)).min(1.);
                    b
                });
        }
        let hip = (pelvis.0, -pelvis.1);
        let k = (leg.knee.0, -leg.knee.1);
        let thigh = |t, w| along(hip, k, t, w);
        let shin = |t, w| along(k, ankle, t, w);
        self.silhouette(&[
            thigh(0., 8.5),
            thigh(0.45, 8.),
            thigh(0.91, 6.7),
            shin(0.18, 6.4),
            shin(0.58, 6.1),
            shin(1.025, 4.65),
            shin(1.047, -4.6),
            shin(0.62, -6.8),
            shin(0.33, -6.6),
            thigh(0.92, -5.9),
            thigh(0.45, -8.8),
            thigh(0., -10.),
        ]);
    }

    fn arm(&mut self, phase: f32, near: bool, bob: f32) {
        self.lateral = if near { -12. } else { 12. };
        let swing = phase.cos() * (if near { -1. } else { 1. });
        let shoulder = (if near { -3.5 } else { 3. }, -131. + bob);
        let angle = 0.25 * swing - 0.06;
        let elbow = (
            shoulder.0 + 29. * angle.sin(),
            shoulder.1 + 29. * angle.cos(),
        );
        let bend = angle + 0.24 + 0.09 * swing;
        let wrist = (elbow.0 + 23. * bend.sin(), elbow.1 + 23. * bend.cos());
        let a = |t, w| along(shoulder, elbow, t, w);
        let b = |t, w| along(elbow, wrist, t, w);
        let hand = |u: f32, v: f32| {
            (
                wrist.0 + u * bend.cos() + v * bend.sin(),
                wrist.1 - u * bend.sin() + v * bend.cos(),
            )
        };
        self.silhouette(&[
            a(-0.06, -3.),
            a(-0.04, 4.),
            a(0.28, 6.6),
            a(0.88, 5.7),
            b(0.27, 4.9),
            b(0.69, 4.),
            hand(2.2, -0.5),
            hand(3.1, 3.5),
            hand(1.4, 8.),
            hand(-1., 8.5),
            hand(-2.7, 6.),
            hand(-2.3, 0.),
            b(0.72, -4.2),
            b(0.3, -5.9),
            a(1., -6.4),
            a(0.39, -7.8),
        ]);
    }

    fn body(&mut self, bob: f32, phase: f32) {
        self.lateral = 0.;
        // A single continuous profile from the crown to the hem. At street
        // distance the cheek and chin read as one turn of the contour.
        let outline = [
            (-8.6, -156.),
            (-7.5, -160.5),
            (-4., -164.),
            (2., -165.),
            (7., -163.6),
            (10.1, -160.),
            (10.5, -156.),
            (12.8, -151.6),
            (11.4, -150.),
            (10.4, -145.7),
            (7.5, -144.3),
            (4.5, -144.7),
            (5.9, -140.),
            (9.3, -136.5),
            (13.8, -126.),
            (15., -117.),
            (12.6, -105.),
            (13., -90.),
            (14., -76.),
            (6., -74.),
            (-4., -75.),
            (-15., -74.7),
            (-15., -89.),
            (-12., -108.),
            (-14., -122.),
            (-12., -132.),
            (-5.2, -139.),
            (-4.8, -145.),
            (-8., -148.),
            (-9., -151.),
        ]
        .map(|(x, y)| {
            (
                x + 0.6 * phase.sin() * ((y + 75.) / -90.),
                y + bob + self.hem * ease(-103., -76., y),
            )
        });
        self.silhouette(&outline);
    }

    fn pose(&mut self, t: f32, start: f32, crossing: f32, seed: i32, facing: f32) {
        self.facing = facing;
        self.depth = if facing > 0. {
            -0.15 - 0.19 * rnd(seed)
        } else {
            -0.53 - 0.22 * rnd(seed + 29)
        };
        self.height = WORLD_PER_CM * (0.88 + 0.20 * hash(seed, 2));
        self.breadth = self.height * (0.86 + 0.34 * hash(seed, 3));
        self.ink = [0.33; 3];
        self.lean = -2. + 6.8 * hash(seed, 12);
        self.hem = -2.5 + 11.5 * hash(seed, 13);
        let progress = (t - start) / crossing;
        self.centre = 510. + facing * (progress - 0.5) * 1320.;
        let stride = Walk::stride(seed);
        let distance =
            progress * 1320. * (1. + 0.32 * self.depth) / self.breadth + stride * rnd(seed + 12);
        self.coverage.px.fill([0.; 3]);
        let exposure_travel = 0.031 * (1320. / crossing) * (1. + 0.32 * self.depth);
        for sample in 0..EXPOSURES {
            let dt = ((sample as f32 + 0.5) / EXPOSURES as f32 - 0.5) * exposure_travel;
            self.offset = dt / self.breadth;
            self.instant.px.fill([0.; 3]);
            self.draw_instant(distance + dt / self.breadth, stride, seed);
            for (sum, p) in self.coverage.px.iter_mut().zip(&self.instant.px) {
                sum[0] += p[0] / EXPOSURES as f32;
                sum[1] += p[1] / EXPOSURES as f32;
            }
        }
    }

    fn draw_instant(&mut self, distance: f32, stride: f32, seed: i32) {
        let phase = TAU * distance / stride;
        let walk = Walk::at(distance, stride);
        let bob = 85.1 - walk.hip.1;
        self.tone = 0xff7300;
        self.leg(walk.legs[1], walk.hip, false);
        self.offset += walk.hip.0;
        self.arm(phase, false, bob);
        self.tone = 0xff9700;
        self.offset -= walk.hip.0;
        self.leg(walk.legs[0], walk.hip, true);
        self.offset += walk.hip.0;
        self.tone = 0xffcf00;
        self.body(bob, phase);
        self.tone = 0xffb800;
        self.arm(phase, true, bob);
        if seed % 5 == 1 {
            // A shopping bag hangs from the wrist and follows its pendulum.
            let swing = -phase.cos();
            let reach =
                -3.5 + 29. * (0.25 * swing - 0.06).sin() + 23. * (0.34 * swing + 0.18).sin();
            self.tone = 0xff8e00;
            self.silhouette(&[
                (reach - 2., -73. + bob),
                (reach + 2., -73. + bob),
                (reach + 5., -65. + bob),
                (reach + 10., -62. + bob),
                (reach + 9., -42. + bob),
                (reach - 9., -43. + bob),
                (reach - 8., -62. + bob),
                (reach - 4., -65. + bob),
            ]);
        }
        if seed % 4 == 2 {
            self.lateral = 0.;
            self.silhouette(&[
                (-8., -156. + bob),
                (-13., -154. + bob),
                (-13., -149. + bob),
                (-8., -147. + bob),
                (-5., -152. + bob),
            ]);
        }
    }

    pub(super) fn projected_shadow(&self, u: f32, v: f32, z: f32, direction: Pt) -> f32 {
        if z < self.depth {
            return 0.;
        }
        let zoom = 1. + self.depth * 0.32;
        let foot_u = 510. + (self.centre - 510.) * zoom + self.depth * direction.0;
        let x = (u - foot_u) * self.facing / self.breadth + ORIGIN.0;
        let y = (v - 506. - self.depth * direction.1) / self.height + ORIGIN.1;
        if x < 0. || x >= SIZE.0 as f32 || y < 0. || y >= SIZE.1 as f32 {
            return 0.;
        }
        let blur = 0.5 + 0.75 * (z - self.depth);
        (2. * self.coverage.at(x, y)[0]
            + self.coverage.at(x - blur, y - blur)[0]
            + self.coverage.at(x + blur, y + blur)[0])
            * 0.25
    }

    fn paint(
        &self,
        p: &mut Art,
        surfaces: &[(f32, f32, f32)],
        light: &super::sun::StreetLight<'_>,
    ) {
        let zoom = 1. + self.depth * 0.32;
        let (sx, sy) = (self.breadth / zoom, self.height / zoom);
        let foot_y = 252. + 254. / zoom;
        let radius = ORIGIN.0 * sx;
        let (w, unit) = (p.w, p.unit);
        p.area(
            self.centre - radius,
            foot_y - ORIGIN.1 * sy,
            self.centre + radius,
            foot_y + 14. * sy,
            |x, y, b| {
                let i = (y / unit) as usize * w + (x / unit) as usize;
                let u = (x - self.centre) * self.facing / sx + ORIGIN.0;
                let v = (y - foot_y) / sy + ORIGIN.1;
                let [cover, value, contact] = self.coverage.at(u, v);
                // The nearer foot reaches in front of the hip on the floor.
                let foot_depth = self.depth
                    - ease(ORIGIN.1 - 23., ORIGIN.1, v) * 13. * self.height / (175. / 0.75);
                let b = if (surfaces[i].2 - self.depth).abs() < 0.13 {
                    mul(b, 1. - 0.36 * contact)
                } else {
                    b
                };
                if foot_depth > surfaces[i].2 + 0.015 {
                    return b;
                }
                if cover < 0.002 {
                    return b;
                }
                let world_x = 510. + (x - 510.) * zoom;
                let world_y = 252. + (y - 252.) * zoom;
                let height = ORIGIN.1 - v;
                let crown = ease(142., 152., height);
                let cloth = mul(
                    self.ink,
                    (0.54 + 0.64 * value / cover)
                        * (1. - 0.23 * crown)
                        * (0.97 + 0.07 * noise(u * 0.16, v * 0.12)),
                );
                let turn = ((u - ORIGIN.0) / 19.).clamp(-1., 1.) * self.facing;
                let ink = light.on_clothing(
                    cloth,
                    world_x,
                    world_y,
                    self.depth,
                    turn,
                    (height / 165.).clamp(0., 1.),
                );
                mix(b, ink, cover)
            },
        );
    }
}

pub(super) struct Street {
    walkers: Vec<Walker>,
    active: usize,
}
impl Street {
    pub(super) fn new() -> Self {
        Self {
            walkers: Vec::new(),
            active: 0,
        }
    }
    pub(super) fn pose(&mut self, t: f32) {
        // Commuters, then a denser lunch hour, then gaps as the day winds down.
        const ENTRIES: &[f32] = &[
            -1.75, 0.21, 1.49, 2.71, 3.58, 4.33, 5.17, 5.86, 6.72, 7.51, 8.0, 8.94, 9.68, 10.42,
            11.55, 12.36, 13.62, 14.94,
        ];
        self.active = 0;
        for (i, &start) in ENTRIES.iter().enumerate() {
            let seed = i as i32 + 65;
            let crossing = 2.90 + 0.60 * hash(seed, 9);
            if t < start || t > start + crossing {
                continue;
            }
            if self.active == self.walkers.len() {
                self.walkers.push(Walker::new());
            }
            let facing = if matches!(i % 9, 0 | 2 | 3 | 6 | 8) {
                1.
            } else {
                -1.
            };
            self.walkers[self.active].pose(t, start, crossing, seed, facing);
            self.active += 1;
        }
        self.walkers[..self.active].sort_by(|a, b| b.depth.total_cmp(&a.depth));
    }
    pub(super) fn projected_shadow(&self, u: f32, v: f32, z: f32, sun: Pt) -> f32 {
        self.walkers[..self.active].iter().fold(0_f32, |cover, w| {
            cover.max(w.projected_shadow(u, v, z, sun))
        })
    }
    pub(super) fn paint(
        &self,
        p: &mut Art,
        surfaces: &[(f32, f32, f32)],
        light: &super::sun::StreetLight<'_>,
    ) {
        for w in &self.walkers[..self.active] {
            w.paint(p, surfaces, light);
        }
    }
}
