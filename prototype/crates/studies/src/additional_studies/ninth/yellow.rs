use super::figure::*;
use super::*;
fn grove(p: &mut Art, x: f32, y: f32, r: f32, seed: i32) {
    let colors = [0x142932, 0x243f41, 0x435f50, 0x76845d, 0xc0ad73];
    spray(p, x, y, r, seed + 7, colors);
    for j in 0..290 {
        let d = hash(seed, j + 61).sqrt();
        let a = hash(seed - 181, j) * TAU;
        let (u, v) = rot(x, y, r * d, a);
        let sun = (x - u + y - v) * 0.58 / r;
        let k = (1.68 + sun * 1.72 + hash(seed, j + 17) * 1.6) as usize;
        p.egg(
            u,
            y + 0.69 * (v - y),
            1. + r * rnd(j) * 0.064,
            1. + r * 0.019,
            a,
            colors[k.min(4)],
            0.61,
        )
    }
}
pub(super) fn park(p: &mut Art) {
    p.area(0., 0., 1020., 280., |x, y, _| {
        let k = (y + 17. * noise(x * 0.004, y * 0.012) - x * 0.036) * 0.089;
        let cl = 0.53 * noise(x * 0.0035, k * 0.32)
            + 0.28 * noise(x * 0.011, k)
            + 0.19 * noise(x * 0.032, k * 2.7);
        let sky = grad(0x596887, 0xffac86, ease(-43., 173., y));
        let sunset = grad(0x644d6a, 0xffb899, ease(13., 103., y));
        let sh = mix(sky, sunset, ease(0.38, 0.62, cl));
        let r = (x - 253.).hypot(y - 88.);
        let sh = mix(sh, c(0xffc48c), 0.76 * ease(243., 21., r));
        let sh = mix(sh, c(0xfff0cc), 0.86 * ease(84., 14., r));
        mix(sh, c(0xfff5dc), ease(31., 29., r) * ease(0.76, 0.52, cl))
    });
    ridge(p, 270., 86., 3., 0x9e7475);
    ridge(p, 279., 54., 16., 0x554958);
    for i in 0..27 {
        let x = i as f32 * 42.;
        let r = 44. + rnd(i) * 66.;
        let gap = ease(155., 22., (x - 253.).abs());
        grove(
            p,
            x,
            198. - rnd(i + 83) * 46. + gap * 41.,
            r * (1. - 0.42 * gap),
            i,
        )
    }
    p.glow(249., 137., 189., 172., 0xffad6a, 0.39);
    p.rect(429., 154., 376., 107., 0x372620);
    for j in 0..8 {
        let x = 437. + j as f32 * 49.;
        p.fade(x, 173., 43., 82., 0x281f2b, 0x986047);
        p.rect(x, 171., 7., 90., 0x7e2d18);
        p.rect(x, 171., 1.7, 88., 0xfdbd54);
        for k in 1..5 {
            p.rect(x + 8. * k as f32, 178., 1.7, 61., 0x572c22)
        }
        p.stroke((x + 12., 211.), (x + 45., 211.), 2.46, 0x271c23, 0.93);
        for y in [182., 188., 219.] {
            p.boxa(x + 9., y, 37., 1.4, 0x1e202b, 0.74)
        }
        p.glow(x + 26., 198., 25., 24., 0xff9d29, 0.57 + rnd(j) * 0.32);
        p.oval(x + 26., 193., 8., 11., 0xba3f21);
        p.egg(x + 25., 193., 6.2, 10., 0., 0xff9629, 0.92);
        p.oval(x + 26., 204., 4., 1.7, 0x6c3426);
        p.line((x + 26., 206.), (x + 26., 212.), 1., 0xf45922);
        p.stroke((x + 22., 189.), (x + 22., 195.), 1.84, 0xffdc67, 0.88);
        p.line((x + 7., 234.), (x + 47., 234.), 3., 0x692b21);
        p.line((x + 8., 228.), (x + 46., 228.), 2.25, 0x7c3924);
        p.line((x + 26., 172.), (x + 26., 184.), 1.5, 0x281c16)
    }
    p.rect(407., 247., 421., 13., 0x955338);
    p.rect(396., 259., 441., 7., 0x41252a);
    for (i, w) in [(0., 224.), (1., 143.)] {
        let y = 161. - i * 50.;
        let eave = |q: f32| (620. + w * q, y - 33. * q.powi(4));
        let ridge = |q: f32| (620. + w * q * 0.32, y - 64. - 10. * q.powi(4));
        for k in -100..100 {
            let q = k as f32 / 100.;
            let (a, b) = (ridge(q), eave(q));
            p.line(
                a,
                b,
                w * 0.017,
                if k % 4 == 0 { 0x58777a } else { 0x183d44 },
            );
            p.line(b, (b.0, b.1 + 10.), 3., 0x421f1a);
            p.oval(b.0, b.1, 1.7, 2.5, 0xaf8a5c)
        }
        // Glazed half-rounds, transverse tile courses, and the deep
        // wooden brackets below the upturned tips.
        for j in 1..8 {
            let v = j as f32 / 8.;
            let mut last = point(ridge(-1.), eave(-1.), v);
            for k in 1..=34 {
                let u = k as f32 / 17. - 1.;
                let next = point(ridge(u), eave(u), v);
                p.stroke(last, next, 1.42, 0x0d2935, 0.7);
                p.stroke(
                    shift(last, 0., 1.8),
                    shift(next, 0., 1.8),
                    0.9,
                    0xc8be9f,
                    0.31 * (1. - u),
                );
                last = next
            }
        }
        for j in -9..=9 {
            let u = j as f32 / 9.84;
            let (x, y) = eave(u);
            p.line((x, y + 3.), (x, y + 11.), 4.73, 0x463031);
            p.line((x - 4., y + 6.), (x + 4., y + 6.), 1.79, 0xd18c55);
        }
        for sign in [-1., 1.] {
            let a = eave(sign);
            let b = ridge(sign);
            taper(
                p,
                a,
                (a.0 + sign * 16., a.1 - 13.),
                (a.0 + sign * 19., a.1 - 28.),
                7.,
                0.7,
                0x253642,
            );
            p.line(b, a, 5., 0x193730);
        }
        p.line(ridge(-1.), ridge(1.), 6., 0x325b45)
    }
    // A few indistinct diners behind the horizontal balustrade.
    for i in [0, 2, 3, 6] {
        let x = 454. + 49. * i as f32;
        p.oval(x, 218., 5., 6., 0x271d25);
        p.egg(x - 1., 231., 9., 10., -0.12, 0x261d22, 0.95);
    }
    for i in 0..35 {
        let x = 419. + i as f32 * 11.7;
        p.rect(x, 233., 2.55, 15., 0x261e28);
        p.rect(x, 237., 1.13, 11., 0xc68451)
    }
    p.rect(417., 231., 401., 3.2, 0x351e24);
    p.rect(417., 230., 401., 1.25, 0xf5ab69);
    p.area(392., 24., 852., 245., |x, y, b| {
        let lit = ease(826., 434., x);
        let dust = noise(0.27 * x, y * 0.29);
        mix(
            mul(b, 0.86 + 0.18 * dust + 0.09 * lit),
            c(0xffad74),
            0.083 * lit,
        )
    });
    for i in 0..29 {
        let x = rnd(i + 211) * 1020.;
        if x < 440. || x > 807. {
            grove(p, x, 241., 28. + 70. * rnd(i + 78), 120 + i)
        }
    }
    for i in 0..20 {
        let x = rnd(i + 956) * 1020.;
        if !(423.0..817.).contains(&x) {
            spray(
                p,
                x,
                241. - rnd(i + 28) * 36.,
                21. + rnd(45 + i) * 53.,
                50 + i,
                [0x11232a, 0x193536, 0x345248, 0x6e7c56, 0xba9463],
            );
        }
    }
    p.rect(0., 259., 1020., 15., 0x44333b);
    p.rect(0., 270., 1020., 9., 0x241d29);
    p.rect(0., 277., 1020., 3., 0xba7a5a);
    for i in 0..170 {
        let x = rnd(811 + i) * 1020.;
        p.stroke((x, 271.), (x + 4., 265. - 13. * rnd(i)), 2., 0x3b4227, 0.78)
    }
}
fn tea(p: &mut Art, x: f32, y: f32) {
    let bottom = y + 136.;
    // The shadow extends from the foot away from the low western light.
    for i in 0..13 {
        let q = i as f32 / 12.;
        p.egg(
            x + 107.,
            bottom + 4.,
            154. + 35. * q,
            17. + 14. * q,
            0.072,
            0x271826,
            0.061,
        );
    }
    p.glow(x, bottom + 2., 95., 33., 0x211522, 0.83);
    p.egg(x, bottom + 1., 62., 20., 0., 0x211520, 0.85);
    p.area(x - 90., y, x + 89., bottom + 23., |u, v, b| {
        let mut z = (v - y) / 136.;
        let mut a = (u - x) / (85. - z * 25.);
        for _ in 0..2 {
            z = (v - y - (1. - a * a).max(0.).sqrt() * (25. - z * 6.)) / 136.;
            a = (u - x) / (85. - 25. * z);
        }
        let body = grad(0x837270, 0xffefdd, 0.69 - 0.63 * a - 0.44 * a * a);
        let stripe = ease(0.275, 0.286, z) * ease(0.69, 0.682, z);
        let side = grad(0x8c766a, 0xe2c9ad, 0.6 - 0.7 * a - 0.08 * (39. * a).sin());
        let mut paper = mix(body, side, stripe);
        let sun = ease(0.23, 0.0, (a + 0.81).abs());
        paper = mix(paper, c(0xffda89), 0.34 * sun);
        let seam = ease(0.025, 0.002, (a - 0.63).abs());
        let edge = ease(0.014, 0.0, (z - 0.956).abs());
        let shadow = 1. - 0.13 * seam * (1. - stripe) - 0.28 * edge - 0.23 * ease(0.088, 0.011, z);
        let contact = mix(
            b,
            mul(paper, shadow * (0.96 + 0.09 * noise(u * 0.44, v * 0.35))),
            ease(1.015, 0.99, a.abs()) * ease(1.004, 0.989, z),
        );
        contact
    });
    p.oval(x, y, 88., 27., 0x874633);
    p.oval(x, y - 1.75, 88., 26., 0xf9e4cb);
    p.oval(x, y - 2., 84., 23., 0x876b6a);
    // A half-full cup hides the near edge of the surface behind the lip.
    p.area(x - 84., y - 25., x + 84., y + 22., |u, v, b| {
        let a = (u - x) / 84.;
        let q = (v - y + 2.) / 23.;
        let k = a * a + q * q;
        let inside = ease(1., 0.943, k);
        let shade = grad(0x74515c, 0xe4c6a9, 0.53 + 0.41 * a - 0.52 * q);
        let z = (u - x) / 80.;
        let down = (v - y - 21.) / 24.;
        let edge = down * down + z * z;
        let tea = grad(
            0x32182d,
            0x983e59,
            0.28 + 0.63 * ease(0.96, 0., (z + 0.21).abs()) + 0.08 * down,
        );
        let fleck = ease(0.07, 0., (edge - 0.941).abs()) * ease(0.42, -0.69, z);
        let drink = mix(tea, c(0xffba64), fleck);
        mix(b, mix(shade, drink, ease(1.05, 0.96, edge)), inside)
    });
    p.arc(x, y - 1.75, 86., 25., 3.24, 5.06, 2.26, 0xffedb9);
    p.arc(x, y - 1.75, 86., 25., 0.12, 2.74, 2.7, 0xffebb3);
    p.arc(x, bottom, 60., 18.5, 0.24, 2.91, 1.66, 0xb87545);
}

fn bird(p: &mut Art, x: f32, y: f32, s: f32, t: f32) {
    let f = Frame::new((x, y), s, 0.018 * (t * 3.3).sin());
    f.shape(
        p,
        &[
            (-29., -8.),
            (-38., -19.),
            (-29., -16.),
            (-9., -18.),
            (11., -14.),
            (20., -21.),
            (31., -15.),
            (30., -5.),
            (23., 0.05),
            (-17., 0.16),
            (-28., -4.),
        ],
        0x362630,
    );
    f.wash(
        p,
        &[
            (-27., -9.),
            (-7., -13.),
            (19., -9.),
            (17., -0.86),
            (-11., 0.48),
        ],
        0xb99874,
        0.87,
    );
    f.shape(
        p,
        &[
            (11., -13.),
            (19., -21.),
            (31., -15.),
            (33., -8.),
            (27., -2.),
            (14., 0.01),
        ],
        0x592828,
    );
    f.shape(
        p,
        &[
            (-32., -15.),
            (-14., -17.),
            (-3., -17.),
            (9., -13.),
            (12., -8.),
            (-9., -6.),
            (-18., -8.),
        ],
        0x846044,
    );
    f.veil(
        p,
        &[(-24., -12.), (-2., -10.), (-4., -7.8), (-19., -10.)],
        0x223245,
        0.93,
    );
    f.line(p, (-20., -10.), (-4., -7.), 0.91, 0xe6b475, 0.88);
    f.line(p, (-35., -17.), (-12., -17.), 1.22, 0xffc466, 0.93);
    let dip = ease(0.59, 0., (t - 3.79).abs()) + 0.83 * ease(0.6, 0., (t - 9.77).abs());
    let neck = f.at(20., -14.);
    let head = f.at(23. + dip * 8., -24. + dip * 7. + 0.77 * (t * 3.3).sin());
    p.line(neck, head, 13. * s, 0x172d2d);
    let h = Frame::new(head, s, 0.68 * dip + 0.028 * (t * 3.).sin());
    h.shape(
        p,
        &[
            (-10., -1.),
            (-8., -7.),
            (-2., -10.),
            (6., -9.),
            (11., -3.),
            (9., 3.),
            (3., 8.),
            (-9., 7.),
        ],
        0x103535,
    );
    h.wash(
        p,
        &[(-10., 1.), (-8., -6.), (-2., -9.), (3., -8.), (-5., -4.)],
        0x80a868,
        0.86,
    );
    h.shape(
        p,
        &[
            (8., -1.),
            (16., 1.),
            (24., 2.),
            (22., 4.),
            (15., 5.),
            (9., 4.),
        ],
        0xee9e35,
    );
    h.line(p, (11., 3.), (23., 3.), 0.8, 0x996029, 0.94);
    h.spot(p, 5., -3., 1.9, 1.9, 0x0d101d, 0.94);
    h.spot(p, 5.1, -3.7, 0.98, 0.89, 0xffdf8e, 0.94);
    f.line(p, (14., -15.), (24., -14.), 1.7, 0xffeabc, 0.97);
    f.line(p, (-24., -1.2), (22., -0.9), 1.2, 0x372624, 0.83);
}
fn level(t: f32) -> f32 {
    399. - t * 4. + 5. * (0.66 * t).sin()
}
fn wake(x: f32, y: f32, t: f32) -> f32 {
    let trail = 83. + t * 50. - x;
    if !(-18.0..344.).contains(&trail) {
        return 0.;
    }
    let age = trail / 50.;
    // Water that the bird crossed earlier belongs to its old course.
    let across = y - level(t - age);
    let width = across.abs() - 5. - 0.139 * trail;
    let k = ease(-16., 21., trail) * ease(340., 30., trail);
    let flank = (width * 0.66 - 0.16 * t).cos() * ease(19., 0., width.abs());
    let churn = ease(14., 1., across.abs()) * (trail * 0.146 + 1.6 * t).sin();
    k * (flank * 0.88 + churn * 0.31)
}

pub(super) fn drift(p: &mut Art, base: &Art, t: f32) {
    let reveal = ease(5.5, 11.44, t);
    let tilt = reveal * 263.;
    let duck = 82. + t * 50.;
    let height = level(t) + 0.85 * (3.3 * t).sin();
    let y = height - tilt;
    let s = ((height - 215.) / 184.).clamp(0.6, 1.04);
    p.all(|x, sy, _| {
        let y = sy + tilt;
        if y <= 280. {
            return base.at(x, y);
        }
        let z = (y - 280.) / 384.;
        let r = 1. + z * 1.36;
        let u = x / r;
        let v = 388. * r.ln();
        let crest = wake(x, y, t);
        let wave = 0.22 * (u * 0.061 + v * 0.425 - t * 2.3).sin()
            + 0.14 * (x * 0.03 - v * 0.181 + t * 1.7).cos()
            + 0.85 * (noise(x * 0.023, v * 0.237 + t * 0.68) - 0.5)
            + 0.56 * (noise(x * 0.008, v * 0.09 - t * 0.56) - 0.5)
            + 0.64 * crest;
        let offset = noise(x * 0.021 + t * 0.56, v * 0.32) - 0.5;
        let src = base.at(
            x + wave * 3.2 + offset * 3.,
            (280. - (y - 280.) + wave * (6. + z * 22.)).max(0.),
        );
        let shade = mix(
            mul(src, 0.76),
            c(0x23415a),
            0.24 + 0.67 * ease(0.082, 1.27, z),
        );
        let scatter = (x - 253. + wave * (59. + 73. * z) + offset * 46.).abs();
        let sun = ease(39. + z * 94., 2., scatter);
        let gold = mix(
            shade,
            c(0xff8751),
            sun * (0.34 + 0.3 * noise(u * 0.04, v * 0.56)),
        );
        let glint = ease(0.34, 0.76, wave + 0.24 * offset);
        mix(
            gold,
            c(0xffe4be),
            glint * (0.113 + sun * 0.79)
                + sun * 0.34 * ease(0.24, 0.028, wave.abs())
                + 0.25 * crest.max(0.),
        )
    });
    let still = p.clone();
    bird(p, duck, y, s, t);
    let direct = p.clone();
    p.area(duck - 61., y, duck + 60., y + 43., |x, b, under| {
        let d = b - y;
        let shade = still.at(x, b);
        let ripple = (noise(0.078 * x, 0.61 * d + t * 0.96) - 0.5) * 2.;
        let du = ripple * (1. + 0.23 * d);
        let v = y - d * 1.16 + 1.37 * ripple;
        let color = direct.at(x + du, v);
        let bg = still.at(x + du, v);
        let alpha = (color[0] - bg[0]).abs() + (color[1] - bg[1]).abs() + (color[2] - bg[2]).abs();
        let ink = mix(
            shade,
            c(0x111e24),
            0.45 * ease(8., 0.3, d) * ease(40. * s, 22. * s, (x - duck).abs()),
        );
        mix(
            mix(under, ink, ease(0., 1.3, d)),
            color,
            ease(0.024, 0.38, alpha) * 0.72 * ease(42. * s, 4., d),
        )
    });
    p.arc(duck, y - 0.56, 36. * s, 4.1 * s, 0.31, 2.7, 1.24, 0xf2c46f);
    p.arc(
        duck - 11.,
        y - 0.9,
        53. * s,
        6.1 * s,
        0.38,
        1.33,
        1.09,
        0xe49e55,
    );
    let focus = ease(7.7, 11.3, t);
    if focus > 0. {
        soften(p, focus * 6.9);
        soften(p, focus * 3.7)
    }
    // Tracking back over the table gives the foreground twice the angular
    // motion of the far bank. Neither prop slides relative to the wood.
    let top = 390. + (1. - reveal) * 513.;
    if top > 898. {
        return;
    }
    p.area(0., top, 1020., 600., |x, v, b| {
        let y = v - top;
        let wood = y + 1.57 * (0.016 * x).sin() + 0.016 * x;
        let grain = noise(x * 0.004, wood * 0.38) + 0.42 * noise(0.013 * x, wood * 0.87);
        let seam = ease(2.4, 0.51, y.rem_euclid(73.));
        let western = ease(515., 0., (x - 0.67 * y - 187.).abs());
        let shade = 0.19 * western + 0.114 * noise(0.005 * x, 0.022 * y);
        let oak = grad(0x5c3934, 0xd9a078, 0.11 + 0.39 * grain + shade);
        mix(b, mul(oak, 1. - 0.39 * seam), ease(0., 2., y))
    });
    p.glow(205., top + 92., 277., 240., 0xffcea5, 0.2);
    tea(p, 324., top - 23.);
    coffee(p, 634., top + 132., t);
}

// The glass server has a slightly flared shoulder, a rolled foot and a
// hollow handle. The optical distortion samples the pond and the wood at
// their actual positions behind the glass.
fn coffee(p: &mut Art, x: f32, y: f32, t: f32) {
    let f = Frame::new((x, y), 1., 0.);
    for i in 0..13 {
        let r = i as f32 / 12.;
        p.egg(
            x + 112.,
            y + 7.,
            224. + 22. * r,
            28. + 23. * r,
            0.069,
            0x231828,
            0.052,
        );
    }
    p.glow(x + 9., y + 9., 136., 58., 0x281423, 0.92);
    p.glow(x - 106., y + 13., 70., 17., 0xffb467, 0.55);
    p.egg(x, y, 115., 28.4, 0., 0x170f1c, 0.89);
    let loop_edge = |p: &mut Art, x: f32, y: f32, w: f32, col: u32| {
        let at = |u, v| f.at(x + u, y + v);
        p.curve(at(75., -168.), at(177., -189.), at(176., -100.), w, col);
        p.curve(at(176., -100.), at(176., -40.), at(104., -38.), w, col);
    };
    loop_edge(p, 0., 0., 16.8, 0x40343b);
    loop_edge(p, 0., 0., 13., 0x9ca7a9);
    loop_edge(p, 1., 1., 7., 0x716b69);
    loop_edge(p, 1., -3., 3.7, 0xfdf6e4);
    loop_edge(p, -3., 2., 1.4, 0xeccba3);
    let background = p.clone();
    let radius = |z: f32| 77. + 42. * ease(-187., -13., z) - 4. * ease(-11., 7., z);
    let (release, start, fill) = drop_state(t);
    let level = -49. - fill;
    let impact = t - start;
    let ring = impact * 142.;
    p.area(x - 122., y - 208., x + 122., y + 33., |u, v, b| {
        let z = v - y;
        let width = radius(z);
        let a = (u - x) / width;
        if a.abs() >= 1. {
            return b;
        }
        let d = (1. - a * a).sqrt();
        let base = z - 26. * d;
        if base > 0. {
            return b;
        }
        let n = (z + 198.) / 225.;
        let bent = background.at(
            x + (u - x) * (0.82 - 0.83 * a * a),
            v + 7. + 27. * (1. - d) - 0.08 * (z + 98.),
        );
        let glass = mix(bent, c(0xfde5cb), 0.09 + 0.13 * (2.4 * a).cos());
        let frost = 0.09 + 0.24 * ease(-98., -183., z) * ease(-212., -153., z);
        let clear = mix(glass, c(0xe4ded6), frost);
        let wall =
            0.3 * ease(0.26, 0., d) + 0.49 * ease(-13., -2., base) + 0.33 * ease(0.19, 0.035, n);
        let mut col = mix(clear, c(0x1b1930), wall);
        let r = (u - x) / radius(level);
        let top = (1. - r * r).max(0.).sqrt() * 22.;
        if z >= level - top {
            let surface = (u - x).hypot((z - level) * 4.7);
            let crests = ease(18., 0., (surface - ring).abs()) * ease(0.78, 0.08, impact);
            let amber = ease(1., 0.51, (a + 0.22).abs());
            let liquid = grad(
                0x160d17,
                0x823318,
                0.14 + 0.48 * ease(0.86, 1., a.abs()) + 0.23 * amber,
            );
            let crema = grad(
                0x482325,
                0xd58446,
                0.32 + 0.33 * amber - 0.29 * a + 0.09 * noise(0.24 * u, 0.53 * v),
            );
            let sheen = ease(3.2, 0., (z - level + top).abs()) * 0.64 + 0.56 * crests;
            let surface_color = mix(crema, c(0xffe6af), sheen);
            col = mix(
                surface_color,
                liquid,
                ease(level + top - 0.77, level + top + 1.6, z),
            );
            col = mix(col, c(0xf38b35), 0.44 * ease(-3., 0., base));
        }
        let edge = |at: f32, w: f32| ease(w, 0., (a - at).abs());
        let glint = 0.78 * edge(-0.938, 0.049)
            + 0.68 * edge(0.933, 0.047)
            + 0.36 * edge(0.63, 0.051)
            + 0.45 * edge(-0.69, 0.13) * ease(0.76, 0.23, n)
            + 0.18 * edge(-0.45, 0.14);
        let gloss = mix(col, c(0xfbe9d2), glint);
        mix(
            gloss,
            c(0x1c1221),
            0.59 * edge(0.844, 0.04) + 0.45 * edge(-0.85, 0.049),
        )
    });
    let edge_y = |u: f32| y + level + 21.4 * (1. - (u / radius(level)).powi(2)).max(0.).sqrt();
    for i in 0..68 {
        let u = (rnd(i + 167) - 0.5) * 196.;
        let r = 0.56 + 2.6 * rnd(i + 120);
        let v = edge_y(u) - rnd(i) * 2.1;
        p.egg(x + u, v, r, r * 0.49, 0., 0x381314, 0.61);
        p.stroke(
            (x + u - r * 0.67, v - r * 0.34),
            (x + u, v - r * 0.42),
            0.85,
            0xfebc74,
            0.69,
        )
    }
    // Condensation is confined to the cooler shoulder above the brew.
    for i in 0..244 {
        let z = -87. - 93. * rnd(i + 87);
        let a = rnd(i + 53) * 1.88 - 0.94;
        let u = x + a * (radius(z) - 3.);
        let w = 0.54 + 1.54 * rnd(i * 13 + 1).powi(3);
        p.egg(u, y + z, w, w * 1.25, 0., 0x27253a, 0.4);
        p.egg(
            u - 0.46 * w,
            y + z + 0.5 * w,
            w * 0.61,
            w * 0.53,
            0.86,
            0xffedd4,
            0.74,
        );
    }
    // A bead grows under the outlet, detaches and accelerates into the
    // pot. Each contact creates one expanding ring on the liquid surface.
    let fall = (t - release) / FALL;
    if (0. ..=1.).contains(&fall) {
        let v = y - 179. + (179. + level) * fall * fall;
        let len = 5. + 4.4 * fall;
        p.oval(x, v, 4.2, len, 0x481d17);
        p.oval(x - 1., v + 2., 2.46, 3.8, 0xa44f22);
        p.egg(x - 1.6, v - 1., 1.14, 2., -0.3, 0xffdba9, 0.93)
    }
    let next = DRIPS.into_iter().find(|&q| q > t).unwrap_or(16.68);
    let bead = 4.7 * ease(next - 0.37, next, t);
    p.egg(x, y - 187. + bead, bead, 1.46 * bead, 0., 0x733423, 1.);
    let splash = 12. * ease(0.0, 0.044, impact) * ease(0.18, 0.062, impact);
    if splash > 0.01 {
        taper(
            p,
            (x, y + level),
            (x + 1.3, y + level - 0.63 * splash),
            (x, y + level - splash),
            7.,
            1.84,
            0x7d3517,
        );
        p.oval(x - 1., y + level - splash, 1.43, 1.84, 0xffd990);
    }
    for (a, b) in [(-0.62, -0.83), (0.78, 0.58)] {
        f.curve(
            p,
            (a * 76., -181.),
            (a * 82., -141.),
            (b * 106., -86.),
            3.8,
            0xeedcca,
        )
    }
    p.arc(x, y - 3., 115., 27., 0.02, PI - 0.02, 3.17, 0x180f1e);
    p.arc(x, y - 3., 115., 27., 0.3, 1.17, 1.72, 0xffd1ab);
    p.arc(x, y - 3., 115., 27., 1.88, 2.77, 1.9, 0xc0ad99);

    // Low porcelain foot, open handle, then the continuous cone.
    p.oval(x, y - 202., 107., 22., 0x0b121d);
    p.oval(x, y - 208., 108., 20.5, 0x64636a);
    p.oval(x, y - 210., 107., 20., 0x162139);
    p.arc(x, y - 210., 106., 20., 1.81, 2.98, 2.9, 0xffe6bb);
    p.oval(x, y - 209., 63., 14., 0x070e19);
    f.curve(
        p,
        (100., -322.),
        (176., -344.),
        (164., -295.),
        17.,
        0x132036,
    );
    f.curve(p, (164., -295.), (158., -264.), (66., -248.), 17., 0x11182a);
    f.curve(
        p,
        (107., -328.),
        (173., -348.),
        (166., -304.),
        3.4,
        0xadada5,
    );
    f.curve(
        p,
        (169., -304.),
        (171., -263.),
        (65., -245.),
        2.46,
        0x717782,
    );
    p.area(x - 126., y - 347., x + 126., y - 193., |u, v, b| {
        let z = v - y;
        let q = (z + 343.) / 137.;
        let a = (u - x) / (122. - q * 79.);
        if a.abs() > 1. {
            return b;
        }
        let d = (1. - a * a).sqrt();
        let bottom = -210. + 11. * d;
        if z > bottom {
            return b;
        }
        let h = (z + 343. - d * 23.) / 116.;
        let side = ease(0.47, 0.02, (a + 0.68).abs());
        let lit = ease(0.19, 0.02, (a - 0.71).abs());
        let ribs = (a.asin() * 32. + h * 5.2).sin();
        let blue = grad(
            0x070e1c,
            0x344961,
            0.26 + 0.15 * ribs - 0.18 * a + 0.51 * side + 0.26 * lit,
        );
        let sheen = 0.21 * lit
            + 0.25 * side * ease(0.68, 0.16, h)
            + 0.44 * ease(0.07, 0., (a + 0.93).abs());
        let stripe = 0.31 * ease(0.02, 0.104, h) * ease(0.28, 0.11, h)
            + 0.26 * ease(0.65, 0.62, h) * ease(0.43, 0.64, h);
        let bowl = mix(
            blue,
            c(0x090d1c),
            stripe + 0.53 * ease(-15., 0., z - bottom),
        );
        mix(bowl, c(0xffeedd), sheen)
    });
    p.oval(x, y - 343., 123., 22., 0x0e1321);
    // Fluted white filter, folded seam at the left, exposed coffee bed.
    for i in 0..90 {
        let u = i as f32 / 89.;
        let a = u * 2. - 1.;
        let k = (1. - a * a).sqrt();
        let col = if a < -0.71 {
            0xc3b197
        } else if a > 0.46 {
            0xd5c4af
        } else {
            0xede0c9
        };
        p.stroke(
            (x + 137. * a, y - 372. + 8. * a + 2. * (19. * a).sin()),
            (x + 117. * a, y - 343. + 19. * k),
            4.,
            col,
            0.99,
        )
    }
    p.egg(x, y - 370., 136., 17., 0.033, 0xf9eed8, 0.99);
    p.egg(x, y - 369., 131., 14., 0.033, 0xbe9d7c, 0.87);
    p.egg(x, y - 365., 113., 9., 0.036, 0x523223, 0.83);
    p.area(x - 114., y - 380., x + 114., y - 351., |u, v, col| {
        let a = (u - x) / 112.;
        let b = (v - y + 365. - a * 3.9) / 8.86;
        if a * a + b * b > 1. {
            return col;
        }
        let grounds = noise(u * 0.24, v * 0.5);
        let island = noise(u * 0.05, v * 0.1 - t * 0.27);
        let hue = grad(0x26171b, 0x945334, 0.67 * grounds + 0.56 * island);
        mix(hue, c(0xc69b6b), ease(0.82, 1., a * a + b * b) * 0.33)
    });
    f.wash(
        p,
        &[
            (-136., -375.),
            (-75., -362.),
            (43., -356.),
            (135., -367.),
            (118., -341.),
            (49., -325.),
            (-34., -325.),
            (-116., -338.),
        ],
        0xfff1d8,
        0.83,
    );
    for i in 0..15 {
        let k = i as f32 / 15.;
        let w = 2. + 113. * k;
        let v = (1. - k * k).sqrt();
        p.stroke(
            f.at(-w, -328. - 16. * (1. - v)),
            f.at(-w - 4., -338. - 17. * (1. - v)),
            1.18,
            0x977347,
            0.16,
        );
    }
    f.curve(
        p,
        (-117., -371.),
        (-109., -354.),
        (-106., -338.),
        2.1,
        0xc7ae8d,
    );
    p.arc(x, y - 343., 123., 22., 0., PI, 6.1, 0x080e1d);
    p.arc(x, y - 343., 123., 22., 1.63, 2.91, 2.4, 0x7c8893);
    p.area(x - 104., y - 490., x + 122., y - 373., |u, v, b| {
        let h = (y - v - 373.) / 117.;
        let k = (u - x) + 19. * h * (t * 2.17 + 7. * h).sin();
        let cloud = noise(k * 0.037, (v - y) * 0.022 + t * 0.9);
        let veil = ease(0.45, 0.84, cloud)
            * ease(92., 21., k.abs())
            * ease(0.97, 0.21, h)
            * ease(0.0, 0.11, h);
        mix(b, c(0xe4e5e9), veil * 0.17)
    })
}

const FALL: f32 = 0.294;
// Absolute event times permit seeking through a drop in either direction.
const DRIPS: [f32; 12] = [
    7.94, 8.52, 9.12, 9.74, 10.36, 11.02, 11.68, 12.41, 13.16, 13.98, 14.88, 15.52,
];
fn drop_state(t: f32) -> (f32, f32, f32) {
    let mut last = -1.;
    let mut start = -1.;
    let mut fill = 0.;
    for drop in DRIPS {
        if drop <= t {
            last = drop
        }
        if drop + FALL <= t {
            start = drop + FALL;
            fill += 0.56 * ease(start, start + 0.12, t)
        }
    }
    (last, start, fill)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coffee_only_accumulates_after_a_drop_reaches_the_surface() {
        assert_eq!(drop_state(0.).2, 0.);
        for (i, &release) in DRIPS.iter().enumerate() {
            let at_lip = drop_state(release);
            let about_to_land = drop_state(release + FALL - 0.001);
            let landed = drop_state(release + FALL + 0.13);
            assert_eq!(at_lip.0, release);
            assert_eq!(about_to_land.2, at_lip.2);
            assert_eq!(landed.1, release + FALL);
            assert!(landed.2 > at_lip.2);
            if i > 0 {
                assert!(release - DRIPS[i - 1] > FALL + 0.13)
            }
        }
        assert!(DRIPS[DRIPS.len() - 1] + FALL + 0.12 < 16.)
    }
}
