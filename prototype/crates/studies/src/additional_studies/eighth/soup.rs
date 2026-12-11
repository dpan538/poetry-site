use super::*;
// The mouth of the stoneware pot is foreshortened. Food is painted in
// several overlapping layers, then the lower edges pick up the stock colour.
fn disc(p: &mut Art, x: f32, y: f32, w: f32, h: f32, a: f32, lo: u32, hi: u32) {
    let (s, k) = a.sin_cos();
    let r = w.max(h);
    p.area(x - r, y - r, x + r, y + r, |u, v, b| {
        let j = ((u - x) * k + (v - y) * s) / w;
        let l = ((v - y) * k - (u - x) * s) / h;
        let d = j * j + l * l;
        if d > 1. {
            return b;
        }
        let t =
            0.28 + 0.64 * (1. - d).sqrt() - 0.23 * l - 0.09 * j + 0.055 * noise(u * 0.17, v * 0.22);
        grad(lo, hi, t)
    })
}
fn mushroom(p: &mut Art, x: f32, y: f32, r: f32, a: f32) {
    p.egg(x + 4., y + 10., r + 4., r * 0.78, a, 0x552919, 0.79);
    disc(p, x, y, r, r * 0.79, a, 0x2a1815, 0x995333);
    for i in 0..52 {
        let b = TAU * rnd(i);
        let (j, k) = rot(x, y, r * hash(i, 6).sqrt() * 0.78, b);
        p.egg(j, y + (k - y) * 0.77, 2.4, 0.95, a + b, 0xe6b379, 0.38)
    }
    for i in 0..3 {
        let b = a + i as f32 * PI / 3.;
        let f = |w: f32, h: f32| {
            (
                x + r * (b.cos() * w - b.sin() * h),
                y + r * 0.78 * (b.sin() * w + b.cos() * h),
            )
        };
        p.poly(
            &[
                f(-0.81, 0.),
                f(-0.25, -0.086),
                f(0.22, -0.09),
                f(0.83, 0.),
                f(0.11, 0.076),
                f(-0.27, 0.057),
            ],
            0xf2daae,
        );
        p.line(f(-0.71, 0.), f(0.56, 0.02), 1.6, 0xc79962)
    }
}
fn cabbage(p: &mut Art, x: f32, y: f32, a: f32, s: f32, id: i32) {
    let f = |u: f32, v: f32| {
        (
            x + s * (u * a.cos() - v * a.sin()),
            y + 0.8 * s * (u * a.sin() + v * a.cos()),
        )
    };
    let mut pts = vec![];
    for j in 0..42 {
        let b = j as f32 * TAU / 42.;
        let r = 0.8 + 0.36 * hash(id, j);
        pts.push(f(
            74. + r * 67. * b.cos(),
            47. * b.sin() * r * (1. + 0.38 * b.cos()),
        ))
    }
    p.poly(&pts, 0x557c31);
    for i in 0..47 {
        let b = TAU * hash(i, id);
        let r = rnd(i + id).sqrt();
        let (u, v) = f(83. + r * 50. * b.cos(), r * b.sin() * 35.);
        p.egg(
            u,
            v,
            s * (7. + rnd(i) * 15.),
            s * (5. + hash(i, 4) * 10.),
            a + b,
            [0x97a23c, 0x7d992b, 0x547925, 0xb6bd49, 0xaab03b][i as usize % 5],
            0.83,
        )
    }
    for j in -5..6 {
        let v = j as f32 * 6.;
        p.curve(
            f(12., 0.),
            f(56., v * 0.31),
            f(112. - v.abs(), v),
            2.7 * s,
            0xdedd87,
        )
    }
    p.poly(
        &[
            f(-3., -12.),
            f(29., -13.),
            f(87., -3.),
            f(106., 0.),
            f(41., 9.),
            f(0., 13.),
        ],
        0xefe1a4,
    );
    p.line(f(1., -7.), f(76., -1.), 3. * s, 0xffefbb)
}
fn slice(p: &mut Art, x: f32, y: f32, a: f32, id: i32, pork: bool) {
    let f = |u: f32, v: f32| {
        (
            x + u * a.cos() - v * a.sin(),
            y + 0.83 * (u * a.sin() + v * a.cos()),
        )
    };
    let shape = |u: f32| {
        (
            (u * 0.072 + id as f32).sin() * 7. + u * u * 0.002,
            (1. - (u / 68.).powi(2)).max(0.).sqrt() * (23. + 4. * (u * 0.103).sin()),
        )
    };
    let mut pts = vec![];
    for i in 0..=32 {
        let u = i as f32 * 4. - 64.;
        let (m, h) = shape(u);
        pts.push(f(u, m - h))
    }
    for i in 0..=32 {
        let u = 64. - i as f32 * 4.;
        let (m, h) = shape(u);
        pts.push(f(u, m + h))
    }
    let sh: Vec<_> = pts.iter().map(|(r, h)| (r + 3., h + 8.)).collect();
    p.veil(&sh, 0x66371c, 0.62);
    p.area(x - 80., y - 76., x + 80., y + 76., |r, h, b| {
        let u = (r - x) * a.cos() + (h - y) / 0.83 * a.sin();
        let v = -(r - x) * a.sin() + (h - y) / 0.83 * a.cos();
        let (m, k) = shape(u);
        let e = (v - m) / k.max(0.1);
        if e.abs() > 1. || k < 0.3 {
            return b;
        }
        let sine = (u * 0.37 + e * 1.6 + u * 0.026).cos();
        let light = 1. - e * 0.16 - e * e * 0.19 + 0.07 * sine + 0.08 * (u * 0.13).sin();
        let fat = e + 0.18 * (u * 0.076).sin();
        let col = if pork {
            grad(
                0xb65741,
                0xffd9ae,
                ease(0.16, 0.3, (fat - 0.25).abs()) * ease(-0.94, -0.55, fat),
            )
        } else if e > 0.79 && id % 2 == 0 {
            grad(0x414844, 0xafa990, hash(r as i32, h as i32))
        } else {
            grad(0xd79c7a, 0xffebc4, 0.85 - 0.29 * ease(0.24, 0., fat.abs()))
        };
        mul(col, light)
    })
}
pub(super) fn stock(p: &mut Art) {
    p.all(|x, y, _| {
        grad(
            0x301b1b,
            0x975838,
            0.2 + 0.43 * noise(x * 0.007, y * 0.12)
                + 0.19 * noise(x * 0.002, y * 0.018)
                + 0.12 * hash(x as i32, y as i32),
        )
    });
    p.poly(&[(0., 0.), (243., 0.), (65., 600.), (0., 600.)], 0x344c51);
    for i in 0..14 {
        let x = 233. - i as f32 * 14.;
        p.stroke(
            (x, 0.),
            (x - 178., 600.),
            if i % 3 == 0 { 3. } else { 1. },
            0xb3c3b4,
            0.42,
        )
    }
    p.egg(484., 355., 443., 285., 0., 0x130f15, 0.69);
    for x in [90., 854.] {
        disc(p, x, 281., 73., 61., 0., 0x100f10, 0x46342a);
        disc(p, x, 275., 46., 36., 0., 0x100c0b, 0x674b36)
    }
    for (y, r, h, lo, hi) in [
        (321., 363., 265., 0x312429, 0x734835),
        (292., 368., 260., 0x352d2d, 0x775745),
        (273., 368., 253., 0x362a25, 0x9d7751),
        (272., 355., 244., 0x0d0e0e, 0x49322a),
        (277., 335., 226., 0x904119, 0xf7c37a),
    ] {
        disc(p, 474., y, r, h, 0., lo, hi)
    }
    p.arc(474., 273., 364., 249., 3.41, 5.19, 3., 0xb29876);
    p.arc(474., 272., 345., 235., 0.32, 2.31, 4., 0x745342);
    for j in 0..4 {
        p.arc(
            474.,
            309. + j as f32 * 6.,
            362.,
            248.,
            0.39,
            2.77,
            1.8,
            0x563e34,
        );
    }
    for i in 0..1400 {
        let a = i as f32 * 2.4;
        let d = rnd(i).sqrt();
        let x = 474. + 327. * d * a.cos();
        let y = 277. + 221. * d * a.sin();
        let r = 1. + hash(i, 81).powi(6) * 15.;
        p.egg(x, y, r, r * 0.68, a * 0.07, 0xbe4f16, 0.58);
        p.egg(x - 1., y - 1., r * 0.79, r * 0.55, 0., 0xffb534, 0.68);
        p.egg(
            x - r * 0.39,
            y - r * 0.27,
            r * 0.33,
            r * 0.12,
            -0.49,
            0xffffca,
            0.91,
        )
    }
    for (i, (x, y, a, s)) in [
        (342., 240., 3.8, 1.08),
        (430., 200., 4.22, 1.),
        (472., 175., 4.95, 0.87),
        (565., 226., 5.46, 1.25),
        (519., 348., 0.67, 1.08),
        (351., 289., 2.46, 1.18),
        (599., 272., -0.26, 0.96),
        (424., 355., 1.79, 1.),
    ]
    .into_iter()
    .enumerate()
    {
        cabbage(p, x, y, a, s, i as i32)
    }
    for (j, (x, y, a)) in [
        (262., 216., -0.7),
        (297., 246., -0.9),
        (266., 286., -0.43),
        (319., 318., -0.27),
        (368., 193., 0.26),
        (559., 414., 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        p.egg(x + 4., y + 8., 48., 19., a, 0x8c4a24, 0.72);
        disc(p, x, y, 48., 20., a, 0xba7b42, 0xffebbd);
        p.egg(
            x - 5.,
            y - 5.,
            28.,
            5.,
            a,
            0xfff8d8,
            0.45 + 0.25 * rnd(j as i32),
        )
    }
    for (i, (x, y, a)) in [
        (538., 150., -0.4),
        (584., 172., -0.32),
        (644., 188., 0.47),
        (663., 223., 0.48),
        (574., 230., -0.31),
        (451., 223., 0.57),
        (499., 274., 0.29),
        (603., 312., -0.16),
        (656., 350., -0.45),
        (431., 349., 0.34),
        (510., 372., -0.38),
    ]
    .into_iter()
    .enumerate()
    {
        slice(p, x, y, a, i as i32, i < 5)
    }
    mushroom(p, 330., 382., 49., 0.3);
    mushroom(p, 389., 295., 41., 0.68);
    mushroom(p, 712., 275., 38., -0.65);
    for i in 0..19 {
        let x = 441. + (rnd(i) - 0.5) * 149.;
        let y = 286. + (hash(i, 10) - 0.5) * 128.;
        let a = hash(i, 13) * 6.28;
        p.curve(
            (x, y),
            rot(x, y, 40., a + 0.48),
            rot(x, y, 83., a),
            5.,
            if i % 4 == 0 { 0xc9d879 } else { 0x3f782d },
        )
    }
    for i in 0..78 {
        let a = i as f32 * 2.4;
        let d = rnd(i).sqrt();
        let x = 474. + d * 273. * a.cos();
        let y = 277. + d * 164. * a.sin();
        if i % 5 == 1 {
            p.egg(x, y, 16., 6., a, 0xb93119, 0.97);
            p.egg(x - 1., y - 2., 11., 2., a, 0xff6841, 0.84)
        } else {
            p.egg(x, y, 6., 4., a, 0x385d1b, 0.99);
            p.egg(x, y, 3.8, 2.1, a, 0xa7c747, 0.94)
        }
    }
    // Dipping bowl and chopsticks on the table at a separate depth.
    p.egg(927., 112., 88., 62., 0., 0x241413, 0.63);
    disc(p, 922., 93., 79., 57., 0., 0x998365, 0xfff1cc);
    disc(p, 922., 89., 69., 47., 0., 0x321613, 0x89371b);
    for i in 0..65 {
        let (x, y) = rot(922., 89., rnd(i) * 59., 2.4 * i as f32);
        p.egg(
            x,
            89. + (y - 89.) * 0.69,
            3.5,
            1.8,
            i as f32,
            [0xdbac64, 0x709140, 0xd54720][i as usize % 3],
            0.93,
        )
    }
    for x in [809., 830.] {
        p.line((x + 14., 607.), (x + 166., 209.), 12., 0x35201c);
        p.line((x + 9., 602.), (x + 161., 204.), 9., 0xb67c41);
        p.line((x + 6., 601.), (x + 158., 202.), 2., 0xf7c276)
    }
    grain(p, 0.116)
}
pub(super) fn boil(p: &mut Art, base: &Art, t: f32) {
    p.area(133., 49., 811., 505., |x, y, b| {
        let d = (x - 474.).hypot((y - 277.) * 1.48);
        if d > 332. {
            return b;
        }
        let a = ease(333., 298., d);
        let h = (x * 0.066 + t * 3.).sin() * (y * 0.061 + t * 1.7).cos();
        let u = (x * 0.014 + y * 0.032 + t * 1.93).cos() * 1.7 + h;
        let v = 1.84 * (x * 0.026 - t * 2.13).sin() + h * 0.7;
        let z = base.at(x + a * u, y + a * v);
        let water = ease(
            0.45,
            0.84,
            noise(x * 0.013 + u * 0.016, y * 0.021 + v * 0.025),
        );
        mul(mix(z, c(0xb7662d), water * 0.44), 0.93 + a * h * 0.081)
    });
    // Bursts travel around the perimeter; the broth carries their highlights.
    for i in 0..215 {
        let a = i as f32 * 2.39996;
        let d = if i % 4 == 0 {
            rnd(i) * 273.
        } else {
            265. + 69. * rnd(i)
        };
        let period = 0.68 + hash(i, 6) * 1.3;
        let f = (t / period + hash(i, 8)).fract();
        let r = (2.7 + hash(i, 88).powi(3) * 10.) * ease(0., 0.77, f) * ease(1., 0.88, f);
        let x = 474. + d * a.cos() + f * 4.;
        let y = 277. + 0.675 * d * a.sin() - f * 4.;
        p.egg(x, y, r, r * 0.75, 0., 0x753912, 0.63);
        p.egg(x, y - r * 0.11, r * 0.86, r * 0.56, 0., 0xffbe53, 0.78);
        p.egg(
            x - r * 0.33,
            y - r * 0.32,
            r * 0.32,
            r * 0.15,
            -0.4,
            0xfff9cd,
            0.96,
        )
    }
    for (i, time) in [
        0.36, 1.88, 3.21, 4.2, 5.02, 6.6, 7.3, 8.48, 9.37, 10.45, 11.06, 12.12, 12.55, 13.43,
    ]
    .into_iter()
    .enumerate()
    {
        let age = t - time;
        if !(0. ..1.43).contains(&age) {
            continue;
        }
        let x = if i % 2 == 0 { 391. } else { 546. };
        let y = 278. + rnd(i as i32) * 62.;
        let r = 5. + age * 92.;
        p.area(
            x - r - 17.,
            y - r - 17.,
            x + r + 17.,
            y + r + 17.,
            |u, v, b| {
                let d = (u - x).hypot((v - y) * 1.46) - r + 4. * (u * 0.053 - v * 0.07).sin();
                if d.abs() > 13. {
                    return b;
                }
                let a = ease(1.43, 0.17, age) * ease(13., 0., d.abs());
                let tint = if i % 2 == 0 { 0xffb494 } else { 0xcadd86 };
                mix(
                    mix(b, base.at(u + d * 0.49, v - d * 0.65), a * 0.8),
                    c(tint),
                    a * 0.56,
                )
            },
        )
    }
    // Two widening oil rings coincide with the remembered fairground.
    let dream = ease(2.8, 6.45, t) * ease(11.9, 8.2, t);
    if dream > 0. {
        fair(p, t, dream);
    }
    for (j, x) in [249., 389., 447., 565., 647.].into_iter().enumerate() {
        haze(
            p,
            x,
            248. + 56. * (j % 3) as f32,
            t + 1.6 * j as f32,
            289.,
            0.52 + 0.32 * ease(8., 11.4, t),
        )
    }
    p.glow(
        528.,
        154.,
        304.,
        174.,
        0xfffbea,
        0.11 * ease(9., 11.2, t) * ease(14., 12.5, t),
    );
    // Paired pulses leave the broth moving after the steam clears.
    for beat in [11.65, 12.13, 13.07, 13.55] {
        let d = t - beat;
        if (0. ..1.04).contains(&d) {
            let f = ease(1.04, 0.02, d);
            p.glow(
                477.,
                278.,
                76. + d * 164.,
                48. + d * 110.,
                0xff6871,
                f * 0.34,
            );
            for j in 0..74 {
                let a = j as f32 * TAU / 74.;
                let r = 16. + d * 166.;
                let pt = |u: f32| (477. + r * u.cos(), 278. + r * 0.66 * u.sin());
                p.stroke(pt(a), pt(a + 0.09), 3., 0xffefb9, f * 0.62)
            }
        }
    }
}
fn fair(p: &mut Art, t: f32, dream: f32) {
    let centre = (479., 249.);
    let r = 145. + 14. * ease(3., 10., t);
    p.area(104., 18., 855., 526., |x, y, b| {
        let z = ((x - 475.) * 0.75).hypot(y - 260.);
        let w = noise(x * 0.012 + t * 0.24, y * 0.019 + t * 0.33);
        let edge = ease(252., 130., z - 36. * w);
        let horizon = 326. + 22. * noise(x * 0.007, 1.) - 19. * (x * 0.016).cos();
        let sky = grad(0x263957, 0xf99377, ease(125., 351., y));
        let color = mix(
            sky,
            grad(0x1e4a46, 0x6da364, w),
            ease(horizon - 2., horizon + 2., y),
        );
        mix(b, color, dream * edge * (0.75 + 0.21 * w))
    });
    for s in [-1., 1.] {
        p.stroke(
            centre,
            (centre.0 + 79. * s, 412.),
            8.,
            0x1b2c39,
            dream * 0.87,
        );
        p.stroke(centre, (centre.0 + 78. * s, 412.), 2., 0xffba70, dream)
    }
    for i in 0..24 {
        let a = i as f32 * TAU / 24. + t * 0.26;
        let f = |v: f32, u: f32| rot(centre.0, centre.1, v * r, u);
        for d in [1., 0.92] {
            p.stroke(f(d, a), f(d, a + TAU / 24.), 4., 0x4c2633, dream);
            p.stroke(f(d, a), f(d, a + TAU / 24.), 1.8, 0xffdb94, dream)
        }
        let (x, y) = f(1., a);
        p.stroke(centre, f(1., a), 1.75, 0xf9cd89, dream * 0.72);
        p.stroke(
            f(0.92, a),
            f(1., a + TAU / 24.),
            1.4,
            0xffdb9e,
            dream * 0.79,
        );
        let color = [0xff7373, 0xffd092, 0x7effcc][i as usize % 3];
        p.glow(x, y, 12., 12., color, dream * 0.94);
        if i % 2 == 0 {
            p.stroke((x, y), (x - 8., y + 13.), 2., 0x37283b, dream);
            p.stroke((x, y), (x + 8., y + 13.), 2., 0x37283b, dream);
            p.veil(
                &[
                    (x - 12., y + 10.),
                    (x + 12., y + 10.),
                    (x + 8., y + 22.),
                    (x - 8., y + 22.),
                ],
                0x592937,
                dream,
            );
            p.stroke((x - 10., y + 12.), (x + 10., y + 12.), 4., color, dream)
        }
    }
    p.egg(centre.0, centre.1, 14., 14., 0., 0xffcf88, dream);
    for j in 0..66 {
        let x = 224. + rnd(j) * 493.;
        let y = 346. + hash(j, 3) * 47.;
        let q = dream * ease(247., 122., (x - 478.).abs());
        p.glow(
            x,
            y,
            9.,
            12.,
            if j % 3 == 0 { 0xff7780 } else { 0xffdf98 },
            q,
        );
        p.egg(x, y, 2.2, 2.2, 0., 0xffefa8, q)
    }
}
