use super::{ink::*, laundry};

// The street is visible above the machines. The doors catch the nearer
// ceiling strips and the side window at different angles.
fn street(x: f32, y: f32) -> Color {
    let i = (x / 62.).floor() as i32;
    let u = x.rem_euclid(62.);
    let top = 28. + rnd(i) * 42.;
    if y < top - 4. {
        return grad(0x754764, 0xffac79, (y + 5.) / 69.);
    }
    if y < top {
        return c(0x261e32);
    }
    let v = y - top;
    let mut shade = grad(0x201e34, 0x904753, 0.34 * rnd(i + 3) + 0.33 * u / 62.);
    let k = (v / 24.) as i32;
    if u % 20. > 5. && u % 20. < 16. && v % 24. > 5. && v % 24. < 20. {
        shade = if hash(i * 5 + (u / 20.) as i32, k) > 0.63 {
            grad(0xe26e44, 0xffdc96, v % 24. / 24.)
        } else {
            c(0x151d31)
        };
        if (v % 24. - 11.).abs() < 1. {
            shade = mul(shade, 0.46);
        }
    }
    if i % 2 == 0 && (v % 24. > 21. || (u - (v % 24.) * 1.25 - 9.).abs() < 1.8) {
        shade = c(0x191a28);
    }
    shade
}
pub(super) fn shop(p: &mut Art) {
    p.all(|x, y, _| {
        let grain = hash(x as i32, y as i32) - 0.5;
        if y < 111. {
            let b = street(x * 0.72, y);
            return mul(
                b,
                if x % 183. < 7. || y > 104. || (y - 27.).abs() < 2. {
                    0.29
                } else {
                    0.98 + 0.15 * grain
                },
            );
        }
        let i = ((x - 7.5) / 335.).floor();
        let u = x - (175. + i * 335.);
        let v = y - 321.;
        let r = u.hypot(v);
        let angle = v.atan2(u);
        let light = ease(145., 0., (x + y * 0.52 - 624.).abs())
            + 0.54 * ease(58., 0., (x + y * 0.52 - 355.).abs());
        let worn = noise(x * 0.065, y * 0.081) - 0.5;
        let steel = grad(
            0x122336,
            0x658882,
            0.19 + 0.48 * light + 0.22 * (x * 0.015).sin() + 0.057 * worn + 0.087 * grain,
        );
        if y > 513. {
            let q = if y < 542. { 0.29 } else { 0.63 };
            return mul(
                grad(
                    0x191527,
                    0xa44f4f,
                    light * 0.4 + 0.33 * (x * 0.013).sin() + 0.22,
                ),
                q + 0.12 * grain,
            );
        }
        if u.abs() > 164. || y < 119. {
            return c(0x100f20);
        }
        if y < 171. {
            return grad(0x161322, 0x563444, 0.43 * light + 0.18 * grain + 0.3);
        }
        if r > 145. {
            return mul(
                steel,
                1. - 0.49 * ease(418., 511., y) - 0.44 * ease(157., 145., r),
            );
        }
        if r < 110. {
            let bend = 1. + r * r * 0.000036;
            let dx = (u + 0.34 * v) * bend + 73. * (i - 1.);
            let dy = (v - 0.14 * u) * bend;
            let strip = ease(14., 5., (dy + 74.).abs()) * ease(106., 45., dx.abs());
            let pane = ease(65., 24., (dx + 57.).abs())
                * ease(54., -38., dy)
                * ease(1., 9., (dx + 42.).abs());
            let enamel = grad(0x172437, 0x607a88, 0.4 - 0.003 * v + 0.12 * grain);
            return mix(
                mix(enamel, c(0xffc28f), pane * 0.88),
                c(0xfff1cd),
                0.79 * strip,
            );
        }
        if r > 141. || r < 118. {
            return c(0x111326);
        }
        let shine = 0.46
            + 0.24 * (3. * angle).sin()
            + 0.17 * (angle * 7.).cos()
            + 0.07 * grain
            + 0.04 * (3. * r).sin();
        let raised = if r > 138. || r < 120. {
            0.33
        } else if r < 123. || r > 135. {
            -0.23
        } else {
            0.
        };
        let s = grad(0x19182c, 0xedcfa4, shine + raised);
        mix(s, c(0xff9171), 0.29 * light + 0.21 * ease(-36., -124., v))
    });
    for (j, x) in [175., 510., 845.].into_iter().enumerate() {
        p.rect(x - 164., 119., 328., 2., 0xac7a62);
        p.rect(x - 164., 171., 328., 3., 0x896155);
        p.rect(x - 152., 132., 38., 24., 0xcba778);
        p.text(x - 141., 135., ["1", "2", "3"][j], 3.7, 0x362333);
        for i in 0..4 {
            p.boxa(
                x - 94.,
                130. + 8. * i as f32,
                32. + rnd(i) * 37.,
                2.8,
                0xf5c1a0,
                0.69,
            );
        }
        for (r, ink) in [
            (23., 0x101223),
            (19., 0xcc9d71),
            (16., 0x363140),
            (12., 0x171427),
        ] {
            p.oval(x + 11., 145., r, r, ink);
        }
        p.line(
            (x + 11., 145.),
            rot(x + 11., 145., 14., j as f32 - 2.6),
            2.7,
            0xffdbad,
        );
        p.fade(x + 105., 122., 44., 62., 0xdbc29a, 0x69545b);
        p.rect(x + 112., 128., 30., 18., 0x261e2b);
        p.text(x + 118., 131., "25", 2., 0xffde9d);
        p.rect(x + 115., 151., 23., 25., 0x261b2b);
        p.fade(x + 117., 155., 19., 14., 0xd8b38f, 0x97837a);
        p.fade(x + 132., 289., 19., 64., 0xa89379, 0x423749);
        for y in [296., 343.] {
            p.oval(x + 141., y, 3., 3., 0x292230);
        }
        for k in 0..4 {
            p.boxa(x - 141., 475. + k as f32 * 6., 278., 2.4, 0x070d1d, 0.77);
        }
    }
    for y in [110., 507., 543.] {
        p.fade(0., y, 1020., 6., 0xb18a70, 0x291e2a);
    }
    p.glow(200., 80., 380., 105., 0xf56b55, 0.26);
}

pub(super) fn run(p: &mut Art, t: f32, a: &mut Art, base: &Art) {
    a.px.copy_from_slice(&base.px);
    laundry::spin(a, t);
    for (j, x) in [175., 510., 845.].into_iter().enumerate() {
        let stop = [8., 12.5, 23.][j];
        let on = ease(stop, stop - 0.6, t);
        a.glow(x + 69., 144., 25., 23., 0xff6441, 0.62 * on);
        a.egg(x + 69., 144., 4., 4., 0., 0xffb565, on);
        a.area(x - 114., 207., x + 114., 435., |u, v, b| {
            let dx = u - x;
            let dy = v - 321.;
            let r = dx * dx + dy * dy;
            if r > 110. * 110. {
                return base.at(u, v);
            }
            let glass = base.at(u, v);
            let reflection = 0.33 * ease(47., -63., dy) + 0.045;
            let light = ease(36., 7., (dx + dy * 0.39 + 62. - 38. * j as f32).abs());
            let col = mix(b, glass, reflection);
            let sky = mix(col, c(0xffac82), light * 0.18);
            mul(
                sky,
                0.985 + 0.076 * hash(u as i32, v as i32) - 0.52 * ease(9520., 12310., r),
            )
        });
        // Condensation clings to the fixed glass. Each drop gathers, breaks
        // free, then runs to the lower gasket along its own path.
        for i in 0..154 {
            let seed = i + 397 * j as i32;
            let period = 2.3 + 6.9 * hash(seed, 17);
            let cycle = t / period + rnd(seed);
            let key = cycle.floor() as i32;
            let age = cycle.fract();
            let x0 = (hash(seed, key + 31) - 0.5) * 191.;
            let span = (101. * 101. - x0 * x0).sqrt();
            let start = span * (hash(seed, key + 7) * 1.25 - 0.97);
            let mass = hash(seed, 18);
            let fall = ease(0.17 + 0.37 * (1. - mass), 1., age);
            let dx = x0 + 2.7 * (age * 8. + seed as f32).sin() * fall;
            let dy = lerp(start, span, fall * fall);
            let size = (0.82 + 2.42 * mass.powi(3)) * ease(0., 0.16, age) * ease(1., 0.945, age);
            let streak = (span - start) * fall * fall * (1. - fall) * 0.56;
            let (u, v) = (x + dx, 321. + dy);
            if streak > 1. {
                a.stroke((u, v - streak), (u, v), size * 0.87, 0x9dcad3, 0.29);
            }
            a.egg(u, v, size, size * 1.28, 0., 0x0b2433, 0.67);
            a.egg(
                u + 0.19 * size,
                v + 0.46 * size,
                size * 0.79,
                size * 0.51,
                0.,
                0x9edce4,
                0.66,
            );
            a.egg(
                u - 0.27 * size,
                v - 0.62 * size,
                size * 0.52,
                size * 0.38,
                0.,
                0xfff6de,
                0.86,
            );
        }
        a.arc(x, 321., 107., 107., 3.55, 4.59, 2.6, 0xffe1bb);
        a.fade(x - 147., 312., 54., 17., 0xd6ac87, 0x54475a);
        a.oval(x - 136., 321., 4., 4., 0x271e2d);
    }
    let q = ease(0.45, 11., t);
    let zoom = 1. + 1.72 * (1. - q);
    p.all(|x, y, _| {
        let u = 510. + (x - 510.) / zoom;
        let v = 300. + (y - 300.) / zoom - 15. * (1. - q);
        let b = a.at(u, v);
        mul(
            b,
            1.04 - 0.2 * ((x - 510.) / 510.).powi(2) + 0.087 * (hash(x as i32, y as i32) - 0.5),
        )
    });
}
