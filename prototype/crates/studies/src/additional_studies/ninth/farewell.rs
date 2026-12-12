//! Two routes through one garden. All distances on the ground, including
//! stride, turn radius and footprints, are in centimetres.
use super::super::eighth::Walk;
use super::figure::*;
use super::*;

const F: f32 = 936.;
const R: f32 = 107.;
const BEND: f32 = PI * 0.5;
const CROSS: f32 = 1155.;
const CELL: f32 = 113.;
const HEDGE: f32 = 82.;

// Rise and retreat in the same take. The hedge tops, the gravel, the
// shoulders and even the tips of the shoes use this one projection.
#[derive(Clone, Copy)]
struct View {
    z: f32,
    eye: f32,
    sn: f32,
    cs: f32,
}
impl View {
    fn at(t: f32) -> Self {
        let k = ease(0.09, 14.4, t);
        let z = -525. - 1250. * k;
        let eye = 354. + 1514. * k;
        let (sn, cs) = ((eye - 67.) / (lerp(883., 1360., k) - z)).atan().sin_cos();
        Self { z, eye, sn, cs }
    }
    fn scale(self, z: f32, h: f32) -> f32 {
        F / ((z - self.z) * self.cs + (self.eye - h) * self.sn)
    }
    fn project(self, x: f32, z: f32, h: f32) -> Pt {
        let s = self.scale(z, h);
        (
            510. + s * x,
            300. + s * ((self.eye - h) * self.cs - (z - self.z) * self.sn),
        )
    }
    fn ground(self, x: f32, y: f32, h: f32) -> Pt {
        let dy = y - 300.;
        let k = (self.eye - h) / (dy * self.cs + F * self.sn).max(0.01);
        ((x - 510.) * k, self.z + k * (F * self.cs - dy * self.sn))
    }
    fn wall(self, x: f32, y: f32, z: f32) -> Pt {
        let dy = y - 300.;
        let k = (z - self.z) / (F * self.cs - dy * self.sn);
        ((x - 510.) * k, self.eye - k * (F * self.sn + dy * self.cs))
    }
}
#[derive(Clone, Copy)]
struct Route {
    side: f32,
    offset: f32,
    bend: f32,
    start: f32,
    size: f32,
    speed: f32,
    stride: f32,
    phase: f32,
}
const PAIR: [Route; 2] = [
    Route {
        side: -1.,
        offset: 41.,
        bend: 1031.,
        start: 749.,
        size: 0.97,
        speed: 99.,
        stride: 106.,
        phase: 0.17,
    },
    Route {
        side: 1.,
        offset: 42.,
        bend: 1068.,
        start: 771.,
        size: 1.04,
        speed: 107.,
        stride: 111.,
        phase: 0.78,
    },
];
impl Route {
    fn ground(self, d: f32, lateral: f32) -> Pt {
        let from_bend = d + self.start - self.bend;
        let angle = (from_bend / R).clamp(0., BEND);
        let (sn, cs) = angle.sin_cos();
        let after = (from_bend - R * BEND).max(0.);
        (
            self.side * (self.offset + R * (1. - cs) + after * sn) + cs * lateral,
            self.bend + from_bend.min(0.) + R * sn + after * cs - self.side * sn * lateral,
        )
    }
    fn position(self, cam: View, d: f32, across: f32, h: f32) -> Pt {
        let (x, z) = self.ground(d, across * self.size);
        cam.project(x, z, h * self.size)
    }
    #[cfg(test)]
    // Signed distance to the grass at either side, including the arc and tangent.
    fn verge(self, x: f32, z: f32) -> f32 {
        let u = x * self.side - self.offset;
        let v = z - self.bend;
        if v <= 0. {
            return u.abs() - lerp(82., 68., ease(460., 790., z));
        }
        let (sn, cs) = BEND.sin_cos();
        let distance = if (u - R) * sn + v * cs > 0. {
            ((u - R) * cs - v * sn + R).abs()
        } else {
            ((u - R).hypot(v) - R).abs()
        };
        distance - 68.
    }
}

// Four beds around the crossing. Symbols mark pruned boxwood, with a
// full-width opening in the walls on each side for the two walking routes.
const NORTH: &[&[u8]] = &[
    b"#####.#######.#####",
    b"#...#.......#.....#",
    b"#.#.#######.#####.#",
    b"..#.......#.....#.#",
    b"#######.#.#####.#.#",
    b"#.....#.#.....#...#",
    b"#.###.#####.#.#####",
    b"#.#.#.....#.#......",
    b"#.#.#####.#.#######",
    b"#.#.......#.......#",
    b"#.#####.#######.#.#",
    b"#.....#.......#.#.#",
    b"#####.#####.#.###.#",
    b"....#.....#.#.....#",
    b"###.#######.#######",
];
const SOUTH: &[&[u8]] = &[
    b"###.#######.#######",
    b"#.#.......#.....#.#",
    b"#.#######.#.###.#.#",
    b"#.....#.#...#.#...#",
    b"#####.#.#####.#####",
    b"....#.#.....#.....#",
    b"###.#.#####.#####.#",
    b"#...#.....#.....#.#",
    b"#.#######.#####.#.#",
    b"#.......#.......#..",
    b"#.###.#.###########",
    b"#...#.#.......#...#",
    b"#####.#######.#.#.#",
    b"#.....#.........#.#",
    b"#.###########.#####",
];

fn planted(i: i32, j: i32) -> bool {
    let (a, b) = (i.abs() - 1, j.abs() - 1);
    if !(0..19).contains(&a) || !(0..15).contains(&b) {
        return false;
    }
    let pattern = if i * j > 0 { NORTH } else { SOUTH };
    pattern[b as usize][a as usize] == b'#'
}
fn cell(x: f32, z: f32) -> (i32, i32) {
    let axis = |u: f32| ((u.abs() / CELL).floor() as i32) * u.signum() as i32;
    (axis(x), axis(z - CROSS))
}

fn cypress(p: &mut Art, x: f32, y: f32, h: f32, w: f32, id: i32) {
    let lean = w * (rnd(id * 17) - 0.5) * 0.49;
    let seed = id as f32 * 6.37;
    let shade = rnd(id * 3);
    p.line((x, y), (x + lean * 0.49, y - 0.78 * h), w * 0.265, 0x211f27);
    p.stroke(
        (x - 0.078 * w, y),
        (x - 0.042 * w, y - 0.57 * h),
        w * 0.042,
        0x94805c,
        0.75,
    );
    let mid = grad(0x1a282b, 0x153539, shade);
    let lit = grad(0x577044, 0x8c8545, shade);
    p.area(
        x - 1.6 * w,
        y - 1.075 * h,
        x + 1.6 * w,
        y - 0.08 * h,
        |a, b, col| {
            let v = (y - b) / h;
            let u = (a - x - v * lean) / w;
            let coarse = noise(2.9 * u + seed, 15. * v);
            let tuft = noise(u * 11. + seed, v * 39.);
            let fine = noise(u * 28., v * 73. + seed);
            let width = (1. - v * v).max(0.).sqrt() * 0.96;
            let edge = width + 0.31 * (coarse - 0.5) + 0.2 * (tuft - 0.5) + 0.114 * (fine - 0.5);
            if u.abs() > edge || v < 0.071 + 0.12 * coarse || v > 1. + 0.034 * tuft {
                return col;
            }
            let scatter = 0.38 * coarse + 0.31 * tuft + 0.31 * fine;
            let light = ease(0.17, 0.91, scatter - 0.38 * u + v * 0.12 - 0.17);
            let leaves = mix(mid, lit, light);
            mix(
                leaves,
                c(0xffda77),
                0.74 * ease(0.62, 0.95, scatter - 0.32 * u) * light,
            )
        },
    );
}

const FAR: f32 = 3310.;
pub(super) fn park(p: &mut Art) {
    // A vertical, distant plate. Its base and the edge of the garden meet
    // on one line even when the camera is high above the first path.
    p.fade(0., 0., 1020., 600., 0x4c7b91, 0xffddb5);
    p.glow(277., 466., 421., 198., 0xffdfad, 0.87);
    for j in 0..52 {
        p.glow(
            1020. * rnd(j),
            290. + 158. * rnd(j - 93),
            41. + 105. * rnd(j - 3),
            9. + 19. * rnd(j - 61),
            0xffedda,
            0.48,
        )
    }
    ridge(p, 583., 143., 7.39, 0xa6958a);
    ridge(p, 586., 117., 12.3, 0x6e7c77);
    for j in 0..49 {
        let x = (j as f32 + rnd(j) * 0.73) * 21.;
        let y = 580. + 31. * rnd(j + 146);
        let k = 32. + 44. * rnd(j + 846);
        spray(
            p,
            x,
            y - 23.,
            k,
            542 + j,
            [0x172b32, 0x314b43, 0x596a4c, 0x959b62, 0xefd27c],
        )
    }
    for j in 0..23 {
        let h = 89. + 113. * rnd(j + 660);
        cypress(p, (j as f32 + 0.63) * 44., 593., h, h * 0.156, 36 + j);
    }
    p.glow(328., 495., 192., 163., 0xffdf9a, 0.52);
    soften(p, 1.96);
}

fn garden(p: &mut Art, base: &Art, cam: View) {
    let edge = cam.project(0., FAR, 0.).1;
    p.area(0., 0., 1020., edge + 1., |x, y, _| {
        let (u, h) = cam.wall(x, y, FAR);
        base.at(510. + u / 6.95, 600. - h / 6.95)
    });
    p.area(0., edge, 1020., 600., |x, y, _| {
        let (a, z) = cam.ground(x, y, 0.);
        let lo = noise(a * 0.019, z * 0.019);
        let dust = noise(a * 0.18, z * 0.18);
        let canopy = noise((a - z * 0.52) * 0.003, z * 0.0017 + 9.);
        let distance = (a.abs() - 100.).min((z - CROSS).abs() - 100.);
        let mut path = grad(0xb78a60, 0xffe6aa, 0.32 * lo + 0.37 * dust + 0.19 * canopy);
        let grass = grad(0x536e31, 0xbfb953, 0.47 * lo + 0.45 * dust);
        let border = if a.abs() > 2270. || z > 2970. {
            1.
        } else {
            ease(-19., 2., distance) * 0.43
        };
        path = mix(path, grass, border);
        let (i, j) = cell(a - 52., z + 63.);
        let (near_i, near_j) = cell(a - 17., z + 21.);
        let cast = if planted(i, j) || planted(near_i, near_j) {
            0.63
        } else {
            0.
        };
        let flecks = 0.38 * ease(0.59, 0.24, canopy + lo * 0.21);
        mix(path, c(0x182732), cast + flecks * 0.73)
    });
    for j in -9..=9 {
        let z = 3116. + 0.9 * (j as f32).abs() * 16.;
        let x = j as f32 * 313. + 109.;
        let (u, v) = cam.project(x, z, 0.);
        let h = (907. + rnd(j + 89) * 470.) * if j.abs() <= 1 { 0.59 } else { 1. };
        let w = cam.scale(z, 321.) * (119. + 36. * rnd(j + 81));
        cypress(p, u, v, v - cam.project(x, z, h).1, w, j + 716)
    }
    for d in [-1., 1.] {
        for j in 0..13 {
            let z = 2885. - j as f32 * 266.;
            let x = (2311. + 108. * rnd(j + 311)) * d;
            let (u, v) = cam.project(x, z, 0.);
            let s = cam.scale(z, 366.);
            if u < -200. * s || u > 1020. + 200. * s {
                continue;
            }
            let h = 961. + 467. * rnd(j + 19);
            cypress(
                p,
                u,
                v,
                v - cam.project(x, z, h).1,
                s * 148.,
                j + 519 + d as i32,
            )
        }
    }
    p.glow(346., edge - 18., 285., 243., 0xffca85, 0.26)
}
#[derive(Clone, Copy)]
struct Joint(f32, f32, f32);
fn swing(phase: f32, sign: f32, twist: f32, scale: f32) -> [Joint; 3] {
    let reach = -(phase + 0.17).cos() * sign;
    let angle = reach * 0.296 * scale - 0.086;
    let fore = angle + 0.269 + 0.076 * reach + 0.048 * sign * (phase - 0.14).sin();
    let mut chain = [(
        (if scale < 1. { 13.5 } else { 15.05 }) * sign,
        0.,
        38.6 + sign * 0.56 * (phase - 0.17).sin(),
    ); 3];
    for (i, (length, rot, spread)) in [
        (29.6, angle, 0.147 - 0.042 * reach),
        (24.7, fore, -0.018 - 0.07 * reach),
    ]
    .into_iter()
    .enumerate()
    {
        let (lat, depth, h) = chain[i];
        let reach = length * spread.cos();
        chain[i + 1] = (
            lat + length * spread.sin() * sign,
            depth + reach * rot.sin(),
            h - reach * rot.cos(),
        );
    }
    let (sn, cs) = twist.sin_cos();
    chain.map(|(lat, depth, h)| Joint(lat * cs + depth * sn, depth * cs - lat * sn, h))
}

// The existing heel-to-toe cycle supplies sagittal joint positions. Put each
// point on the arc separately: a planted shoe stays at the same world address
// even when the walker has already turned their shoulders into the bend.
fn walk(p: &mut Art, cam: View, r: Route, t: f32) {
    let left = r.side < 0.;
    let d = r.speed * t;
    let dist = d / r.size + r.phase * r.stride;
    let phase = dist / r.stride * TAU;
    let cycle = Walk::at(dist, r.stride);
    let hip = cycle.hip.1;
    let walk = d + cycle.hip.0 * r.size;
    let tilt = 1.32 * (phase - 0.16).sin();
    let centre = r.position(cam, walk, tilt, hip);
    let (xc, z) = r.ground(walk, tilt * r.size);
    let factor = cam.scale(z, hip * r.size) * r.size;
    let facing =
        r.side * ((r.start + walk - r.bend) / R).clamp(0., BEND) - (xc / (z - cam.z)).atan();
    if !(-100. ..=1120.).contains(&centre.0) {
        return;
    }
    let world = |lateral: f32, ahead: f32, h: f32| r.position(cam, d + ahead * r.size, lateral, h);
    let side = r.side;
    let glance = ease(
        if left { 0.31 } else { 0.74 },
        if left { 1.22 } else { 1.67 },
        t,
    ) * ease(3.23, 2.04, t);
    let check = ease(2.68, 3.92, t) * ease(7.27, 5.79, t);
    let twist = 0.107 * (phase + 0.17).cos() + side * (0.046 * check - 0.067 * glance);

    let arms = |sign: f32| swing(phase, sign, twist, if left { 0.96 } else { 1.02 });
    let hand_space =
        |Joint(x, depth, h): Joint| Joint(x + tilt * 0.66, cycle.hip.0 + depth + 3., hip + h);
    let project_shadow = |lat: f32, ahead: f32, h: f32| {
        let (u, z) = r.ground(d + ahead * r.size, lat * r.size);
        cam.project(u + h * r.size * 0.62, z - h * r.size * 0.73, 0.)
    };

    let ankles = cycle.legs.map(|l| l.shoe.ankle());
    let shadow_hip = project_shadow(tilt, 0., hip);
    let head = project_shadow(tilt, 4., hip + 69.);
    let shoulders = project_shadow(tilt, 4., hip + 50.);
    let floor = r.position(cam, d, 0., 0.);
    let shadows = [0, 1].map(|i| {
        let side = if i == 0 { 8. } else { -8. };
        let leg = cycle.legs[i];
        let foot = project_shadow(side, ankles[i].0, ankles[i].1);
        let contact = |u: f32| (leg.shoe.point(u, 0.), side + side.signum() * 0.067 * u);
        for (offset, width) in [(-5.8, 4.8), (1., 4.5), (11., 5.), (16., 4.6)] {
            let ((forward, h), across) = contact(offset);
            let alpha = ease(4.1, 0.1, h);
            let (x, y) = project_shadow(across, forward, 0.);
            p.glow(
                x,
                y,
                (width + 2. + h * 0.31) * factor,
                (2.36 + h * 0.29) * factor,
                0x271b22,
                0.66 * alpha,
            );
        }
        let knee = project_shadow(side, leg.knee.0, leg.knee.1);
        let [shoulder, elbow, wrist] = arms(side.signum())
            .map(hand_space)
            .map(|Joint(x, z, h)| project_shadow(x, z, h));
        (
            foot,
            knee,
            project_shadow(tilt + side, 0., hip),
            shoulder,
            elbow,
            wrist,
        )
    });
    // One soft penumbra. Overlapping limbs cannot darken the same shadow twice.
    p.area(
        head.0.min(floor.0) - 64. * factor,
        floor.1 - 30. * factor,
        head.0.max(floor.0) + 64. * factor,
        head.1 + 30. * factor,
        |x, y, under| {
            let dist = |a: Pt, b: Pt, rad: f32| {
                let ab = delta(b, a);
                let u = delta((x, y), a);
                let t =
                    ((u.0 * ab.0 + u.1 * ab.1) / (ab.0 * ab.0 + ab.1 * ab.1 + 0.001)).clamp(0., 1.);
                len(delta((x, y), point(a, b, t))) / factor - rad
            };
            let mut shade = dist(shoulders, shadow_hip, 14.)
                .min(dist(shoulders, head, 6.2))
                .min(dist(shift(head, -4. * factor, -1.), head, 8.1));
            for &(a, b, h, s, e, w) in &shadows {
                shade = shade
                    .min(dist(a, b, 4.8))
                    .min(dist(b, h, 7.))
                    .min(dist(s, e, 6.5))
                    .min(dist(e, w, 5.3))
                    .min(dist(s, shoulders, 6.));
            }
            let softness = 1.5 + 5. * ease(floor.1, head.1, y);
            mix(
                under,
                mix(mul(under, 0.38), c(0x443449), 0.49),
                0.63 * ease(softness, -softness, shade),
            )
        },
    );
    // There is no independent screen-space walk cycle. Project both hips,
    // knees and the rolling soles from the actual footprint on the curve.
    let leg_order = if facing > 0. { [1, 0] } else { [0, 1] };
    let ink = if left { 0x2a1b29 } else { 0x1e1b21 };
    let shoe = 0x151219;
    for i in leg_order {
        let sign = if i == 0 { 1. } else { -1. };
        let footprint = 8. * sign;
        let hip_p = world(tilt + footprint, cycle.hip.0, hip);
        let leg = cycle.legs[i];
        let knee = world(footprint + tilt * 0.46, leg.knee.0, leg.knee.1);
        let ankle = world(footprint, ankles[i].0, ankles[i].1);
        let mut last = None;
        // A rounded toe box and a heel cup, both on the same rolling sole.
        for (u, height, radius) in [
            (16.9, 3.21, 3.08),
            (13., 4.1, 4.2),
            (8., 5.1, 4.9),
            (3., 5.5, 5.05),
            (-1.9, 5.1, 4.83),
            (-5.3, 4.2, 3.98),
        ] {
            let (along, up) = leg.shoe.point(u, height);
            let q = world(footprint + sign * 0.045 * u, along, up);
            let w = radius * factor * (if left { 0.92 } else { 1. });
            if let Some(b) = last {
                p.line(b, q, 1.79 * w, shoe)
            }
            p.oval(q.0, q.1, w, w * 0.87, shoe);
            last = Some(q)
        }
        let (sole_x, sole_h) = leg.shoe.point(-4.2, 1.08);
        let heel = world(footprint, sole_x, sole_h);
        let k = ease(0.45, 6.6, sole_h);
        p.egg(
            heel.0,
            heel.1,
            3.8 * factor,
            1.85 * factor,
            0.,
            0x725244,
            k * 0.89,
        );
        let color = if i == leg_order[1] { ink } else { 0x221923 };
        let w = if left { 1.02 } else { 1.125 };
        let tibia = Frame::to(knee, ankle, w * factor);
        tibia.shape(
            p,
            &[
                (-5.6, -0.05),
                (5.5, -0.05),
                (5.9, 0.25),
                (4.56, 0.76),
                (5., 0.85),
                (4.03, 0.96),
                (-4.2, 0.965),
                (-5.5, 0.87),
                (-5.1, 0.71),
                (-6.03, 0.29),
            ],
            color,
        );
        let thigh = Frame::to(hip_p, knee, w * factor);
        thigh.shape(
            p,
            &[
                (-8.1, -0.04),
                (8.2, -0.04),
                (7.7, 0.45),
                (5.6, 1.04),
                (-5.1, 1.04),
                (-6.2, 0.86),
                (-7.5, 0.38),
            ],
            color,
        );
        p.oval(knee.0, knee.1, 5.69 * w * factor, 5.82 * w * factor, color);
    }

    // One contour for the coat. Sleeves move in opposition to the stride;
    // paint the far one first, even as the path turns away from the viewer.
    let coat = if left { 0x9b3b32 } else { 0x142332 };
    let sleeve = if left { 0x92352c } else { 0x152432 };
    let rim = if left { 0xe97a49 } else { 0x97633f };
    let near = side;
    let arm = |p: &mut Art, sign: f32, fill: u32| {
        let [a, b, c] = arms(sign)
            .map(hand_space)
            .map(|Joint(x, z, h)| world(x, z, h));
        let hand = Frame::to(b, c, factor);
        hand.shape(
            p,
            &[
                (-2.87, 0.93),
                (2.63, 0.93),
                (3.02, 1.13),
                (0.65, 1.29),
                (-1.9, 1.26),
                (-3.06, 1.14),
            ],
            0x5b3026,
        );
        let cap = Frame::to(a, b, factor);
        cap.shape(
            p,
            &[
                (-5.35, 0.04),
                (-4.4, -0.115),
                (-1.3, -0.155),
                (3.05, -0.092),
                (5.52, 0.118),
                (5.66, 0.35),
                (4.71, 0.89),
                (5.14, 1.02),
                (1.2, 1.12),
                (-4.62, 1.04),
                (-5.52, 0.77),
            ],
            fill,
        );
        let arm = Frame::to(b, c, factor);
        arm.shape(
            p,
            &[
                (-4.62, -0.13),
                (4.46, -0.13),
                (5.17, 0.23),
                (4.46, 0.65),
                (4.52, 0.89),
                (3.4, 0.94),
                (-4.03, 0.95),
                (-4.32, 0.61),
                (-5.33, 0.33),
            ],
            fill,
        );
        p.oval(b.0, b.1, 4.88 * factor, 5.25 * factor, fill)
    };
    arm(p, -near, coat);
    // The collar and the hips are two projected endpoints. Use them as
    // the frame's vertical axis so the sleeve cannot stand proud of the
    // coat when the camera orbits from a rear to a high view.
    let origin = world(tilt, cycle.hip.0 + 1., hip);
    let collar = world(tilt * 0.62, cycle.hip.0 + 4., hip + 50.);
    let chest = factor * (0.59 + 0.41 * (facing + twist).cos().abs());
    let frame = Frame {
        o: origin,
        x: (chest, 0.),
        y: ((origin.0 - collar.0) / 50., (origin.1 - collar.1) / 50.),
    };
    let length = if left { 26.4 } else { 10.7 };
    let flap = 1.6 * (phase + 0.39).sin();
    let hem = if left { 21.9 } else { 17.2 };
    let waist = if left { 13.9 } else { 16.3 };
    // The fitted shoulder line slopes away from the neck. Each coat hem
    // follows the hip in advance instead of moving as a rectangular block.
    frame.shape(
        p,
        &[
            (-18., -42.),
            (-14.6, -45.7),
            (-10., -48.5),
            (-6., -52.),
            (6., -52.),
            (9.8, -47.5),
            (15.1, -45.4),
            (18.66, -41.8),
            (17.4, -33.),
            (waist, -15.),
            (17.3, 0.8),
            (hem, length - 2. + flap),
            (hem * 0.55, length + 0.1),
            (3.4, length + 1.6),
            (-3., length + 0.42),
            (-hem, length - flap),
            (-16.85, 1.),
            (-waist, -14.),
            (-16.7, -31.),
        ],
        coat,
    );
    frame.curve(p, (-7., -51.), (-9., -47.4), (-16.6, -43.1), 0.95, rim);
    let centre_head = world(
        0.8 * tilt - 1.6 * side * glance,
        cycle.hip.0 + 5.25,
        hip + 62.95,
    );
    let gaze = facing + 0.25 * side * check - 0.52 * side * glance;
    p.line(collar, centre_head, factor * 9.5, 0x331e22);
    let h = Frame::new(centre_head, factor, 0.027 * phase.sin() + 0.04 * gaze);
    let yaw = gaze.sin();
    h.shape(
        p,
        &[(-5., 5.), (-4.9, 16.), (5.3, 15.7), (4.78, 4.)],
        0x542c26,
    );
    let face = Frame::rotated(centre_head, factor * yaw.signum(), factor, 0.041 * gaze);
    face.shape(
        p,
        &[
            (-6.3, -8.),
            (2.6, -10.),
            (7., -6.),
            (8.7, -0.4),
            (8.2 + 2.6 * yaw.abs(), 2.4),
            (8.3, 3.3),
            (7., 8.5),
            (1., 9.2),
            (-5., 5.),
        ],
        0x391f20,
    );
    let hair = Frame::new(h.at(-1.9 * yaw, -0.37), factor, 0.04 * gaze);
    if left {
        hair.shape(
            p,
            &[
                (-9., 1.1),
                (-9.1, -4.3),
                (-6., -9.2),
                (-0.9, -11.8),
                (5., -10.5),
                (8.7, -6.8),
                (9.63, -1.34),
                (8.6, 4.5),
                (9.8 - 3.85 * yaw, 10.7),
                (-3. * yaw, 12.9),
                (-10.2 - 3.4 * yaw, 11.),
                (-8.57 - yaw, 7.),
            ],
            0x2b1820,
        );
        let tail = Frame::new(
            hair.at(-6.3 - 2.7 * yaw, 0.65),
            factor,
            -0.22 + 0.12 * phase.sin() - 0.25 * yaw,
        );
        tail.shape(
            p,
            &[
                (-2.8, -1.2),
                (-6., 1.),
                (-7.3, 7.8),
                (-5.5, 17.),
                (-7.1, 22.),
                (-1., 18.),
                (1., 9.),
                (2.5, 1.2),
            ],
            0x2b1820,
        );
    } else {
        hair.shape(
            p,
            &[
                (-8.1, 3.8),
                (-10., -2.),
                (-8., -8.5),
                (-4.3, -11.27),
                (0.8, -12.1),
                (4., -11.),
                (7.7, -10.65),
                (9.55, -6.8),
                (8.9, -1.),
                (7., 4.7),
                (-3. * yaw, 7.1),
            ],
            0x1f181a,
        )
    }
    hair.curve(
        p,
        (-8.7, -3.2),
        (-8.3, -10.2),
        (-0.57, -11.3),
        0.84,
        0xebae63,
    );
    arm(p, near, sleeve);
}

// Trace a screen ray from the level of the clipped hedge to the path.
// Only the two cell boundaries facing the camera can be crossed. Advance
// to the nearer boundary and evaluate the leaf texture in world space.
fn hedge_hit(x: f32, z: f32, dx: f32, dz: f32) -> Option<(f32, f32)> {
    let mut t = 0.;
    let side = if dx > 0. { 1 } else { -1 };
    let (mut i, mut j) = cell(x, z);
    let next = |k: i32| if k < 0 { k } else { k + 1 };
    let mut face = 0.;
    for _ in 0..14 {
        if planted(i, j) {
            return Some((t, face));
        }
        let tz = (CROSS + CELL * next(j) as f32 - z) / dz;
        let tx = (CELL * next(i * side) as f32 * side as f32 - x) / dx;
        if tx < tz {
            t = tx;
            i += side;
            face = side as f32
        } else {
            t = tz;
            j += 1;
            face = 2.
        }
        if t >= 1. {
            break;
        }
    }
    None
}

fn boxes(p: &mut Art, cam: View, front: bool, t: f32) {
    let start = cam
        .project(
            0.,
            if front {
                CROSS - CELL
            } else {
                CROSS + CELL * 16.
            },
            HEDGE + 5.,
        )
        .1;
    let end = if front {
        601.
    } else {
        cam.project(0., CROSS + CELL, 0.).1 + 4.
    };
    p.area(0., start, 1020., end, |x, y, under| {
        let (u, v) = cam.ground(x, y, HEDGE);
        let dx = u * (HEDGE / (cam.eye - HEDGE));
        let dz = (v - cam.z) * (HEDGE / (cam.eye - HEDGE));
        // A little unevenness on the cut top, kept fixed to the plants.
        let rough = 3.9 * (noise(u * 0.15, v * 0.12) - 0.5);
        let a = u + rough;
        let b = v + rough;
        let Some((hit, face)) = hedge_hit(a, b, dx, dz) else {
            return under;
        };
        let z = b + hit * dz;
        if (z < CROSS) != front {
            return under;
        }
        let wx = a + hit * dx;
        let h = HEDGE * (1. - hit);
        let sway = (z * 0.035 + wx * 0.023 - t * 1.52).sin() * 1.08 * (1. - hit);
        let leaf = noise(0.178 * (wx + sway + h), 0.198 * (z - h));
        let tuft = noise(0.043 * (wx - h), 0.047 * (z + h));
        let bed = noise(0.0031 * (wx - 0.48 * z), 0.0031 * z);
        let flecks = 0.56 * leaf + 0.27 * tuft + 0.17 * bed;
        let mut tone = if face == 0. {
            let height = grad(0x33572a, 0xc0bf5b, ease(0.14, 0.86, flecks));
            let sun = ease(0.65, 0.94, flecks) * 0.69;
            mix(height, c(0xffed91), sun)
        } else {
            let glancing = if face == 1. {
                0.59
            } else if face == 2. {
                0.12
            } else {
                0.03
            };
            let fy = (1. - hit) * (0.7 + glancing) * flecks;
            grad(0x102627, 0x839848, fy + ease(14., 0., h) * 0.03)
        };
        let band = (wx - 0.46 * z).abs();
        let cloud = 0.32 * ease(0.24, 0.68, bed) + 0.43 * ease(2100., 960., band);
        tone = mul(tone, 0.53 + 0.65 * cloud);
        mix(tone, c(0xffcc98), ease(1880., 3760., z) * 0.34)
    })
}
fn verge(p: &mut Art, cam: View, t: f32) {
    // Flowers just below the inner lip of the boxwood. Both sides share a
    // breeze; the plant bases and the gravel share the camera projection.
    for d in [-1., 1.] {
        for j in 0..184 {
            let n = j + 212 * d as i32;
            let z = 1014. - 8.7 * j as f32;
            if z < cam.z + 150. {
                continue;
            }
            let x = (80. + 30. * rnd(n + 43)) * d;
            let (a, b) = cam.project(x, z, 0.);
            let s = cam.scale(z, 30.);
            if b > 618. + s * 66. || b < 10. {
                continue;
            }
            let h = 21. + rnd(n) * 34.;
            let wind = (0.015 * z + 1.89 * t).sin() + 0.58 * (3.46 * t + 0.036 * z).sin();
            let (u, v) = cam.project(x + wind * 3. + rnd(n + 13) * 8. - 4., z, h);
            p.stroke((a, b), (u, v), 1.6 * s, 0x495227, 0.89);
            p.egg(
                (a + u) * 0.5 + 3. * d * s,
                (b + v) * 0.5,
                7.1 * s,
                2.4 * s,
                -0.68 * d,
                0x627333,
                0.92,
            );
            let col =
                [0xffbd30, 0xf5ebce, 0xbd472b, 0xf0684c, 0xffdb94][(5. * rnd(n - 99)) as usize % 5];
            let r = (3.3 + 3. * rnd(n + 71)) * s;
            for k in 0..5 {
                let (dx, dy) = rot(u, v, 0.6 * r, k as f32 * TAU * 0.2 + t * 0.02);
                p.egg(dx, dy, r * 0.49, r * 0.39, k as f32, col, 0.94)
            }
            p.oval(u, v, 0.4 * r, 0.32 * r, 0xcb641e)
        }
    }
}

pub(super) fn part(p: &mut Art, base: &Art, t: f32) {
    let cam = View::at(t);
    garden(p, base, cam);
    boxes(p, cam, false, t);
    for route in PAIR {
        walk(p, cam, route, t)
    }
    boxes(p, cam, true, t);
    verge(p, cam, t);
    p.glow(385., cam.project(0., FAR, 0.).1, 441., 199., 0xffe6a3, 0.13);
    p.all(|x, y, b| {
        let vignette = ((x - 510.) / 540.).powi(2) + ((y - 280.) / 371.).powi(2);
        mul(b, 1.08 - 0.12 * vignette)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walkers_clear_the_hedges_as_the_view_rises() {
        for n in 0..=336 {
            let time = n as f32 / 24.;
            let cam = View::at(time);
            for route in PAIR {
                for side in [-23., 0., 23.] {
                    let (x, z) = route.ground(time * route.speed, side);
                    let (i, j) = cell(x, z);
                    assert!(!planted(i, j));
                    let pt = cam.project(x, z, 0.);
                    let world = cam.ground(pt.0, pt.1, 0.);
                    assert!(len(delta(world, (x, z))) < 0.003);
                }
            }
        }
        let near = View::at(0.);
        let far = View::at(14.);
        assert!(near.scale(750., 85.) > far.scale(CROSS, 85.) * 2.);
    }

    #[test]
    fn opposite_sides_of_the_stride_and_each_arm_keep_their_lengths() {
        for i in 0..=100 {
            let phase = i as f32 * 0.01 * TAU;
            for r in PAIR {
                let [sh, el, wr] = swing(phase, r.side, 0.14 * phase.cos(), 1.);
                let length = |u: Joint, v: Joint| (u.0 - v.0).hypot(u.1 - v.1).hypot(u.2 - v.2);
                assert!((length(sh, el) - 29.6).abs() < 0.001);
                assert!((length(el, wr) - 24.7).abs() < 0.001);
                if phase.cos().abs() > 0.72 {
                    assert!((wr.1 - sh.1) * r.side * phase.cos() < 0.);
                }
            }
        }
    }
    #[test]
    fn both_curves_keep_a_planted_foot_fixed_until_push_off() {
        for route in PAIR {
            for i in 0..248 {
                let d = i as f32 * route.speed / 24.;
                let dist = d / route.size + route.phase * route.stride;
                let walk = Walk::at(dist, route.stride);
                for (j, leg) in walk.legs.iter().enumerate() {
                    let u = dist / route.stride + j as f32 * 0.5;
                    if u.fract() > 0.60 {
                        continue;
                    }
                    // During heel strike the ball is still in the air. Test
                    // whichever hinge is actually carrying the weight.
                    let pivot = if leg.shoe.point(11., 0.).1 > 0. {
                        -5.8
                    } else {
                        11.
                    };
                    let (forward, h) = leg.shoe.point(pivot, 0.);
                    assert!(h.abs() < 0.001);
                    let side = if j == 0 { 8. } else { -8. };
                    let planted =
                        (u.floor() - j as f32 * 0.5 + 0.25 - route.phase) * route.stride + pivot;
                    let expected = route.ground(planted * route.size, side * route.size);
                    let mark = route.ground(d + forward * route.size, side * route.size);
                    assert!(route.verge(mark.0, mark.1) < 0.);
                    assert!(len(delta(mark, expected)) < 0.002, "step {i}, leg {j}");
                }
            }
        }
    }
}
