//! A level perspective camera. Coordinates are in metres, with Y up.
//! Static geometry is resolved once. The depth test also cuts out the moving surfaces.
use super::ink::*;
pub type V = (f32, f32, f32);
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: f32,
    pub horizon: f32,
    pub f: f32,
    s: f32,
    c: f32,
}
impl Camera {
    pub fn new(eye: f32, horizon: f32, f: f32, yaw: f32) -> Self {
        Self {
            eye,
            horizon,
            f,
            s: yaw.sin(),
            c: yaw.cos(),
        }
    }
    pub fn project(self, (x, y, z): V) -> V {
        let d = 1. / (z * self.c + x * self.s);
        (
            510. + self.f * (x * self.c - z * self.s) * d,
            self.horizon + self.f * (self.eye - y) * d,
            d,
        )
    }
    pub fn ray(self, x: f32, y: f32) -> V {
        let u = (x - 510.) / self.f;
        (
            self.s + u * self.c,
            (self.horizon - y) / self.f,
            self.c - u * self.s,
        )
    }
}
pub struct Set<'a> {
    pub p: &'a mut Art,
    pub depth: Vec<f32>,
    pub cam: Camera,
}
impl<'a> Set<'a> {
    pub fn new(p: &'a mut Art, cam: Camera) -> Self {
        let depth = vec![0.; p.px.len()];
        Self { p, cam, depth }
    }
    pub fn face(&mut self, pts: [V; 4], col: Color) {
        let [a, b, c, d] = pts.map(|pt| self.cam.project(pt));
        self.tri(a, b, c, col);
        self.tri(a, c, d, col)
    }
    pub fn tri(&mut self, a: V, b: V, d: V, col: Color) {
        self.shade(a, b, d, |_, _| col)
    }
    pub fn shade(&mut self, a: V, b: V, d: V, ink: impl Fn(f32, f32) -> Color) {
        if a.2 <= 0. || b.2 <= 0. || d.2 <= 0. {
            return;
        }
        let s = self.p.unit;
        let left = (a.0.min(b.0).min(d.0) / s) as usize;
        let right = ((a.0.max(b.0).max(d.0) / s + 1.) as usize).min(self.p.w);
        let top = (a.1.min(b.1).min(d.1) / s) as usize;
        let bottom = ((a.1.max(b.1).max(d.1) / s + 1.) as usize).min(self.p.h);
        let (bx, by) = (b.0 - a.0, b.1 - a.1);
        let (dx, dy) = (d.0 - a.0, d.1 - a.1);
        let det = bx * dy - by * dx;
        if det.abs() < 0.00001 || left >= right {
            return;
        }
        for j in top..bottom {
            let y = (j as f32 + 0.5) * s - a.1;
            for i in left..right {
                let x = (i as f32 + 0.5) * s - a.0;
                let u = (x * dy - y * dx) / det;
                let v = (bx * y - by * x) / det;
                if u.min(v) < -0.00001 || u + v > 1.00001 {
                    continue;
                }
                let z = a.2 + u * (b.2 - a.2) + v * (d.2 - a.2);
                let k = j * self.p.w + i;
                if z >= self.depth[k] {
                    self.p.px[k] = ink(u, v);
                    self.depth[k] = z
                }
            }
        }
    }
    // The origin of a box is its lower, left, near corner.
    pub fn block(&mut self, (x, y, z): V, (w, h, d): V, col: u32) {
        let b = c(col);
        let (r, t, f) = (x + w, y + h, z + d);
        self.face([(x, y, z), (r, y, z), (r, t, z), (x, t, z)], mul(b, 0.85));
        let a = if x > 0. { x } else { r };
        self.face(
            [(a, y, z), (a, y, f), (a, t, f), (a, t, z)],
            mul(b, if x > 0. { 0.72 } else { 0.96 }),
        );
        let a = if y > self.cam.eye { y } else { t };
        self.face(
            [(x, a, z), (r, a, z), (r, a, f), (x, a, f)],
            mul(b, if y > self.cam.eye { 0.66 } else { 1.12 }),
        );
    }
    pub fn rod(&mut self, a: V, b: V, width: f32, col: u32) {
        let (x, y, z) = self.cam.project(a);
        let (u, v, w) = self.cam.project(b);
        if z.min(w) <= 0. {
            return;
        }
        let scale = 0.5 * width * self.cam.f / ((x - u).hypot(y - v)).max(0.0001);
        let (dx, dy) = ((v - y) * scale, (x - u) * scale);
        let l = (x - dx * z, y - dy * z, z);
        let r = (x + dx * z, y + dy * z, z);
        let m = (u + dx * w, v + dy * w, w);
        let n = (u - dx * w, v - dy * w, w);
        self.tri(l, r, m, c(col));
        self.tri(l, m, n, c(col));
    }
    pub fn lathe(&mut self, (x, y, z): V, r: f32, s: f32, h: f32, col: u32) {
        let count = if r.max(s) > 0.1 { 32 } else { 16 };
        let center = self
            .cam
            .project((x, if y > self.cam.eye { y } else { y + h }, z));
        let point = |i: i32, r: f32, y: f32| {
            let a = TAU * i as f32 / count as f32;
            (x + r * a.cos(), y, z + r * a.sin())
        };
        for i in 0..count {
            let a = point(i, r, y);
            let b = point(i + 1, r, y);
            let d = point(i, s, y + h);
            let e = point(i + 1, s, y + h);
            let k = (i as f32 + 0.5) * TAU / count as f32;
            self.face(
                [a, b, e, d],
                mul(
                    c(col),
                    0.78 - 0.21 * (k + 0.3).cos() + 0.07 * (k * 2.).sin(),
                ),
            );
            let (bottom, top) = if y > self.cam.eye { (a, b) } else { (d, e) };
            self.tri(
                center,
                self.cam.project(bottom),
                self.cam.project(top),
                mul(c(col), if y > self.cam.eye { 0.72 } else { 1.1 }),
            );
        }
    }
    pub fn ground(&mut self, edge: f32, back: f32, shade: impl Fn(f32, f32) -> Color) {
        let cam = self.cam;
        let mut index = 0;
        self.p.all(|x, y, b| {
            let (u, v, t) = cam.ray(x, y);
            let i = index;
            index += 1;
            if v >= -0.00001 {
                return b;
            }
            let d = -cam.eye / v;
            if u * d > edge && t * d < back {
                self.depth[i] = 1. / d
            }
            shade(u * d, t * d)
        })
    }
    pub fn finish(&self, p: &mut Art) {
        let w = self.p.w;
        for j in 0..p.h {
            for i in 0..p.w {
                let k = 2 * (j * w + i);
                let b = mix(
                    mix(self.p.px[k], self.p.px[k + 1], 0.5),
                    mix(self.p.px[k + w], self.p.px[k + w + 1], 0.5),
                    0.5,
                );
                let u = i as f32 / p.w as f32 - 0.5;
                let v = j as f32 / p.h as f32 - 0.5;
                p.px[j * p.w + i] = mul(
                    b,
                    1.04 - 0.33 * (u * u + v * v) + 0.048 * (hash(i as i32, j as i32) - 0.5),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wall_and_floor_use_the_same_rays() {
        for cam in [
            Camera::new(1.13, 218., 790., -0.734),
            Camera::new(1.39, 225., 660., -0.215),
        ] {
            for a in [(-2.36, 0.42, 1.27), (-1.11, 0., 3.12), (0.25, 0.765, 4.6)] {
                let (x, y, w) = cam.project(a);
                let r = cam.ray(x, y);
                assert!((r.0 / w - a.0).abs() < 0.0001);
                assert!((cam.eye + r.1 / w - a.1).abs() < 0.0001);
                assert!((r.2 / w - a.2).abs() < 0.0001);
            }
        }
    }
    #[test]
    fn farther_surface_cannot_cover_furniture() {
        let mut art = Art::new(102, 60);
        let mut s = Set::new(&mut art, Camera::new(1., 300., 660., 0.));
        s.block((-0.5, 0.8, 2.), (1., 0.4, 0.15), 0xff0000);
        s.block((-2., 0., 5.), (4., 2., 0.15), 0x0000ff);
        assert_eq!(s.p.px[30 * 102 + 51], [0.85, 0., 0.]);
    }
}
