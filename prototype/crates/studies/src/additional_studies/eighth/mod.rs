//! Timed ink studies on a 1020 by 600 film plane. Each frame is seekable.
use super::ink::*;
use crate::scene::{Material, Sample};
mod blood;
mod books;
mod ghost;
mod hope;
mod nap;
mod river;
mod soup;
mod tourist;
pub(super) use tourist::Walk;
mod urban;
mod washing;

type Draw = fn(&mut Art, &Art, f32);

enum Layers {
    Shop(tourist::Sun),
    Diary(river::Ink),
    Paint(Draw),
}

pub(in crate::scene) fn duration(kind: u8) -> f32 {
    [19.2, 13., 15., 15., 14., 14., 13., 15., 18., 16.][(kind - 48) as usize]
}
pub(in crate::scene) struct Artwork {
    base: Art,
    frame: Art,
    layers: Layers,
    end: f32,
}
impl Artwork {
    pub(in crate::scene) fn new(kind: u8, w: usize, h: usize) -> Self {
        let mut base = Art::new(w, h);
        let mut paint = |setup: fn(&mut Art), draw: Draw| {
            setup(&mut base);
            Layers::Paint(draw)
        };
        let layers = match kind {
            48 => Layers::Shop(tourist::shop(&mut base)),
            49 => Layers::Diary(river::paper(&mut base)),
            50 => paint(ghost::savanna, ghost::mirror),
            51 => paint(nap::room, nap::sleep),
            52 => paint(urban::street, urban::cross),
            53 => paint(soup::stock, soup::boil),
            54 => paint(books::doorway, books::invite),
            55 => paint(hope::day, hope::dusk),
            56 => paint(washing::window, washing::water),
            57 => paint(blood::court, blood::sew),
            _ => unreachable!(),
        };
        Self {
            frame: base.clone(),
            base,
            layers,
            end: duration(kind),
        }
    }
    pub(in crate::scene) fn update(&mut self, time: f32) {
        self.frame.px.copy_from_slice(&self.base.px);
        let t = time.clamp(0., self.end);
        match &mut self.layers {
            Layers::Shop(sun) => sun.open(&mut self.frame, t),
            Layers::Diary(ink) => ink.flow(&mut self.frame, t),
            Layers::Paint(draw) => draw(&mut self.frame, &self.base, t),
        }
    }
    pub(in crate::scene) fn sample(&self, x: usize, y: usize) -> Sample {
        Sample::new(self.frame.px[y * self.frame.w + x], Material::Solid)
    }
}
fn grain(p: &mut Art, strength: f32) {
    p.all(|x, y, b| {
        mul(
            b,
            1.04 + strength * (hash(x as i32, y as i32) - 0.5)
                - 0.14 * ((x - 510.) / 510.).powi(2)
                - 0.08 * ((y - 300.) / 300.).powi(2),
        )
    })
}
fn path(p: &mut Art, pts: &[Pt], w: f32, col: u32, opacity: f32) {
    for seg in pts.windows(2) {
        p.stroke(seg[0], seg[1], w, col, opacity)
    }
}
fn leaf(p: &mut Art, root: Pt, len: f32, w: f32, a: f32, light: u32, dark: u32) {
    let (u, v) = root;
    let normal = a + PI * 0.5;
    let centre = |t: f32| {
        let (x, y) = rot(u, v, t * len, a);
        rot(x, y, w * 0.24 * (t * PI).sin(), normal)
    };
    for (sign, color) in [(-1., light), (1., dark)] {
        let mut edge = [(0., 0.); 18];
        for i in 0..=8 {
            let t = i as f32 / 8.;
            let (x, y) = centre(t);
            edge[i] = rot(
                x,
                y,
                sign * w * (t * PI).sin().max(0.).powf(0.79) * (1.12 - t * 0.43),
                normal,
            );
            edge[17 - i] = (x, y);
        }
        p.poly(&edge, color);
        for j in 1..=4 {
            let t = j as f32 / 6.;
            let (x, y) = centre(t + 0.135);
            p.stroke(
                centre(t),
                rot(x, y, sign * w * 0.72 * (t * PI).sin(), normal),
                1.,
                0xd0d88d,
                0.27,
            )
        }
    }
    path(
        p,
        &[root, centre(0.36), centre(0.64), centre(0.91)],
        1.25,
        0xe4db77,
        0.45,
    );
}
fn haze(p: &mut Art, x: f32, y: f32, t: f32, h: f32, amount: f32) {
    for i in 0..5 {
        let k = i as f32;
        for j in 0..30 {
            let q = (j as f32 / 30. + t * 0.28 + k * 0.137).fract();
            let u = x
                + 9. * (k - 2.)
                + (5. + q * 14.) * (q * 7. - t * 1.6 + k * 0.6).sin()
                + q * q * 45.;
            let v = y - q * h;
            p.glow(
                u,
                v,
                8. + q * 26.,
                12. + q * 23.,
                0xfffbef,
                amount * 0.113 * ease(1., 0.34, q) * ease(0., 0.09, q),
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eighth_is_seekable() {
        for k in 48..=57 {
            let mut a = Artwork::new(k, 306, 180);
            let mut last = vec![];
            for t in [0., 1.8, 4.7, 7.3, 10., duration(k)] {
                a.update(t);
                assert!(
                    a.frame.px.iter().flatten().all(|v| v.is_finite()),
                    "nonfinite {k} {t}"
                );
                assert!(a.frame.px != last, "still {k} {t}");
                last = a.frame.px.clone()
            }
            a.update(3.);
            a.update(duration(k));
            assert!(a.frame.px == last, "seek {k}");
        }
    }
}
