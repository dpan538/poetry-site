//! Guests walk along an aisle, turn towards a real seat, eat, and leave.
//! X and height use doorway units; one unit of depth is 233 doorway units.
use super::walk::Walk;
use super::*;

const DEPTH_UNIT: f32 = 175. / 0.75;
const BODY_UNIT: f32 = 1.73;
type Floor = (f32, f32);
fn project(x: f32, z: f32, h: f32) -> Pt {
    let k = 1. / (1. + 0.32 * z);
    (510. + x * k, 252. + (254. - h) * k)
}

#[derive(Clone, Copy)]
struct Place {
    foot: Floor,
    facing: Pt,
    rim: Floor,
    table_z: f32,
}
fn place(index: usize) -> Place {
    // The outer right front chair has a back; the others here are stools.
    let (side, front, offset, side_seat) = match index {
        0 => (-1., true, 51., false),
        1 => (-1., true, 0., true),
        2 => (1., true, 51., false),
        3 => (1., false, -52., false),
        4 => (1., false, 0., true),
        5 => (-1., false, -52., false),
        _ => (1., true, -52., false),
    };
    let s = if front { 0.857 } else { 0.618 };
    let table_z = (1. / s - 1.) / 0.32;
    let cx = side * if front { 221. } else { 218. };
    if side_seat {
        let z = table_z + 0.48 * 0.75;
        return Place {
            foot: (cx - side * 147., z),
            facing: (side, 0.),
            rim: (cx - side * 89., z + 0.01),
            table_z,
        };
    }
    let z = table_z
        + 0.75
            * if front && offset * side > 0. {
                -0.35
            } else {
                -0.19
            };
    Place {
        foot: (cx + offset, z),
        facing: (-side * 0.23, 0.973),
        rim: (cx + offset - side * 7., table_z + 0.19),
        table_z,
    }
}

#[derive(Clone, Copy)]
struct Visit {
    seat: usize,
    start: f32,
    end: f32,
    front_in: bool,
    front_out: bool,
}
const VISITS: [Visit; 13] = [
    visit(0, 0.22, 6.42),
    visit(3, 0.89, 5.81),
    visit(2, 1.64, 8.63),
    visit(5, 2.55, 8.91),
    visit(1, 3.72, 10.95),
    visit(4, 4.66, 11.64),
    visit(6, 5.55, 13.45),
    visit(3, 6.12, 12.77),
    visit(0, 6.89, 13.78),
    visit(2, 8.93, 15.08),
    visit(5, 9.33, 14.42),
    Visit {
        front_in: true,
        ..visit(1, 11.32, 15.72)
    },
    Visit {
        front_in: true,
        ..visit(4, 12.04, 15.91)
    },
];
const fn visit(seat: usize, start: f32, end: f32) -> Visit {
    Visit {
        seat,
        start,
        end,
        front_in: false,
        front_out: end > 12.9,
    }
}

#[derive(Clone, Copy)]
struct Guest {
    foot: Floor,
    angle: f32,
    seated: f32,
    meal: f32,
    step: f32,
    bite: f32,
    seed: i32,
    place: Place,
    exposure: Pt,
}

fn route(place: Place, front: bool, rank: i32, progress: f32) -> (Floor, f32, f32) {
    let side = place.foot.0.signum();
    let aisle = side * (6. + hash(rank, 3) * 31.);
    let cross = if place.facing.1 > 0.5 {
        (place.foot.1 - 0.28).max(0.015)
    } else {
        place.foot.1
    };
    let points = if front {
        let entry_side = if rank % 2 == 0 { 1. } else { -1. };
        [
            (entry_side * 680., -0.36),
            (entry_side * 118., -0.36),
            (aisle, -0.22),
            (aisle, cross),
            place.foot,
        ]
    } else {
        [
            (-450., 3.13),
            (-323., 3.13),
            (aisle, 3.02),
            (aisle, cross),
            place.foot,
        ]
    };
    let lengths: [f32; 4] = std::array::from_fn(|i| {
        (points[i + 1].0 - points[i].0).hypot((points[i + 1].1 - points[i].1) * DEPTH_UNIT)
    });
    let travelled = lengths.iter().sum::<f32>() * progress;
    let point_at = |sample: f32| {
        let mut remaining = sample;
        for (i, length) in lengths.into_iter().enumerate() {
            if remaining <= length || i == 3 {
                let a = points[i];
                let b = points[i + 1];
                let u = remaining / length.max(0.01);
                return (lerp(a.0, b.0, u), lerp(a.1, b.1, u));
            }
            remaining -= length;
        }
        unreachable!()
    };
    // Round the aisle corners and turn across a shoulder-width of travel.
    let entry = point_at(travelled - 21.);
    let centre = point_at(travelled);
    let exit = point_at(travelled + 21.);
    let position = (
        (entry.0 + 2. * centre.0 + exit.0) * 0.25,
        (entry.1 + 2. * centre.1 + exit.1) * 0.25,
    );
    let heading = (exit.0 - entry.0).atan2((exit.1 - entry.1) * DEPTH_UNIT);
    (position, heading, travelled)
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

impl Guest {
    fn at(visit: Visit, t: f32, seed: i32) -> Option<Self> {
        if t < visit.start || t > visit.end {
            return None;
        }
        let place = place(visit.seat);
        let age = t - visit.start;
        let left = visit.end - t;
        let travel = if visit.front_in { 1.86 } else { 1.12 };
        let leave = if visit.front_out { 1.83 } else { 1.08 };
        let going_out = left < leave + 0.26;
        let progress = if going_out {
            (left / leave).clamp(0., 1.)
        } else {
            (age / travel).clamp(0., 1.)
        };
        let seated =
            ease(travel - 0.04, travel + 0.30, age) * ease(leave - 0.04, leave + 0.30, left);
        let (foot, mut angle, d) = route(
            place,
            if going_out {
                visit.front_out
            } else {
                visit.front_in
            },
            seed,
            progress,
        );
        if going_out {
            angle += PI;
        }
        let target = place.facing.0.atan2(place.facing.1);
        angle += wrap(target - angle) * seated;
        let meal = ease(0.57, 0.96, seated);
        let cycle = (age * (0.98 + 0.38 * rnd(seed)) + hash(seed, 3)).fract();
        let bite = ease(0.08, 0.42, cycle) * (1. - ease(0.57, 0.93, cycle));
        // Motion across an open shutter is measured in image space. It drops
        // to zero as the guest settles on the stool.
        let points = [age / travel, left / leave];
        let (duration, front, pos) = if going_out {
            (leave, visit.front_out, points[1])
        } else {
            (travel, visit.front_in, points[0])
        };
        let endpoint = |dt: f32| {
            let (p, _, _) = route(place, front, seed, (pos + dt / duration).clamp(0., 1.));
            project(p.0, p.1, 100.)
        };
        let a = endpoint(-0.044);
        let b = endpoint(0.044);
        Some(Self {
            foot,
            angle,
            seated,
            meal,
            step: if going_out { -d } else { d } / BODY_UNIT,
            bite,
            seed,
            place,
            exposure: (b.0 - a.0, b.1 - a.1),
        })
    }
}

fn contour(p: &mut Art, points: &[Pt], tone: u32) {
    let mut curve = Vec::with_capacity(points.len() * 4);
    let n = points.len();
    for i in 0..n {
        let (a, b, c, d) = (
            points[(i + n - 1) % n],
            points[i],
            points[(i + 1) % n],
            points[(i + 2) % n],
        );
        for j in 0..4 {
            let t = j as f32 * 0.25;
            let f = |a, b, c, d| {
                b + 0.5
                    * t
                    * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)))
            };
            curve.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    p.poly(&curve, tone);
}
fn sleeve(p: &mut Art, a: Pt, b: Pt, c: Pt, r: [f32; 3], tone: u32) {
    let rim = |u: Pt, v: Pt, w: f32| {
        let dx = v.0 - u.0;
        let dy = v.1 - u.1;
        let len = dx.hypot(dy).max(0.01);
        (u.0 + w * dy / len, u.1 - w * dx / len)
    };
    contour(
        p,
        &[
            rim(a, b, r[0]),
            rim(b, c, r[1]),
            rim(c, b, -r[2]),
            (c.0, c.1 + r[2] * 0.4),
            rim(c, b, r[2]),
            rim(b, c, -r[1]),
            rim(a, b, -r[0]),
        ],
        tone,
    );
}

pub(super) struct DiningRoom {
    mask: Art,
    guests: Vec<Guest>,
}
impl DiningRoom {
    pub(super) fn new(p: &Art) -> Self {
        Self {
            mask: Art::new(p.w, p.h),
            guests: Vec::with_capacity(8),
        }
    }
    pub(super) fn update(&mut self, t: f32) {
        self.guests.clear();
        for (i, &v) in VISITS.iter().enumerate() {
            if let Some(g) = Guest::at(v, t, 113 + i as i32 * 7) {
                self.guests.push(g);
            }
        }
        self.guests.sort_by(|a, b| b.foot.1.total_cmp(&a.foot.1));
    }
    pub(super) fn paint(
        &mut self,
        p: &mut Art,
        surfaces: &mut [(f32, f32, f32)],
        daylight: Option<&super::sun::StreetLight<'_>>,
    ) {
        for &g in &self.guests {
            if (g.foot.1 < 0.) != daylight.is_some() {
                continue;
            }
            let (wx, z) = g.foot;
            let floor = project(wx, z, 0.);
            let zoom = 1. / (1. + 0.32 * z);
            let height = 0.94 + 0.12 * hash(g.seed, 5);
            let wide = 0.91 + 0.21 * hash(g.seed, 1);
            let k = BODY_UNIT * zoom;
            let (fx, fz) = g.angle.sin_cos();
            let at = |side: f32, ahead: f32, h: f32| {
                let x = wx + BODY_UNIT * (side * wide * fz + ahead * fx);
                let depth = z + BODY_UNIT * (ahead * fz - side * wide * fx) / DEPTH_UNIT;
                project(x, depth, h * BODY_UNIT)
            };
            let sit = g.seated;
            let stride = Walk::stride(g.seed);
            let cycle = g.step / stride;
            let walk = Walk::at(g.step, stride);
            let hip = lerp(walk.hip.1, 40., sit);
            let root = walk.hip.0 * (1. - sit);
            let lean = root + sit * (5. + 5.6 * g.bite);
            let shoulder = hip + 49. * height;
            let head = hip + 69. * height;
            let bounds = (
                floor.0 - 118. * zoom,
                floor.1 - 307. * zoom,
                floor.0 + 118. * zoom,
                floor.1 + 38. * zoom,
            );
            self.mask
                .area(bounds.0, bounds.1, bounds.2, bounds.3, |_, _, _| [0.; 3]);
            let near_side = if fx < 0. { -1. } else { 1. };
            for side in [-near_side, near_side] {
                let leg = walk.legs[usize::from(side < 0.)];
                let shoe = leg.shoe.seated(29. + side * 5., sit);
                let shoe_point = |across, forward, h| at(side * 9. + across, forward, h);
                let (along, h) = shoe.ankle();
                let ankle = shoe_point(0., along, h);
                shoe.paint(&mut self.mask, shoe_point, side == near_side);
                for ((f, h), radius) in shoe.contacts() {
                    let strength = 0.26 * ease(5., 0., h);
                    if strength < 0.001 {
                        continue;
                    }
                    let (cx, cy) = shoe_point(0., f, 0.);
                    let (rw, rh) = ((radius + 2.) * k, 2.4 * k);
                    let (unit, w) = (p.unit, p.w);
                    p.area(cx - rw, cy - rh, cx + rw, cy + rh, |x, y, base| {
                        let i = (y / unit) as usize * w + (x / unit) as usize;
                        let ground_z = (254. / (y - 252.) - 1.) / 0.32;
                        if (surfaces[i].2 - ground_z).abs() > 0.07 {
                            return base;
                        }
                        let r = ((x - cx) / rw).powi(2) + ((y - cy) / rh).powi(2);
                        mul(base, 1. - strength * ease(1., 0., r))
                    });
                }
                let thigh = at(side * 7., root, hip);
                let knee = at(
                    side * 9.,
                    lerp(leg.knee.0, 34., sit),
                    lerp(leg.knee.1, 39., sit),
                );
                sleeve(
                    &mut self.mask,
                    thigh,
                    knee,
                    ankle,
                    [8. * k, 6.2 * k, 4. * k],
                    0xff8800,
                );
            }
            // Shoulder width changes with view; the near edge of a side-on body
            // is the depth of the ribcage instead of the full shoulder span.
            let half = (10.5 + 6.2 * fz.abs()) * k * wide;
            let pelvis = at(0., root, hip);
            let collar = at(0., lean + 1., shoulder);
            let trunk = |(x, y): Pt, dx: f32, dy: f32| (x + dx * half, y + dy * k);
            contour(
                &mut self.mask,
                &[
                    trunk(collar, -0.32, -4.),
                    trunk(collar, -0.94, 1.),
                    trunk(collar, -1., 11.),
                    trunk(pelvis, -0.78, -11.),
                    trunk(pelvis, -0.88, 6.),
                    trunk(pelvis, 0.75, 7.),
                    trunk(pelvis, 0.91, -12.),
                    trunk(collar, 0.99, 11.),
                    trunk(collar, 0.88, 1.),
                    trunk(collar, 0.32, -4.),
                ],
                0xffce00,
            );
            let skull = at(0., lean + 3. + 3. * g.bite * sit, head - 2.4 * g.bite * sit);
            let neck = at(0., lean + 2., head - 9.);
            self.mask.stroke(neck, collar, 11. * k, 0xffaa00, 1.);
            self.mask.egg(
                skull.0,
                skull.1,
                9.6 * k,
                12.6 * k,
                (0.08 + 0.28 * sit * g.bite) * fx,
                0xff8500,
                1.,
            );
            if g.seed % 3 == 0 {
                self.mask.oval(
                    skull.0 - fx * 8.4 * k,
                    skull.1 + 3.5 * k,
                    4.4 * k,
                    4. * k,
                    0xff7900,
                );
            }
            let mouth = at(
                0.,
                lean + 11. + 3. * g.bite * sit,
                head - 5.3 - 2.4 * g.bite * sit,
            );
            for side in [-1., 1.] {
                let a = at(side * 13., lean, shoulder - 1.);
                let gait_swing = side * (TAU * cycle).cos();
                let elbow = at(
                    side * 15.,
                    lerp(8. * gait_swing, 11., sit) + lean,
                    shoulder - lerp(28., 22., sit),
                );
                let hanging = at(side * 13., 15. * gait_swing + 5., shoulder - 51.);
                let (bx, bz) = g.place.rim;
                let bowl = project(bx, bz, 145.);
                let lift = if side > 0. { g.bite } else { 0.05 };
                let hand = (
                    lerp(bowl.0 + side * 8. * k, mouth.0 + side * 3.8 * k, lift),
                    lerp(bowl.1 - 2. * k, mouth.1 + 6. * k, lift),
                );
                let wrist = (lerp(hanging.0, hand.0, sit), lerp(hanging.1, hand.1, sit));
                sleeve(
                    &mut self.mask,
                    a,
                    elbow,
                    wrist,
                    [6. * k, 4.4 * k, 2.9 * k],
                    if side > 0. { 0xffad00 } else { 0xff9b00 },
                );
                if side > 0. && g.meal > 0.8 {
                    let tip = (lerp(bowl.0, mouth.0, lift), lerp(bowl.1, mouth.1, lift));
                    self.mask.stroke(
                        (
                            wrist.0 + (wrist.0 - tip.0) * 0.8,
                            wrist.1 + (wrist.1 - tip.1) * 0.8,
                        ),
                        tip,
                        (1.4 * k).max(1.),
                        0xffffff,
                        1.,
                    );
                }
            }
            let w = p.w;
            let unit = p.unit;
            let coat = mix([0.33; 3], mul(super::coat(g.seed), 0.73), ease(0., 0.18, z));
            let moving = g.exposure.0.hypot(g.exposure.1) > unit * 1.5;
            p.area(bounds.0, bounds.1, bounds.2, bounds.3, |x, y, base| {
                let i = (y / unit) as usize * w + (x / unit) as usize;
                let body_z = if y > floor.1 - 27. * k {
                    let ground_z = (254. / (y - 252.) - 1.) / 0.32;
                    z.min(ground_z).max(z - 0.22)
                } else {
                    z
                };
                if body_z > surfaces[i].2 + 0.012 {
                    return base;
                }
                let material = if moving {
                    let mut sum = [0.; 3];
                    for tap in 0..9 {
                        let dt = (tap as f32 + 0.5) / 9. - 0.5;
                        let s = self.mask.at(x + dt * g.exposure.0, y + dt * g.exposure.1);
                        sum[0] += s[0] / 9.;
                        sum[1] += s[1] / 9.;
                    }
                    sum
                } else {
                    self.mask.px[i]
                };
                let coverage = material[0];
                if coverage < 0.002 {
                    return base;
                }
                let world_x = 510. + (x - 510.) * (1. + 0.32 * body_z);
                let world_y = 252. + (y - 252.) * (1. + 0.32 * body_z);
                if coverage > 0.5 {
                    surfaces[i] = (world_x, world_y, body_z);
                }
                let turn = ((x - collar.0) / half).clamp(-1., 1.);
                let rounding = 1. - 0.16 * turn * turn;
                let fiber =
                    0.985 + 0.05 * noise((x - collar.0) * 0.22 / k, (y - collar.1) * 0.14 / k);
                let albedo = mul(
                    coat,
                    rounding * fiber * (0.49 + 0.66 * material[1] / coverage),
                );
                let ink = daylight.map_or(albedo, |l| {
                    l.on_clothing(
                        albedo,
                        world_x,
                        world_y,
                        z,
                        turn,
                        ((floor.1 - y) / (165. * k)).clamp(0., 1.),
                    )
                });
                mix(base, ink, coverage)
            });
            // Bowl anchored on the table in front of this seat. Rear tables
            // and their dishes are hidden by closer furniture and guests.
            if g.meal > 0.001 {
                let (bx, by) = project(g.place.rim.0, g.place.rim.1, 144.);
                let r = 20. / (1. + g.place.rim.1 * 0.32);
                p.area(bx - r, by - 0.19 * r, bx + r, by + 0.60 * r, |x, y, b| {
                    let i = (y / unit) as usize * w + (x / unit) as usize;
                    if surfaces[i].2 < g.place.table_z - 0.08 {
                        return b;
                    }
                    let u = (x - bx) / r;
                    let v = (y - by) / r;
                    let width = (1. - 0.79 * v.max(0.)).max(0.);
                    let cover = ease(width + 0.05, width - 0.05, u.abs()) * ease(0.59, 0.48, v);
                    let rim = (u * u + (v / 0.18).powi(2)).sqrt();
                    if v < 0. && rim > 1. {
                        return b;
                    }
                    let glaze = if rim < 0.82 {
                        c(0x917452)
                    } else {
                        grad(0xd6ceab, 0x9b9988, v.max(0.))
                    };
                    mix(b, glaze, g.meal * cover)
                })
            }
        }
    }
}
