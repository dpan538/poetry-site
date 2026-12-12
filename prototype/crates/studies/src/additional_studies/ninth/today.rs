use super::*;
// The lit window in the steel and the skylight in the water share a dawn.
pub(super) fn bedside(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x345270, 0x172736);
    p.fade(536., 0., 484., 287., 0x6689a2, 0xe8cca9);
    for u in [562., 840., 995.] {
        p.rect(u, 0., 18., 295., 0x192336);
        p.rect(u + 18., 0., 4., 295., 0xd8d2bf);
    }
    p.rect(500., 113., 520., 11., 0x2c3a51);
    p.fade(0., 0., 200., 280., 0x314762, 0x54637d);
    for i in 0..10 {
        let x = i as f32 * 27.;
        p.egg(
            x,
            65.,
            19.,
            240.,
            0.09,
            if i % 2 == 0 { 0x273548 } else { 0xa3bbc0 },
            0.45,
        )
    }
    // The folded sheet is behind the bedside table. Low, irregular creases
    // catch the morning light, and the back edge of the tabletop masks it.
    p.area(0., 92., 678., 270., |x, y, b| {
        let fold = 136.
            + 36. * noise(0.008 * x, 4.)
            + 10. * (0.013 * x).sin()
            + 0.00041 * (x - 294.).powi(2);
        if y < fold {
            return b;
        }
        let u = x * 0.024 - y * 0.043;
        let v = y - fold;
        let shade = 0.19 * noise(0.051 * x, 0.027 * y)
            + 0.21 * noise(u, 0.32)
            + 0.19 * ease(58., 1., v)
            + 0.26 * ease(0.08, 0.98, noise(x * 0.012, y * 0.03));
        let crease = ease(
            9.,
            0.,
            (y - 210. + x * 0.066 - 9. * noise(x * 0.018, 36.)).abs(),
        );
        grad(0x30405a, 0xffeee0, shade - 0.31 * crease)
    });
    soften(p, 9.);
    soften(p, 7.);
    p.fade(0., 215., 1020., 385., 0x83615c, 0x4e3434);
    p.area(0., 215., 1020., 600., |x, y, b| {
        let q = y + x * 0.028 + 5. * noise(x * 0.003, y * 0.029);
        let wood = noise(x * 0.004, q * 0.36) + 0.55 * noise(x * 0.015, q * 0.9);
        mul(b, 0.77 + 0.31 * wood)
    });
    p.glow(833., 322., 422., 204., 0xf7cb87, 0.57);
    p.veil(
        &[(0., 389.), (238., 357.), (308., 528.), (0., 588.)],
        0x181e2e,
        0.65,
    );
    p.poly(
        &[(0., 353.), (211., 331.), (290., 505.), (0., 555.)],
        0x363941,
    );
    for j in 0..16 {
        let y = j as f32 * 1.65;
        p.poly(
            &[
                (0., 353. - y),
                (209., 331. - y),
                (282., 499. - y),
                (0., 549. - y),
            ],
            if j % 3 == 0 { 0x978372 } else { 0xddcaaa },
        );
    }
    p.poly(
        &[(0., 320.), (211., 301.), (289., 474.), (0., 524.)],
        0x294b4c,
    );
    path(
        p,
        &[(0., 333.), (199., 313.), (267., 465.), (0., 509.)],
        2.,
        0xd7ad6c,
        0.83,
    );
    for a in [0., 18., 40.] {
        p.line((19., 397. + a), (167. - a, 381. + a), 3., 0x9c895d)
    }

    vessel(p);
}

// Tilted view into a rolled steel rim. The near side masks both the
// meniscus and the lower part of the window reflected in the water.
const CX: f32 = 504.;
const LIP: f32 = 142.;
const RADIUS: f32 = 151.;
const RY: f32 = 70.;
const SURFACE: f32 = LIP + 19.;
const OFFSET: Pt = (19., 13.);
const TOUCH: f32 = 4.75;
const IMPACT: Pt = (CX + OFFSET.0, SURFACE + OFFSET.1 * RY / RADIUS);

fn inside(u: f32, y: f32) -> bool {
    (u / 154.).powi(2) + ((y - LIP) / 72.4).powi(2) < 1.
}

fn vessel(p: &mut Art) {
    for i in 0..16 {
        let q = i as f32 / 16.;
        p.egg(
            388. - q * 15.,
            495.,
            218. + q * 53.,
            54. + q * 31.,
            -0.113,
            0x151525,
            0.052,
        );
    }
    p.glow(CX - 15., 481., 203., 103., 0x130e17, 0.81);
    p.oval(CX, 478., 152., 81., 0x151722);
    // Flat bent strap with short welds. It meets the wall at two different
    // heights, but stays well clear of the rim and the table.
    let handle = |p: &mut Art, dx: f32, dy: f32, w: f32, col: u32| {
        let k = |x, y| (x + dx, y + dy);
        p.curve(k(648., 213.), k(780., 168.), k(766., 290.), w, col);
        p.curve(k(766., 290.), k(755., 391.), k(641., 413.), w, col)
    };
    handle(p, 0., 0., 25., 0x131d29);
    handle(p, 1., 0., 20., 0x445661);
    handle(p, 2., -3., 14., 0x97a09c);
    handle(p, 4., -5., 6.1, 0xede0c5);
    handle(p, -4., 1., 3., 0x1e2c41);
    p.glow(746., 217., 41., 29., 0xffefa8, 0.58);
    p.glow(729., 373., 39., 24., 0xc3d3de, 0.33);

    p.area(326., LIP, 686., 562., |x, y, b| {
        let u = (x - CX) / (166. - (y - LIP) * 0.047);
        if u.abs() > 1. {
            return b;
        }
        let d = (1. - u * u).sqrt();
        let bottom = y - 474. - 81. * d;
        if bottom > 0. {
            return b;
        }
        let v = (y - LIP - 77. * d) / 336.;
        let dirt = noise(x * 0.031, (y - 77. * d) * 0.8);
        let a = u.asin() + 0.005 * dirt;
        let column = |at: f32, w: f32| ease(w, 0., (a - at - 0.03 * v).abs());
        let dark = grad(
            0x1e2939,
            0x788693,
            0.6 + 0.087 * (a * 9.3).sin() + 0.19 * dirt,
        );
        let day = 0.21 + 0.71 * column(0.72, 0.74) + 0.33 * column(-0.84, 0.49);
        let mut metal = mix(dark, c(0xcfd8d9), day);
        metal = mix(
            metal,
            c(0x152536),
            0.66 * column(-0.29, 0.71) + 0.47 * column(1.13, 0.185),
        );
        metal = mix(
            metal,
            c(0xe0cdb7),
            0.53 * ease(0.26, 0.65, v) * ease(0.89, 0.38, u.abs()),
        );
        metal = mix(
            metal,
            c(0xfff4dd),
            0.63 * column(0.52, 0.39) + 0.73 * column(-1.23, 0.14),
        );
        for m in [-1.34, -0.88, -0.43, 0.34, 0.81, 1.31] {
            metal = mix(metal, c(0xfaf8ec), column(m, 0.031) * (0.71 - 0.32 * v))
        }
        let brush = 0.12 * noise(a * 17., (y - 78. * d) * 1.48) + 0.066 * dirt;
        let foot = ease(-17., -3., bottom);
        let hem = ease(2.7, 0.5, (bottom + 8.).abs());
        let steel = mix(metal, c(0x18202a), 0.63 * foot);
        let edge = mix(steel, c(0xe6ddce), hem * 0.58);
        mul(
            edge,
            (0.964 - 0.16 * v + brush) * (1. - 0.24 * ease(0.131, 0.012, v)),
        )
    });
    // The lip is a separate roll, bright on the inside at the far side.
    for (r, h, col) in [
        (170., 81., 0x203040),
        (168.6, 79.8, 0xe7e2d9),
        (165., 78.2, 0x566373),
        (161.5, 75.8, 0xf5ecd1),
        (158., 74.2, 0x253342),
    ] {
        p.oval(CX, LIP, r, h, col)
    }
    p.area(CX - 156., LIP - 74., CX + 156., LIP + 74., |x, y, b| {
        let k = (x - CX) / 155.;
        let h = (y - LIP) / 73.;
        if k * k + h * h > 1. {
            return b;
        }
        let glow =
            0.87 * ease(0.43, 0., (k + 0.47).abs()) + 0.57 * ease(0.19, 0., (k - 0.62).abs());
        let metal = grad(0x192737, 0xe5d6b7, 0.14 + 0.26 * (k * 9.).cos() + glow);
        mul(
            metal,
            0.77 + 0.33 * noise(x * 0.024, (y - 34. * k * k) * 0.97),
        )
    });
    p.arc(CX, LIP, 167., 79., 0.19, 1.23, 2.4, 0xffffff);
    p.arc(CX, LIP, 162., 76., PI + 0.33, 4.78, 2.3, 0xfcf6dc);
    p.arc(CX, LIP, 164., 77., 1.24, 2.76, 3.8, 0xd4e4e6);
    p.arc(CX, SURFACE, RADIUS + 1., RY + 1.6, PI, TAU, 2., 0xbbc5c6);
}

fn gradient(u: f32, v: f32, age: f32) -> Pt {
    if age <= 0. || age > 6.3 {
        return (0., 0.);
    }
    let (sx, sy) = OFFSET;
    let (x, y) = (u - sx, v - sy);
    let r = x.hypot(y).max(0.001);
    let packet = |d: f32| {
        let z = d - 103. * age;
        let envelope = ease(-156., -39., z) * ease(28., -14., z);
        let atten = 1. / (1. + 0.0037 * d + 0.084 * age * age);
        let phase = z * (0.147 + 0.00024 * z);
        envelope
            * atten
            * (phase.sin() + 0.12 * (phase * 1.67).cos())
            * ease(0., 0.12, age)
            * ease(6.3, 4.4, age)
    };
    let a = packet(r) / r;
    let ax = u + sx;
    let ay = v + sy;
    let q = ax.hypot(ay).max(0.002);
    let echo = 0.61 * (packet(2. * RADIUS + q) - packet(2. * RADIUS - q)) / q.max(8.);
    (x * a + ax * echo, y * a + ay * echo)
}
pub(super) fn ripple(p: &mut Art, _: &Art, t: f32) {
    let sun = ease(3.3, 12.6, t);
    p.all(|x, y, b| {
        let lit = ease(371. + sun * 319., 520. + sun * 319., x + 0.85 * y);
        let morning = [b[0] * 1.15, b[1] * 1.04, b[2] * 0.93];
        let night = [0.38 * b[0], 0.57 * b[1], 0.81 * b[2] + 0.045];
        mix(night, morning, sun * (1. - lit * 0.35))
    });
    p.glow(870., 64., 361., 252., 0xffdaa0, 0.62 * sun);
    let age = t - TOUCH;
    let sky = grad(0x112343, 0x85b9cf, sun);
    let light = grad(0x477390, 0xffda99, sun);
    // Perspective foreshortening is removed before evaluating the travelling wave.
    p.area(
        CX - 154.,
        SURFACE - 71.,
        CX + 154.,
        SURFACE + 71.,
        |x, y, b| {
            let u = x - CX;
            let v = (y - SURFACE) * RADIUS / RY;
            let r2 = u * u + v * v;
            if r2 > RADIUS * RADIUS || !inside(u, y) {
                return b;
            }
            let (gx, gy) = gradient(u, v, age);
            let a = u + 57. * gx;
            let d = v + 107. * gy;
            let mut col = mix(sky, light, ease(-134., 166., d));
            let moon = (a - 16. + 3.7 * t).powi(2) + (d + 8. + t * 2.1).powi(2) * 0.26;
            let lit = ease(1380., 1170., moon)
                * ease(
                    2080.,
                    2530.,
                    (a + 4. + 3.7 * t).powi(2) + (d + 32. + t * 2.1).powi(2) * 0.26,
                );
            col = mix(
                col,
                c(0xffedbb),
                ease(10., 6., t) * (0.31 * ease(16500., 0., moon) + 0.93 * lit),
            );
            col = mix(
                col,
                c(0x254254),
                0.71 * ease(15., 9., (a + d * 0.18 - 99.).abs()),
            );
            col = mix(col, c(0xe4f9ff), 0.44 * ease(0.17, 0.65, gy));
            col = mul(col, 1. - 0.18 * ease(-0.19, -0.71, gy));
            mix(col, c(0x13273a), 0.81 * ease(19580., 23700., r2))
        },
    );
    let (x0, y0) = IMPACT;
    if (-0.47..0.).contains(&age) {
        let y = y0 - 8.4 - 227. * (1. - ((age + 0.47) / 0.47).powi(2));
        let echo = y0 + 0.75 * (y0 - y);
        if echo < 212. {
            let k = ease(212., 166., echo);
            p.egg(x0, echo, 5.75, 5.1, 0.01, 0x172737, 0.81 * k);
            p.egg(x0 - 2.33, echo + 1.6, 2., 2.1, 0.01, 0xffedcd, 0.74 * k)
        }
        p.egg(x0, y, 6.5, 8.5, 0., 0x162d46, 0.92);
        p.egg(x0 + 0.34, y + 1.2, 5.2, 6., 0., 0x9dccdf, 0.84);
        p.egg(x0 + 1., y + 4., 4.2, 2.8, -0.19, 0xf1db98, 0.9);
        p.oval(x0 - 2.9, y - 4.2, 2.1, 2.4, 0xffffe7)
    }
    if (0.0..0.5).contains(&age) {
        let r = 6. + age * 96.;
        let h = 20. * ease(0., 0.061, age) * ease(0.245, 0.093, age);
        let crown = ease(0.24, 0.083, age);
        p.egg(x0, y0, r, r * 0.4, 0., 0x183853, 0.58 * crown);
        for j in 0..19 {
            let a = j as f32 * TAU / 19.;
            let (sn, cs) = a.sin_cos();
            let x = x0 + r * cs;
            let y = y0 + r * 0.42 * sn;
            p.stroke(
                (x, y),
                (x + r * 0.21 * cs, y - h * (0.58 + 0.48 * rnd(j))),
                2.1,
                if sn > 0. { 0xe9e6cb } else { 0x91cbdf },
                crown * 0.87,
            )
        }
        let jet = 27. * ease(0.052, 0.175, age) * ease(0.35, 0.191, age);
        if jet > 0. {
            let tip = (x0 + 2.3, y0 - jet);
            taper(
                p,
                (x0, y0),
                (x0 + 1.12, y0 - jet * 0.4),
                tip,
                10.,
                3.1,
                0x8daeba,
            );
            p.egg(tip.0, tip.1, 2.47, 3.1, 0.07, 0xe8e8cb, 0.81)
        }
        for i in 0..10 {
            let vel = 96. + rnd(i) * 110.;
            let a = TAU * rnd(i + 10);
            let x = x0 + age * a.cos() * 121.;
            let base = y0 + age * a.sin() * 50.;
            let y = base - vel * age + 475. * age * age;
            if y < base {
                p.egg(x, y, 1.3, 2.21, 0.3 * (age - 0.16), 0xffefc8, 0.93)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_return_wave_from_the_near_wall_arrives_first() {
        assert_eq!(gradient(19., 13., -0.02), (0., 0.));
        // At the same time the front has touched the right bank, but
        // there can be no disturbance yet on the far side.
        let near = gradient(148., 13., 1.35);
        let far = gradient(-148., -13., 1.35);
        assert!(near.0.abs() > 0.01);
        assert_eq!(far, (0., 0.));
        assert_eq!(gradient(135., 13., 0.53), (0., 0.));
        assert_eq!(gradient(96., 88., 6.31), (0., 0.));
    }
}
