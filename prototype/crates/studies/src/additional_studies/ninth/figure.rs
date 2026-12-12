//! Small drawing frames for posing details relative to a joint. Local +y
//! follows the limb, so a cuff, a fold, and its contact shadow turn together.
use super::*;

pub(super) fn delta(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}
pub(super) fn len(d: Pt) -> f32 {
    d.0.hypot(d.1)
}
pub(super) fn shift(a: Pt, x: f32, y: f32) -> Pt {
    (a.0 + x, a.1 + y)
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub o: Pt,
    pub x: Pt,
    pub y: Pt,
}
impl Frame {
    pub fn new(o: Pt, s: f32, r: f32) -> Self {
        Self::rotated(o, s, s, r)
    }
    pub fn rotated(o: Pt, sx: f32, sy: f32, r: f32) -> Self {
        let (sin, cos) = r.sin_cos();
        Self {
            o,
            x: (sx * cos, sx * sin),
            y: (-sy * sin, sy * cos),
        }
    }
    pub fn to(start: Pt, end: Pt, w: f32) -> Self {
        let d = delta(end, start);
        let k = w / len(d).max(0.001);
        Self {
            o: start,
            x: (d.1 * k, -d.0 * k),
            y: d,
        }
    }
    pub fn at(self, u: f32, v: f32) -> Pt {
        (
            self.o.0 + u * self.x.0 + v * self.y.0,
            self.o.1 + u * self.x.1 + v * self.y.1,
        )
    }
    pub fn poly(self, p: &mut Art, pts: &[Pt], col: u32) {
        self.veil(p, pts, col, 1.)
    }
    pub fn veil(self, p: &mut Art, pts: &[Pt], col: u32, k: f32) {
        let mut out = [(0., 0.); 64];
        for (&(x, y), d) in pts.iter().zip(&mut out) {
            *d = self.at(x, y)
        }
        p.veil(&out[..pts.len()], col, k);
    }
    pub fn line(self, p: &mut Art, a: Pt, b: Pt, width: f32, col: u32, alpha: f32) {
        p.stroke(
            self.at(a.0, a.1),
            self.at(b.0, b.1),
            width * len(self.x),
            col,
            alpha,
        );
    }
    pub fn curve(self, p: &mut Art, a: Pt, b: Pt, d: Pt, w: f32, col: u32) {
        p.curve(
            self.at(a.0, a.1),
            self.at(b.0, b.1),
            self.at(d.0, d.1),
            w * len(self.x),
            col,
        )
    }
    pub fn spot(self, p: &mut Art, u: f32, v: f32, rx: f32, ry: f32, col: u32, k: f32) {
        let (x, y) = self.at(u, v);
        p.egg(
            x,
            y,
            rx * len(self.x),
            ry * len(self.y),
            self.x.1.atan2(self.x.0),
            col,
            k,
        )
    }
    pub fn shape(self, p: &mut Art, pts: &[Pt], col: u32) {
        self.wash(p, pts, col, 1.)
    }
    pub fn wash(self, p: &mut Art, pts: &[Pt], col: u32, k: f32) {
        // Closed cubic contours, cut corner handles short at unevenly spaced knots.
        let mut v = [(0., 0.); 192];
        let n = pts.len();
        for i in 0..n {
            let a = pts[(i + n - 1) % n];
            let b = pts[i];
            let c = pts[(i + 1) % n];
            let d = pts[(i + 2) % n];
            let r = len(delta(c, b));
            let h = point(
                b,
                shift(b, c.0 - a.0, c.1 - a.1),
                0.32 * r / (r + len(delta(b, a))).max(0.001),
            );
            let j = point(
                c,
                shift(c, b.0 - d.0, b.1 - d.1),
                0.32 * r / (r + len(delta(d, c))).max(0.001),
            );
            for u in 0..5 {
                let t = u as f32 * 0.2;
                let q = point(quad(b, h, j, t), quad(h, j, c, t), t);
                v[5 * i + u] = self.at(q.0, q.1);
            }
        }
        p.veil(&v[..5 * n], col, k)
    }
}

// Elbow in the plane of a gesture. The two endpoints are attachments, not
// independently interpolated screen marks. Return the asked-for bend side.
pub(super) fn elbow(a: Pt, b: Pt, upper: f32, lower: f32, side: f32) -> Pt {
    let d = delta(b, a);
    let span = len(d).max(0.001);
    let u = ((span * span + upper * upper - lower * lower) / (2. * span)).clamp(0., upper);
    let v = side * (upper * upper - u * u).max(0.).sqrt();
    (
        a.0 + (u * d.0 - v * d.1) / span,
        a.1 + (u * d.1 + v * d.0) / span,
    )
}

fn greeting_pose(f: Frame, rise: f32, wave: f32) -> (Pt, Pt, Pt, f32) {
    // Resolve both links in shoulder space. Depth increases as the
    // forearm points at the viewer. The hand follows that same axis.
    let sy = 1.6 - 1.5 * rise;
    let shoulder = f.at(-17.8, sy);
    let out = -3.65 - 11.8 * rise;
    let depth = 3.4 + 11.75 * rise;
    let down = (27.9_f32.powi(2) - out * out - depth * depth).sqrt();
    let elbow = f.at(-17.8 + out, sy + down);
    let theta = rise * PI;
    let yaw = -0.36 * theta.sin() - 0.104 * rise + 0.148 * wave;
    let dx = 24.6 * yaw.sin();
    let dy = 24.6 * theta.cos() * yaw.cos();
    (
        shoulder,
        elbow,
        shift(elbow, f.x.0 * dx, f.y.1 * dy),
        dx.atan2(-dy),
    )
}

// At this distance the motion of the outside contour carries the gesture.
// Keep the head, clothing and nearer hand a single continuous value.
pub(super) fn greeting(p: &mut Art, f: Frame, rise: f32, wave: f32, turn: f32) {
    let dye = 0x221624;
    let hair = 0x1e1520;
    let s = f.y.1;
    let (a, b, c, angle) = greeting_pose(f, rise, wave);
    let cant = -0.22 + 0.12 * turn;
    let head = Frame::rotated(
        f.at(-3.2 + 3.1 * turn, -14.5 + cant * 5.),
        f.x.0,
        s,
        cant * f.x.0.signum(),
    );
    f.shape(
        p,
        &[
            (-6., -10.),
            (4.4, -12.),
            (6.6, -4.9),
            (17., 0.2),
            (21.2, 8.),
            (24., 36.),
            (22., 55.),
            (-18., 58.),
            (-16.5, 26.),
            (-20., 8.),
            (-18.5, -1.),
            (-7.3, -4.7),
        ],
        dye,
    );
    let profile = 1. - turn;
    head.shape(
        p,
        &[
            (-9., -4.),
            (-6., -9.),
            (-1., -11.),
            (5.5, -9.6),
            (9., -5.),
            (9.4, 1.),
            (6., 7.),
            (0.5, 10.),
            (-4., 9.2),
            (-7., 6.6),
            (-7.4, 3.8),
            (-8.1 - 2. * profile, 2.4),
            (-8.4, -1.7),
        ],
        hair,
    );
    head.shape(
        p,
        &[
            (-9., -2.),
            (-8.9, -6.8),
            (-4., -10.9),
            (3., -11.9),
            (9., -8.6),
            (10., -2.),
            (11., 6.),
            (13., 12.),
            (5., 10.8),
            (0.2, 8.),
        ],
        hair,
    );
    head.spot(p, 8.8, -7.2, 5.25, 4.85, hair, 1.);
    let width = 5.8;
    for (u, v, r1, r2) in [(a, b, width, 4.9), (b, c, 4.94, 3.13)] {
        let seg = Frame::to(u, v, s);
        seg.shape(
            p,
            &[
                (-r1, -0.08),
                (r1, -0.08),
                (r1 * 0.94, 0.34),
                (r2, 0.96),
                (0., 1.08),
                (-r2, 0.96),
                (-r1 * 0.95, 0.37),
            ],
            dye,
        );
        p.oval(u.0, u.1, r1 * s, r1 * s, dye)
    }
    let k = f.x.0.signum();
    let palm = Frame::rotated(
        c,
        s * k,
        s * (len(delta(c, b)) / (24.6 * s)).max(0.51),
        k * (angle + wave * 0.18),
    );
    palm.shape(
        p,
        &[
            (-2.77, 2.),
            (-3.91, -4.),
            (-3.98, -8.6),
            (-3.48, -13.7),
            (-1.72, -15.86),
            (0.26, -16.07),
            (2.64, -14.),
            (3.2, -7.8),
            (5.7, -10.),
            (6.3, -8.4),
            (4.38, -4.16),
            (2.56, 0.9),
        ],
        dye,
    );
    // Warm light comes from the same lamp that illuminates the curtains.
    let edge = 0xdc813b;
    head.line(p, (2.8, -11.6), (6.1, -10.), 0.54, edge, 0.57);
    palm.line(p, (0.2, -15.7), (2.4, -13.8), 0.64, edge, 0.69)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_wave_keeps_the_upper_arm_and_forearm_within_reach_on_both_sides() {
        for sign in [-1., 1.] {
            let f = Frame::rotated((0., 0.), sign, 1., 0.);
            for k in 0..=100 {
                let rise = k as f32 * 0.01;
                for wave in [-rise, rise] {
                    let (a, b, d, angle) = greeting_pose(f, rise, wave);
                    let depth = 3.4 + 11.75 * rise;
                    assert!((len(delta(a, b)).hypot(depth) - 27.9).abs() < 0.001);
                    assert!(len(delta(b, d)) <= 24.61);
                    let dir = delta(d, b);
                    assert!(
                        (dir.0 * sign * angle.sin() - dir.1 * angle.cos() - len(dir)).abs() < 0.001
                    );
                }
            }
        }
    }
}
