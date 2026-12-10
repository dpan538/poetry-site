pub(super) use crate::scene::{Color, hash, mix, smooth as ease, tint as c};
pub(super) use std::f32::consts::{PI, TAU};
pub(super) type Pt = (f32, f32);
pub(super) fn grad(a: u32, b: u32, k: f32) -> Color {
    mix(c(a), c(b), k)
}
pub(super) fn mul(a: Color, s: f32) -> Color {
    a.map(|v| (v * s).clamp(0., 1.))
}
pub(super) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub(super) fn rnd(i: i32) -> f32 {
    hash(i, 2351)
}
pub(super) fn rot(x: f32, y: f32, r: f32, a: f32) -> Pt {
    (x + r * a.cos(), y + r * a.sin())
}
pub(super) fn noise(x: f32, y: f32) -> f32 {
    let i = x.floor() as i32;
    let j = y.floor() as i32;
    let u = ease(0., 1., x - i as f32);
    let v = ease(0., 1., y - j as f32);
    lerp(
        lerp(hash(i, j), hash(i + 1, j), u),
        lerp(hash(i, j + 1), hash(i + 1, j + 1), u),
        v,
    )
}
#[derive(Clone)]
pub(super) struct Art {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color>,
    pub unit: f32,
}
impl Art {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            unit: 1020. / w as f32,
            px: vec![[0.; 3]; w * h],
        }
    }
    #[inline(always)]
    pub fn at(&self, x: f32, y: f32) -> Color {
        let u = (x / self.unit - 0.5).clamp(0., self.w as f32 - 1.001);
        let v = (y / self.unit - 0.5).clamp(0., self.h as f32 - 1.001);
        let i = u as usize + v as usize * self.w;
        mix(
            mix(self.px[i], self.px[i + 1], u.fract()),
            mix(self.px[i + self.w], self.px[i + self.w + 1], u.fract()),
            v.fract(),
        )
    }
    pub fn area(
        &mut self,
        l: f32,
        t: f32,
        r: f32,
        b: f32,
        mut f: impl FnMut(f32, f32, Color) -> Color,
    ) {
        let s = self.unit;
        let x0 = (l / s) as usize;
        let x1 = ((r / s).ceil() as usize).min(self.w);
        for j in (t / s) as usize..((b / s).ceil() as usize).min(self.h) {
            let y = (j as f32 + 0.5) * s;
            for i in x0..x1 {
                let pix = &mut self.px[j * self.w + i];
                *pix = f((i as f32 + 0.5) * s, y, *pix)
            }
        }
    }
    pub fn all(&mut self, f: impl FnMut(f32, f32, Color) -> Color) {
        self.area(0., 0., 1020., 600., f)
    }
    pub fn boxa(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32, a: f32) {
        let s = self.unit;
        let ink = c(col);
        self.area(x, y, x + w, y + h, |u, v, b| {
            let dx = (u + s * 0.5).min(x + w) - (u - s * 0.5).max(x);
            let dy = (v + s * 0.5).min(y + h) - (v - s * 0.5).max(y);
            mix(b, ink, dx.max(0.) * dy.max(0.) * a / (s * s))
        })
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32) {
        self.boxa(x, y, w, h, col, 1.)
    }
    pub fn fade(&mut self, x: f32, y: f32, w: f32, h: f32, top: u32, bot: u32) {
        self.area(x, y, x + w, y + h, |_, v, _| grad(top, bot, (v - y) / h))
    }
    pub fn oval(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32) {
        self.egg(x, y, w, h, 0., col, 1.)
    }
    pub fn egg(&mut self, x: f32, y: f32, w: f32, h: f32, a: f32, col: u32, alpha: f32) {
        if w <= 0. || h <= 0. || alpha <= 0. {
            return;
        }
        let (s, k) = a.sin_cos();
        let rx = (w * k).abs() + (h * s).abs() + 1.;
        let ry = (h * k).abs() + (w * s).abs() + 1.;
        let aa = w.min(h) / self.unit;
        let ink = c(col);
        self.area(x - rx, y - ry, x + rx, y + ry, |u, v, b| {
            let dx = u - x;
            let dy = v - y;
            let d = (((dx * k + dy * s) / w).powi(2) + ((dy * k - dx * s) / h).powi(2)).sqrt();
            mix(b, ink, alpha * (0.5 + (1. - d) * aa).clamp(0., 1.))
        })
    }
    pub fn glow(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32, a: f32) {
        let ink = c(col);
        self.area(x - w, y - h, x + w, y + h, |u, v, b| {
            let m = (1. - ((u - x) / w).powi(2) - ((v - y) / h).powi(2)).max(0.);
            mix(b, ink, m * m * a)
        })
    }
    pub fn line(&mut self, a: Pt, b: Pt, w: f32, col: u32) {
        self.stroke(a, b, w, col, 1.)
    }
    pub fn stroke(&mut self, (x, y): Pt, (u, v): Pt, w: f32, col: u32, alpha: f32) {
        let (dx, dy) = (u - x, v - y);
        let inv = 1. / (dx * dx + dy * dy).max(0.001);
        let r = w * 0.5;
        let m = r + self.unit;
        let ink = c(col);
        let aa = 1. / self.unit;
        self.area(
            x.min(u) - m,
            y.min(v) - m,
            x.max(u) + m,
            y.max(v) + m,
            |i, j, b| {
                let (i, j) = (i - x, j - y);
                let t = ((i * dx + j * dy) * inv).clamp(0., 1.);
                let d = ((i - t * dx).powi(2) + (j - t * dy).powi(2)).sqrt();
                mix(b, ink, alpha * (0.5 + (r - d) * aa).clamp(0., 1.))
            },
        )
    }
    pub fn arc(&mut self, x: f32, y: f32, w: f32, h: f32, a: f32, b: f32, d: f32, col: u32) {
        let n = (((b - a).abs() * w.max(h) * 0.28) as usize).clamp(5, 100);
        let mut last = (x + w * a.cos(), y + h * a.sin());
        for j in 1..=n {
            let t = lerp(a, b, j as f32 / n as f32);
            let next = (x + w * t.cos(), y + h * t.sin());
            self.line(last, next, d, col);
            last = next
        }
    }
    pub fn curve(&mut self, a: Pt, b: Pt, d: Pt, w: f32, col: u32) {
        let mut last = a;
        for j in 1..=18 {
            let u = j as f32 / 18.;
            let v = 1. - u;
            let next = (
                v * v * a.0 + 2. * u * v * b.0 + u * u * d.0,
                v * v * a.1 + 2. * u * v * b.1 + u * u * d.1,
            );
            self.line(last, next, w, col);
            last = next
        }
    }
    pub fn poly(&mut self, pts: &[Pt], col: u32) {
        self.veil(pts, col, 1.)
    }
    // Scan-convert each horizontal span with fractional coverage at the edges.
    pub fn veil(&mut self, pts: &[Pt], col: u32, alpha: f32) {
        let ink = c(col);
        let s = self.unit;
        let (min, max) = pts
            .iter()
            .fold((600_f32, 0_f32), |(l, h), &(_, y)| (l.min(y), h.max(y)));
        let mut xs = [0f32; 64];
        for row in (min / s) as usize..((max / s).ceil() as usize).min(self.h) {
            let y = (row as f32 + 0.5) * s;
            let mut n = 0;
            let mut a = *pts.last().unwrap();
            for &b in pts {
                if (a.1 > y) != (b.1 > y) {
                    xs[n] = (a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1)) / s;
                    n += 1
                }
                a = b
            }
            xs[..n].sort_unstable_by(f32::total_cmp);
            for span in xs[..n].chunks_exact(2) {
                for j in span[0] as usize..(span[1].ceil() as usize).min(self.w) {
                    let hit = span[1].min(j as f32 + 1.) - span[0].max(j as f32);
                    let v = &mut self.px[row * self.w + j];
                    *v = mix(*v, ink, alpha * hit)
                }
            }
        }
    }
    pub fn text(&mut self, x: f32, y: f32, label: &str, size: f32, col: u32) {
        for (i, k) in label.bytes().enumerate() {
            let bits = letter(k);
            for j in 0..15 {
                if bits & (1 << (14 - j)) != 0 {
                    self.rect(
                        x + (4 * i + j % 3) as f32 * size,
                        y + (j / 3) as f32 * size,
                        size,
                        size,
                        col,
                    )
                }
            }
        }
    }
}

pub(super) const fn letter(k: u8) -> u16 {
    match k {
        b'A' => 0o25755,
        b'B' => 0o65656,
        b'C' => 0o34443,
        b'D' => 0o65556,
        b'E' => 0o74647,
        b'F' => 0o74644,
        b'G' => 0o34553,
        b'H' => 0o55755,
        b'I' => 0o72227,
        b'J' => 0o11152,
        b'K' => 0o55655,
        b'L' => 0o44447,
        b'M' => 0o57755,
        b'N' => 0o57555,
        b'O' | b'0' => 0o75557,
        b'P' => 0o75644,
        b'Q' => 0o75573,
        b'R' => 0o75655,
        b'S' => 0o74316,
        b'T' => 0o72222,
        b'U' => 0o55557,
        b'V' => 0o55552,
        b'W' => 0o55775,
        b'X' => 0o55255,
        b'Y' => 0o55222,
        b'Z' => 0o71247,
        b'1' => 0o26227,
        b'2' => 0o71747,
        b'3' => 0o71717,
        b'4' => 0o55711,
        b'5' => 0o74717,
        b'6' => 0o34757,
        b'7' => 0o71122,
        b'8' => 0o75757,
        b'9' => 0o75716,
        b'.' => 0o00002,
        b'-' => 0o00700,
        b':' => 0o02020,
        _ => 0,
    }
}
