use super::ink::*;
pub(super) fn wall(p: &mut Art) {
    p.fade(0., 0., 1020., 416., 0x7d5562, 0xa28287);
    for j in 0..3 {
        for i in -1..8 {
            let x = i as f32 * 151. + (j % 2) as f32 * 76.;
            let y = j as f32 * 49. - 23.;
            p.rect(
                x,
                y,
                146.,
                44.,
                [0xa44c50, 0x983f43, 0xb85a50, 0x873944][(hash(i, j) * 3.99) as usize],
            );
            p.boxa(x, y + 40., 146., 4., 0x562b40, 0.55);
        }
    }
    for j in 0..3 {
        for i in 0..8 {
            let x = i as f32 * 134. - 26.;
            let y = j as f32 * 96. + 124.;
            p.fade(x, y, 130., 92., 0xf995a9, 0xc45c7f);
            p.rect(x + 2., y + 1., 126., 3., 0xffbec4);
            p.rect(x + 126., y + 3., 4., 88., 0x9c476e);
            for k in 0..10 {
                let u = x + rnd(i * 77 + k) * 128.;
                let v = y + hash(j, k) * 8.;
                p.egg(u, v, rnd(k) * 8., hash(j, i) * 5., 0.3, 0x914f61, 0.63)
            }
        }
    }
    p.fade(0., 412., 1020., 188., 0x563855, 0xb77e89);
    p.rect(0., 408., 1020., 12., 0x503047);
    for i in 0..7 {
        let x = i as f32 * 174. - 20.;
        p.line((x, 421.), (x + (x - 510.) * 0.47, 600.), 3., 0x60405c)
    }
    p.rect(0., 553., 1020., 4., 0x583f59);
    p.all(|x, y, b| {
        mul(
            b,
            0.91 + 0.08 * noise(x * 0.16, y * 0.16) + 0.07 * hash(x as i32, y as i32),
        )
    });
}
fn branch(p: &mut Art, a: Pt, r: f32, q: f32, n: i32) {
    let b = rot(a.0, a.1, r, q);
    p.line(a, b, 1.3 * n as f32, 0x252342);
    if n > 1 {
        branch(p, b, r * 0.78, q - 0.36, n - 1);
        branch(p, b, r * 0.64, q + 0.57, n - 1)
    }
}
pub(super) fn thaw(p: &mut Art, t: f32, a: &mut Art) {
    let thaw = ease(0.15, 14.7, t);
    p.area(0., 0., 1020., 421., |x, y, b| {
        let d = ((x + 26.).rem_euclid(134.) - 66.).abs() / 67.;
        let f = ((y - 124.).rem_euclid(96.) - 47.).abs() / 48.;
        let n = noise(x * 0.014, y * 0.013) * 0.51
            + noise(x * 0.057, y * 0.051) * 0.27
            + hash(x as i32, y as i32) * 0.09;
        let crack = if y < 124. { 0.18 } else { 0.33 * d.max(f) };
        let m = n - crack + 0.52 - 0.99 * thaw;
        let ice = grad(0x779bc5, 0xfffcfa, n * 0.9 + (1. - y / 430.) * 0.33);
        mix(
            b,
            ice,
            ease(-0.04, 0.075, m) * (0.66 + 0.31 * ease(0.05, 0.4, m)),
        )
    });
    for i in 0..44 {
        let u = rnd(i) * 1020.;
        let y = hash(i, 3) * 369.;
        let r = (12. + rnd(7 + i) * 27.) * (1. - ease(rnd(2 + i) * 6., 8. + rnd(4 + i) * 6., t));
        if r < 2. {
            continue;
        }
        for k in 0..6 {
            let q = k as f32 * PI / 3. + i as f32;
            let b = rot(u, y, r, q);
            p.stroke((u, y), b, 1.7, 0xf5ffff, 0.81);
            let h = rot(u, y, r * 0.54, q);
            for s in [-0.84, 0.84] {
                p.stroke(h, rot(h.0, h.1, r * 0.27, q + s), 1.4, 0xffffff, 0.82)
            }
        }
    }
    let size = 0.12 + 0.88 * ease(0.6, 14.6, t);
    a.fade(0., 405., 1020., 195., 0x27355e, 0xb9749d);
    let mx = 612. - t * 6.9;
    let my = 508. + 7. * (t * 0.2).sin();
    a.glow(mx, my, 157., 89., 0xffcab9, 0.48);
    a.oval(mx, my, 57., 37., 0xffedce);
    branch(a, (103., 613.), 147., -0.37, 6);
    branch(a, (994., 428.), 128., 2.83, 6);
    for i in 0..61 {
        a.oval(
            1020. * rnd(i),
            420. + rnd(i + 72) * 181.,
            1.4,
            1.1,
            0xffedd4,
        )
    }
    let radius = 452. * size;
    p.area(0., 421., 1020., 600., |x, y, b| {
        let dy = (y - 504.) / (83. * size);
        let dx = (x - 489.) / radius;
        let d = dx * dx
            + dy * dy
            + 0.22 * noise(x * 0.025, y * 0.037)
            + 0.07 * (x * 0.011 + y * 0.04).sin();
        if d > 1.055 {
            return b;
        }
        let rip =
            (x * 0.038 + y * 0.53 - t * 2.7).sin() * 1.8 + (x * 0.014 + y * 0.25 - t * 1.7).cos();
        let sky = a.at(x + rip, y + rip);
        mix(
            mix(sky, c(0xffdfbc), ease(0.93, 1.03, d) * 0.78),
            b,
            ease(1., 1.055, d),
        )
    });
    for i in 0..13 {
        let at = 1. + i as f32 * 1.02;
        let u = t - at;
        if !(0.0..3.2).contains(&u) {
            continue;
        }
        let source_size = 0.12 + 0.88 * ease(0.6, 14.6, at);
        let x = 489. + (rnd(i) * 2. - 1.) * source_size * 268.;
        let h = 148. + hash(7, i) * 145.;
        let y = lerp(h, 413., ease(0., 1.4, u)) + 82. * ((u - 1.4).max(0.) / 0.36).powi(2);
        if u < 1.76 {
            p.stroke((x, h), (x, y.min(413.)), 3., 0x963b69, 0.46);
            p.egg(x, y, 4.7, 8., 0., 0x804063, 0.8);
            p.oval(x - 1., y, 3., 5., 0xc3ebee);
            p.oval(x - 2., y - 2., 1.7, 2., 0xffffff)
        } else {
            for j in [0., 0.24] {
                let q = (u - 1.76 - j).max(0.);
                let r = q * 61. * size;
                for k in 0..27 {
                    let f = k as f32 * TAU / 27.;
                    let g = f + TAU / 27.;
                    p.stroke(
                        (x + r * f.cos(), 495. + r * 0.32 * f.sin()),
                        (x + r * g.cos(), 495. + r * 0.32 * g.sin()),
                        1.9,
                        0xe9f9ff,
                        0.84 * (1. - q / 0.99).max(0.),
                    )
                }
            }
        }
    }
    for i in 0..22 {
        let q = t - 2.1 - rnd(i) * 11.;
        if q < 0. {
            continue;
        }
        let x = (i % 7) as f32 * 134. + 101. + 9. * (rnd(17 + i) - 0.5);
        let y = 125. + (i % 3) as f32 * 96. + rnd(i) * 70.;
        p.egg(x - 4., y, 9., 5., -0.7, 0x88405c, 0.92);
        let s = q.min(((423. + rnd(i + 52) * 17. - y) / 279.).sqrt());
        p.egg(
            x + (rnd(i + 91) - 0.5) * 103. * s + 11. * (s * 7.).sin(),
            y + 279. * s * s,
            10.,
            2. + 4. * (9. * s).cos().abs(),
            s * 6. - 0.7,
            0xffaec2,
            0.95,
        )
    }
}
