use super::*;
pub(super) fn bedroom(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x282644, 0x686176);
    p.fade(492., 0., 528., 358., 0x0a1535, 0x557a90);
    town(p, 345., 1.85, 82, true);
    town(p, 367., 1.1, 571, true);
    for i in 0..125 {
        let x = 500. + rnd(i) * 520.;
        let y = 251. + rnd(i + 71) * 108.;
        let r = 1. + rnd(i + 8).powi(3) * 6.;
        let color = [0xf9a44e, 0x90dafa, 0xff7253, 0xd7e3e4][i as usize % 4];
        p.glow(x, y, r * 3., r * 3., color, 0.27);
        p.egg(x, y, r, r, 0., color, 0.63);
    }
    soften(p, 2.4);
    p.fade(0., 0., 481., 408., 0x282440, 0x625569);
    p.boxa(1006., 0., 14., 366., 0x362f41, 0.95);
    for x in [481., 866., 985.] {
        p.rect(x, 0., 20., 372., 0x0c1426);
        p.rect(x + 19., 0., 3., 372., 0x61758b);
    }
    for (y, h, col) in [
        (363., 18., 0x192338),
        (377., 7., 0x677686),
        (384., 15., 0x151a28),
    ] {
        p.rect(478., y, 542., h, col)
    }
    for i in 0..8 {
        p.boxa(500., i as f32 * 10. - 4., 484., 6., 0x0d1831, 0.83);
    }
    for x in [533., 816., 959.] {
        p.stroke((x, 0.), (x, 74.), 1.5, 0x8492ab, 0.42)
    }
    p.area(429., 0., 562., 401., |x, y, b| {
        let u = x + 0.00016 * (y - 120.).powi(2);
        let fold = ((u - 390.) * 0.18).sin() * 0.45 + 0.53;
        mix(
            b,
            grad(0x12172b, 0x425374, fold),
            ease(431., 448., u) * ease(559., 553., u) * 0.91,
        )
    });
    p.rect(28., 43., 236., 500., 0x100f20);
    p.rect(37., 48., 224., 470., 0x665055);
    p.rect(45., 54., 208., 460., 0x1a1524);
    p.rect(0., 508., 472., 8., 0x100f19);
    p.fade(0., 516., 1020., 84., 0x24192b, 0x403243);
    p.all(|x, y, b| {
        mul(
            b,
            0.88 + 0.18 * noise(0.02 * x, 0.22 * y) + 0.08 * hash(x as i32, y as i32),
        )
    });
}
fn shade(p: &mut Art, x: f32, y: f32, s: f32, light: f32, opacity: f32, t: f32) {
    let r = 92. * s;
    let h = 72. * s;
    p.area(
        x - r - 3.,
        y - h - 3.,
        x + r + 3.,
        y + 16. * s,
        |u, v, b| {
            let a = (u - x) / r;
            let z = (v - y) / h;
            let radius = (a * a + z.min(0.).powi(2)).sqrt();
            let edge = ease(1.03, 0.98, radius) * ease(0.19, 0.15, z + a * a * 0.17);
            let ribs = (a.clamp(-1., 1.).asin() * 26. + t).cos();
            let roll = (1. - a * a).max(0.).sqrt();
            let inside = ease(-0.05, 0.015, z + roll * 0.105);
            let glass = grad(
                0xd6551b,
                0xffdc85,
                roll * 0.72 + inside * 0.52 + 0.13 * ribs + z * 0.24,
            );
            let tone = mix(grad(0x302637, 0x5e4951, roll), glass, light);
            mix(b, tone, edge * opacity)
        },
    );
}
// Door width is measured in the wall plane. Each point rotates about
// the left jamb before projection. The latch and shadow share its depth.
fn door_pt(angle: f32, across: f32, height: f32, out: f32) -> Pt {
    let (s, c) = angle.sin_cos();
    let depth = 1. - (across * s + out * c) / 1104.;
    let horizontal = 48. + across * c - out * s;
    (
        510. + (horizontal - 510.) / depth,
        311. + (height - 311.) / depth,
    )
}
fn close_door(p: &mut Art, close: f32) {
    let angle = 1.124 * (1. - close);
    let at = |a, y| door_pt(angle, a, y, 0.);
    let handle = at(186., 297.);
    let opening = (249. - handle.0).clamp(0., 201.) / 201.;
    let gap = ease(0.0, 0.8, 1. - close);
    let edge = at(201., 507.);
    let energy = (1. - close).sqrt();
    p.glow(171., 321., 387., 467., 0xe99546, 0.29 * energy);
    // A hall seen beyond the reveal and a lit threshold behind the door.
    p.fade(48., 58., 201., 448., 0xae6541, 0xffdf97);
    p.area(48., 58., 249., 432., |x, y, b| {
        mix(
            b,
            c(0xffeab5),
            0.72 * ease(1., 0., ((x - 173.) / 135.).hypot((y - 115.) / 263.)),
        )
    });
    p.rect(48., 433., 201., 13., 0x7d442f);
    p.rect(48., 432., 201., 3., 0xf1b877);
    p.poly(
        &[(48., 446.), (249., 446.), (249., 507.), (48., 507.)],
        0xbb7640,
    );
    for (u, w) in [(69., 4.), (128., 5.), (187., 7.), (246., 8.)] {
        p.stroke((u, 446.), (u - 2. * w, 507.), 1.37, 0x684032, 0.69)
    }
    p.poly(
        &[(219., 58.), (249., 58.), (249., 506.), (219., 447.)],
        0x704135,
    );
    p.rect(219., 58., 5., 393., 0xffce8c);
    p.rect(244., 58., 5., 449., 0xb0734c);
    p.rect(48., 58., 201., 6., 0x966044);
    p.rect(48., 502., 201., 5., 0xffc778);
    p.glow(219., 501., 143., 44., 0xffd988, 0.61 * energy);
    p.veil(
        &[
            (48. + 201. * (1. - angle.sin()), 506.),
            (249., 506.),
            (234., 601.),
            (edge.0 - 60. * opening, 601.),
        ],
        0xffbf64,
        0.58 * gap,
    );
    let rect = |x0, y0, x1, y1| [at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)];
    p.poly(&rect(0., 58., 201., 507.), 0x342837);
    for (y0, y1) in [(82., 241.), (276., 482.)] {
        p.poly(&rect(18., y0, 183., y1), 0x1c1828);
        p.poly(&rect(19.8, y0 + 2., 182., y1 - 1.), 0x4f3840);
        p.poly(&rect(23., y0 + 6., 178., y1 - 5.), 0x2e2433);
        p.poly(&rect(29., y0 + 12., 173., y1 - 11.), 0x392936);
        p.stroke(at(23., y1 - 5.), at(178., y1 - 5.), 1.48, 0x976655, 0.5);
    }
    p.line(at(199., 58.), at(199., 507.), 2.45, 0x654047);
    // The narrow edge is visible when the panel turns towards us.
    let edge_top = door_pt(angle, 201., 58., -7.);
    let edge_bottom = door_pt(angle, 201., 507., -7.);
    p.poly(&[at(201., 58.), edge_top, edge_bottom, edge], 0x755046);
    p.stroke(edge_top, edge_bottom, 1.62, 0xffbf6b, 0.51 * energy);
    let knob = door_pt(angle, 186., 297., 14.);
    p.egg(handle.0, handle.1, 7.7, 10.3, 0., 0x1e1720, 0.92);
    p.line(handle, knob, 7.8, 0x714331);
    p.oval(knob.0, knob.1, 8.52, 8.8, 0x74422f);
    p.oval(knob.0 - 1.3, knob.1 - 1.43, 6.12, 5.83, 0xba7543);
    p.oval(knob.0 + 2., knob.1 - 4.04, 2.25, 1.71, 0xffcf87);
    p.stroke(
        (48., 507.),
        (248., 507.),
        1.5,
        0xe99953,
        0.46 + 0.22 * energy,
    );
}

pub(super) fn night(p: &mut Art, _: &Art, t: f32) {
    let close = ease(0.14, 3.45, t);
    let on = ease(3.58, 3.95, t);
    let adapt = ease(4., 11., t);
    close_door(p, close);
    p.poly(
        &[(285., 427.), (503., 427.), (548., 468.), (260., 468.)],
        0x66413c,
    );
    p.fade(260., 468., 288., 128., 0x4e2a2a, 0x1d1421);
    for y in [482., 547.] {
        p.rect(270., y, 268., 58., 0x211623);
        p.rect(273., y + 2., 262., 53., 0x43232a);
        p.oval(408., y + 21., 10., 5., 0xa06a4a);
    }

    p.egg(362., 445., 75., 10., 0., 0x190f18, 0.73);
    p.oval(354., 439., 47., 8., 0x422333);
    p.oval(354., 435., 46., 7., 0xa45730);
    p.fade(344., 333., 20., 101., 0x966143, 0x532633);
    p.rect(347., 336., 3., 96., 0x9e774d);
    p.line((411., 339.), (411., 395.), 1.3, 0x865937);
    p.oval(411., 395., 3., 5., 0xab8254);
    for i in 0..3 {
        let y = 449. - i as f32 * 10.;
        p.rect(
            441.,
            y,
            82. + i as f32 * 4.,
            9.,
            [0x22283c, 0x8e3926, 0x46342b][i],
        );
        p.rect(445., y + 1., 75., 5., 0x8e6958);
    }

    p.all(|_, _, b| mul(b, 0.94 - 0.34 * close + 0.33 * adapt));
    p.glow(365., 337., 253., 323., 0xd86a30, 0.44 * on);
    p.glow(349., 442., 166., 29., 0xffb461, 0.36 * on);
    p.egg(354., 438., 45., 7.5, 0., 0xaa572f, 0.88 * on);
    p.boxa(344., 333., 20., 101., 0xf19e4d, 0.86 * on);
    p.boxa(347., 336., 3., 96., 0xffe29c, 0.97 * on);
    p.glow(355., 334., 150., 132., 0xff9c32, 0.39 * on);
    shade(p, 354., 329., 1., on, 1., 0.);
    let pulse = t * 2.6;
    let x = 653. + adapt * 39. + adapt * 8. * (1.55 * t).sin();
    let y = 232. - adapt * 79. + adapt * 6.5 * (pulse - 0.55).sin();
    let scale = 0.70 + adapt * 0.055 * pulse.cos();
    p.glow(x, y, 138., 124., 0xf5a764, on * 0.23);
    let reflection = on * (1. - ease(4.5, 7.3, t));
    p.egg(x, y + 69., 29., 4.3, 0., 0xfeb765, 0.21 * reflection);
    p.stroke((x, y + 2.), (x, y + 68.), 9., 0xffb957, 0.2 * reflection);
    shade(p, x, y, scale, 1., on * 0.49, 0.18 * adapt * pulse.sin());
    let edge = 92. * scale;
    let mut a = (x - edge, y);
    for j in 1..=62 {
        let q = j as f32 / 62.;
        let arch = (q * PI).sin();
        let b = (
            x + (q * 2. - 1.) * edge,
            y + arch * (7. + 2.5 * (q * 52. + pulse).sin()),
        );
        p.stroke(a, b, 1.78, 0xffe8a5, adapt * 0.68);
        a = b;
    }
    for j in 0..17 {
        let k = j as f32;
        let len = 58. + 80. * rnd(j + 56);
        let root = x + scale * (k - 8.) * 10.;
        let mut prev = (root, y + 3.);
        if j % 4 == 0 {
            p.glow(root, y + 6., 14., 10., 0xffedaa, adapt * 0.44);
        }
        for i in 1..=28 {
            let q = i as f32 / 28.;
            let angle = 0.38 * (k * 0.32 + 7. * q - pulse).sin()
                + 0.34 * (q * 4. - t).sin()
                + 0.07 * (k - 8.) * q;
            let next = rot(prev.0, prev.1, len / 28., PI * 0.5 + angle);
            p.stroke(
                prev,
                next,
                1.4 + 1.95 * (1. - q),
                if j % 3 == 1 { 0xa3e7ff } else { 0xffd998 },
                adapt
                    * 0.55
                    * (1. - q * q)
                    * ease(adapt * 1.6, adapt * 0.8, q)
                    * ease(362., 335., next.1),
            );
            prev = next
        }
    }
    for i in 0..55 {
        let x = 560. + rnd(i) * 293.;
        let y = 94. + (rnd(i + 139) * 245. - t * (3. + rnd(i + 12) * 7.)).rem_euclid(245.);
        p.glow(
            x,
            y,
            3.,
            3.,
            0xffefbd,
            adapt * 0.59 * ease(94., 131., y) * ease(339., 289., y),
        );
    }
    p.area(0., 388., 1020., 600., |x, y, b| {
        let h = 513. - 0.089 * x
            + 29. * (x * 0.01).sin()
            + 12. * noise(0.021 * x, 2.)
            + 2.5 * (1.65 * t).cos();
        let fold = noise(x * 0.009 + y * 0.008, 0.019 * y)
            + 0.184 * noise(x * 0.04, y * 0.027)
            + 0.062 * noise(x * 0.061, y * 0.142);
        let wool = grad(0x0b1224, 0x4d5772, fold - 0.15 + 0.25 * ease(h + 57., h, y));
        let rim = (0.15 + on * 0.54) * ease(289., 3., (x - 339.).abs()) * ease(h + 110., h, y);
        mix(
            b,
            mix(mul(wool, 0.62 + 0.42 * adapt), c(0xfcb075), rim * fold),
            ease(h - 2., h + 2., y),
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_fixed_hinge_and_an_edge_that_reaches_the_latch() {
        let mut last = -200.;
        for i in 0..=64 {
            let angle = 1.124 * (1. - i as f32 / 64.);
            assert_eq!(door_pt(angle, 0., 507., 0.), (48., 507.));
            let (x, y) = door_pt(angle, 201., 507., 0.);
            assert!(x > last && y >= 507.);
            last = x;
        }
        assert_eq!(last, 249.);
    }
}
