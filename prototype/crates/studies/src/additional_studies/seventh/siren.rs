use super::ink::*;
const WATER: f32 = 392.;

// Two broken lancets frame the inlet. Their carved orders follow the same arch.
fn ruins(p: &mut Art) {
    for side in [-1., 1.] {
        let edge = |u: f32| 510. + side * (510. - u);
        for (start, width, height) in [(-92., 369., 322.), (277., 466., 187.)] {
            let peak = start + width * 0.5;
            let arch = |u: f32| {
                height
                    - (height - 14.)
                        * (1. - ((u - peak).abs() / (width * 0.515)).powf(0.94))
                            .max(0.)
                            .sqrt()
            };
            for i in 0..width as i32 {
                let x = start + i as f32;
                let y = arch(x);
                let mid = midpoint(width);
                let h = y + mid;
                p.boxa(edge(x) - 1., 0., 2.8, h, 0x0d1020, 1.);
            }
            for (d, w, col) in [
                (0., 32., 0x161624),
                (12., 3., 0x514553),
                (19., 6., 0x242030),
                (24., 1.7, 0x83716c),
            ] {
                let mut prev = (edge(start), arch(start) + midpoint(width) + d);
                for j in 1..=90 {
                    let u = start + width * j as f32 / 90.;
                    let pt = (edge(u), arch(u) + midpoint(width) + d);
                    p.line(prev, pt, w, col);
                    prev = pt;
                }
            }
        }
        for (center, w, top) in [(66., 45., 0.), (277., 28., 153.)] {
            let x = edge(center);
            for (ratio, color) in [
                (1.26, 0x100e1c),
                (1., 0x322c3b),
                (0.85, 0x151522),
                (0.57, 0x23202f),
                (0.45, 0x11121e),
            ] {
                p.rect(x - w * ratio, top, 2. * w * ratio, 600. - top, color);
            }
            for (y, r, h) in [
                (top - 8., 1.72, 10.),
                (top + 2., 1.5, 9.),
                (top + 11., 1.33, 19.),
                (top + 30., 1.43, 5.),
                (464., 1.42, 16.),
                (479., 1.63, 13.),
                (491., 1.8, 130.),
            ] {
                p.fade(x - w * r, y, 2. * w * r, h, 0x494050, 0x131320);
                p.rect(x - w * r, y + h - 3., 2. * w * r, 4., 0x0e0e1a);
            }
            for j in 0..6 {
                p.boxa(
                    x - w * 1.17,
                    top + 62. + j as f32 * 49.,
                    w * 2.35,
                    2.,
                    0x0b0b17,
                    0.75,
                );
            }
        }
        let x = edge(139.);
        for j in 0..4 {
            let (u, v) = rot(x, 93., 44., PI * 0.5 * j as f32);
            p.arc(u, v, 38., 38., 0., TAU, 13., 0x141421);
            p.arc(u, v, 31., 31., 0., TAU, 2., 0x584d54);
        }
        for j in 0..13 {
            let u = 82. + hash(j, side as i32) * 173.;
            let h = 72. + rnd(j + side as i32) * 177.;
            let mut prev = (edge(u), 0.);
            for k in 1..=26 {
                let y = k as f32 * h / 26.;
                let x = edge(u + 11. * (y * 0.033 + j as f32).sin());
                p.line(prev, (x, y), 2.6, 0x111421);
                p.egg(
                    x + 6. * (k as f32).cos(),
                    y,
                    5. + rnd(k + j) * 6.,
                    4.,
                    k as f32,
                    0x101421,
                    0.93,
                );
                prev = (x, y);
            }
        }
    }
}
fn midpoint(width: f32) -> f32 {
    if width > 400. { 0. } else { 46. }
}
pub(super) fn sea(p: &mut Art) {
    p.all(|x, y, _| {
        let f = noise(x * 0.005, y * 0.013) * 0.61
            + noise(x * 0.012, y * 0.035) * 0.27
            + noise(x * 0.062, y * 0.14) * 0.12;
        let mist = ease(24., 373., y + 93. * (f - 0.5));
        let sky = mix(
            grad(0x282842, 0x8294a0, mist),
            c(0xf8cfad),
            ease(476., 45., (x - 532.).hypot((y - 301.) * 1.25)) * 0.9,
        );
        mul(sky, 0.72 + 0.5 * f)
    });
    p.glow(603., 126., 171., 152., 0xffdebc, 0.25);
    p.oval(603., 126., 27., 27., 0xffe6c6);
    for j in 0..5 {
        let q = j as f32;
        p.area(0., 87., 1020., WATER, |x, y, b| {
            let d = (x - 538. - 48. * (q * 3.).sin()).abs();
            let structure = 114. * noise(x * 0.007 + q * 29., q)
                + 49. * noise(x * 0.024, q)
                + 14. * noise(x * 0.14, q);
            let ridge = 381. + 34. * q - 0.39 * d - structure + 91. * ease(331., 38., d) + 30. * q;
            if y < ridge {
                return b;
            }
            let fog = ease(ridge, 395., y);
            let stone = grad(
                0x121c30,
                0x4c6576,
                noise(x * 0.05, y * 0.015) * 0.32 + 0.54 * fog,
            );
            mix(b, stone, (0.26 + q * 0.17) * (1. - 0.53 * fog))
        });
    }
    for i in 0..129 {
        let y = rnd(i + 92) * 347. + 46.;
        p.glow(
            1020. * rnd(i),
            y,
            126. + 235. * hash(i, 8),
            3. + hash(i, 23) * 29.,
            if i % 3 == 0 { 0x647287 } else { 0xffe2c6 },
            0.106,
        );
    }
    p.fade(0., WATER, 1020., 220., 0x778698, 0x0b1629);
    p.all(|x, y, b| mul(b, 0.93 + 0.134 * hash(x as i32, y as i32)));
}

// Openwork: the sky itself fills the face and the gaps between the ribs.
const LEAD: u32 = 0x251e35;
const GILT: u32 = 0xb07950;
fn inlay(p: &mut Art, pts: &[Pt], ink: u32) {
    p.veil(pts, ink, 0.88);
    for j in 0..pts.len() {
        let next = pts[(j + 1) % pts.len()];
        p.line(pts[j], next, 3.8, LEAD);
        p.stroke(pts[j], next, 1.05, 0xe8c290, 0.82);
    }
}
fn wheel(p: &mut Art, x: f32, y: f32, r: f32, n: usize, phase: f32) {
    p.arc(x, y, r, r, 0., TAU, r * 0.084, LEAD);
    p.arc(x, y, r * 0.944, r * 0.944, 0., TAU, 1.4, GILT);
    for i in 0..n {
        let angle = i as f32 * TAU / n as f32 + phase;
        let f = PI / n as f32;
        let polygon = [
            rot(x, y, r * 0.133, angle),
            rot(x, y, r * 0.51, angle - f * 0.87),
            rot(x, y, r * 0.75, angle - f * 0.67),
            rot(x, y, r * 0.963, angle),
            rot(x, y, r * 0.75, angle + f * 0.67),
            rot(x, y, r * 0.51, angle + f * 0.87),
        ];
        inlay(p, &polygon, if i % 2 == 0 { 0x30445c } else { 0x733848 });
        let (u, v) = rot(x, y, r * 0.58, angle);
        p.egg(u, v, r * 0.169, r * 0.052, angle, 0xe9bb78, 0.93);
    }
    p.oval(x, y, r * 0.2, r * 0.2, LEAD);
    p.oval(x, y, r * 0.116, r * 0.116, 0xffd18c);
}
fn scroll(p: &mut Art, center: Pt, r: f32, angle: f32, side: f32) {
    let mut last = rot(center.0, center.1, r, angle);
    for j in 1..=34 {
        let f = j as f32 / 34.;
        let u = rot(
            center.0,
            center.1,
            r * (1. - 0.91 * f),
            angle + side * f * TAU * 1.17,
        );
        p.line(last, u, 4.7 - 2.5 * f, LEAD);
        p.stroke(last, u, 1., GILT, 0.85);
        last = u;
    }
    p.oval(last.0, last.1, 2.8, 2.8, GILT);
}
fn figure(a: &mut Art, t: f32) {
    a.px.fill([0.; 3]);
    // The lancets breathe in sequence, like the opening stops of an organ.
    let pulse = (t * 1.32).sin();
    for side in [-1., 1.] {
        for j in (0..5).rev() {
            let f = j as f32;
            let x = 510. + side * (40. + f * 21.);
            let y = 192. + f * 31. + 10. * (t * 1.61 - f * 0.73).sin();
            let tip = (x + side * (8. + 6. * pulse), y - 44.);
            let ankle = (510. + side * (30. + 14. * f), 393.);
            let mid = (x + side * 24., y + 43.);
            let inner = (x - side * 15., y + 24.);
            let low = (x + side * 5., y + 91.);
            let pts = [ankle, low, mid, (mid.0, y + 1.), tip, inner];
            inlay(a, &pts, if j % 2 == 0 { 0x293853 } else { 0x4e2c47 });
            a.curve(ankle, (x, y + 113.), tip, 2., 0xe9bd82);
            a.curve(ankle, (x - side * 19., y + 68.), tip, 2.1, 0x141d2e);
            let cx = x + side * 5.;
            scroll(a, (cx, y + 31.), 17., 0.62 + side * t * 0.09, side);
            a.egg(cx, y - 3., 3.7, 10., side * 0.1, 0xf2bc71, 0.96);
            let end = (x + side * 36., y + 30.);
            a.curve(tip, (x + side * 43., y - 7.), end, 3., LEAD);
            a.oval(end.0, end.1, 3.5, 5., GILT);
        }
    }
    // A pointed coronet, quatrefoils and a rose window form the head.
    for j in -3..=3 {
        let u = j as f32;
        let tip = (511. + 19. * u, 70. + u.abs() * 16. + pulse * 3.);
        let x = 511. + 10. * u;
        inlay(
            a,
            &[
                (x, 167.),
                (tip.0 - 7., tip.1 + 26.),
                tip,
                (tip.0 + 7., tip.1 + 26.),
            ],
            0x38445b,
        );
        a.oval(tip.0, tip.1 - 4., 2.8, 4., GILT);
    }
    wheel(a, 511., 163., 51., 12, -PI * 0.5);
    // Two opposing scrolls describe the eyes. No filled body or face plate.
    for side in [-1., 1.] {
        let x = 511. + side * 20.;
        a.curve(
            (511., 235.),
            (511. + side * 6., 194.),
            (511. + side * 44., 197.),
            5.,
            LEAD,
        );
        a.curve(
            (511., 235.),
            (511. + side * 6., 194.),
            (511. + side * 44., 197.),
            1.8,
            GILT,
        );
        a.curve(
            (511. + side * 5., 222.),
            (x, 229.),
            (511. + side * 34., 211.),
            3.8,
            LEAD,
        );
        a.curve(
            (511. + side * 43., 191.),
            (511. + side * 38., 243.),
            (511., 257.),
            3.3,
            LEAD,
        );
        scroll(a, (511. + side * 54., 238.), 24., 0.15, side);
        a.curve(
            (511., 268.),
            (511. + side * 128., 223.),
            (511. + side * 58., 340.),
            5.,
            LEAD,
        );
        a.curve(
            (511., 268.),
            (511. + side * 128., 223.),
            (511. + side * 58., 340.),
            1.4,
            GILT,
        );
        a.curve(
            (511. + side * 24., 253.),
            (511. + side * 19., 282.),
            (511. + side * 82., 306.),
            3.,
            LEAD,
        );
        wheel(a, 511. + side * 56., 284., 23., 5, PI * 0.5);
        a.curve(
            (511. + side * 14., 320.),
            (511. + side * 79., 332.),
            (511. + side * 88., 399.),
            6.,
            LEAD,
        );
        scroll(a, (511. + side * 54., 353.), 19., -PI * 0.5, side);
    }
    a.poly(
        &[(500., 240.), (511., 237.), (522., 240.), (511., 244.)],
        0x733440,
    );
    wheel(a, 511., 318., 42., 8, t * 0.038);
    for i in -2..=2 {
        let x = 511. + i as f32 * 10.;
        a.curve(
            (x, 353.),
            (x + 6. * pulse, 373.),
            (x + 9. * i as f32, 398.),
            3.3,
            LEAD,
        );
    }
}

pub(super) fn sing(p: &mut Art, t: f32, a: &mut Art) {
    figure(a, t);
    let strength = ease(0.85, 5.9, t) * ease(13.9, 9.3, t);
    let echo = ease(0., 3.9, t) * ease(15.1, 11.9, t);
    // The reflection arrives before the apparition, and outlasts it.
    p.area(0., WATER, 1020., 600., |x, y, b| {
        let z = y - WATER;
        let v = noise(x * 0.021 + t * 0.42, z * 0.45 + t);
        let n = noise(x * 0.012 - t * 0.3, z * 0.104 + t * 0.72);
        let d = x - 511. + (v - 0.5) * (32. + z * 0.51) + (n - 0.5) * 27.;
        let light =
            ease(209. + z * 0.83, 33., d.abs()) * (0.97 - z * 0.003) * (0.32 + 0.61 * n + 0.22 * v);
        let water = mix(b, c(0xffdfb8), light);
        if d.abs() > 179. {
            return water;
        }
        let s = a.at(511. + d, 396. - z * 1.07 + v * 13.);
        mix(water, s, echo * ease(0., 0.11, s[2]) * (0.48 + v * 0.48))
    });
    p.area(309., 52., 711., WATER, |x, y, b| {
        let f = noise(x * 0.018 + t * 0.35, y * 0.064 + t * 0.42);
        let v = a.at(
            x + (1. - strength) * (f - 0.5) * 46.,
            y - (1. - strength) * 43. - 2. * (t * 0.92).sin(),
        );
        let opacity = strength
            * ease(0.08, 0.58, strength + 0.55 * (f - 0.53))
            * ease(399., 325., y)
            * ease(197., 135., (x - 511.).abs());
        return mix(b, v, opacity * ease(0., 0.1, v[2]) * (0.91 + 0.09 * f));
    });
    for i in 0..74 {
        let x = (rnd(i) * 1310. + t * (7. + 14. * hash(i, 7))) % 1310. - 155.;
        let y = 271. + hash(i, 9) * 143. + 7. * (t * 0.75 + i as f32).sin();
        p.glow(
            x,
            y,
            128. + 137. * hash(i, 5),
            4. + hash(i, 14) * 19.,
            0xf5dfcc,
            0.12,
        );
    }
    for i in 0..1300 {
        let z = hash(i, 4) * 208.;
        let x = 1020. * rnd(i) + 13. * (t * 1.15 + i as f32).sin();
        let glint = (t * 1.54 + hash(i, 1) * TAU).cos();
        p.egg(
            x,
            WATER + z,
            2. + hash(i, 19) * (17. + 0.22 * z),
            0.55 + z * 0.005,
            0.,
            if (x - 537.).abs() < 96. + 0.79 * z && i % 4 != 0 {
                0xffe0b9
            } else if i % 2 == 0 {
                0x0e2038
            } else {
                0x849da4
            },
            0.25 + 0.24 * glint,
        );
    }
    // Dark wet rocks at the near shore frame the open water.
    p.area(0., 438., 1020., 600., |x, y, b| {
        let h =
            533. + (0.32 * (x - 501.).abs().min(500.) - 149.).abs() + 39. * noise(x * 0.025, 1.)
                - 52. * noise(x * 0.009, 3.)
                + 8. * noise(x * 0.17, 1.);
        if y < h {
            return b;
        }
        grad(
            0x0b1020,
            0x687889,
            ease(h + 33., h, y) * noise(x * 0.033, y * 0.065),
        )
    });
    ruins(p);
    p.all(|x, y, b| mul(b, 0.96 + 0.08 * hash(x as i32, y as i32)));
}
