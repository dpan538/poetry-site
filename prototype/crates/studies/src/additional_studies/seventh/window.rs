use super::ink::*;

const PAIRS: [(f32, f32, f32); 8] = [
    (558., 354., 1.),
    (338., 289., 0.84),
    (752., 312., 0.91),
    (195., 382., 1.24),
    (655., 472., 1.65),
    (434., 425., 1.17),
    (864., 420., 0.86),
    (286., 492., 1.68),
];

pub(super) fn outside(p: &mut Art) {
    p.fade(0., 0., 1020., 475., 0x192139, 0x93bdad);
    p.glow(615., 165., 420., 353., 0xffca8e, 0.86);
    p.oval(616., 165., 83., 83., 0xffedc4);
    for i in 0..53 {
        p.glow(
            1020. * rnd(i),
            65. + hash(i, 8) * 289.,
            70. + 140. * hash(i, 14),
            2. + 20. * rnd(5 * i + 2),
            if i % 3 == 0 { 0x784358 } else { 0xffdfbf },
            0.13,
        );
    }
    for k in 0..3 {
        for i in 0..34 {
            let x = rnd(i + k * 35) * 1030.;
            let y = 175. + hash(i, k) * 140. + k as f32 * 68.;
            let ink = [0x636e76, 0x3e5960, 0x17323f][k as usize];
            p.poly(&[(x - 24., 600.), (x, y), (x + 31., 600.)], ink);
            for j in 0..18 {
                let u = j as f32 / 18.;
                let w = 66. * u + 7.;
                p.egg(
                    x + (hash(j, i) - 0.5) * w,
                    y + 224. * u,
                    w,
                    6. + u * 22.,
                    (rnd(j + i) - 0.5) * 0.8,
                    ink,
                    0.88,
                );
            }
        }
        p.glow(504., 325. + k as f32 * 51., 700., 111., 0xa7cec3, 0.32);
    }
    for (i, &(x, y, _)) in PAIRS.iter().take(3).enumerate() {
        let col = [0x293345, 0x243244, 0x213344][i];
        p.rect(x - 63., y - 27., 126., 180., col);
        p.rect(x + 27., y - 82., 14., 55., col);
        p.poly(
            &[(x - 79., y - 25.), (x - 10., y - 91.), (x + 78., y - 25.)],
            col,
        );
        p.stroke((x - 77., y - 26.), (x - 10., y - 90.), 3., 0xb6978b, 0.65);
        for j in 0..3 {
            p.rect(x - 45. + 37. * j as f32, y + 45., 17., 24., 0x43515b);
        }
    }
    for i in 0..310 {
        let x = rnd(i) * 1020.;
        let y = 402. + hash(i, 11) * 212. + (x * 0.016).sin() * 26.;
        p.egg(
            x,
            y,
            39. + rnd(i + 4) * 58.,
            19. + hash(i, 18) * 37.,
            0.,
            [0x0f2132, 0x12283a, 0x1e3942][i as usize % 3],
            0.95,
        );
    }
    p.fade(0., 545., 1020., 55., 0x102331, 0x0a1221);
    for (x, y, w) in [
        (93., 228., 42.),
        (221., 55., 18.),
        (926., 166., 41.),
        (798., 84., 19.),
        (457., 172., 9.),
    ] {
        let m = if x < 530. { 1. } else { -1. };
        p.poly(
            &[
                (x - w, 600.),
                (x - 7., y),
                (x + 6., y),
                (x + w * 1.25, 600.),
            ],
            0x0f1a2c,
        );
        for j in 0..7 {
            let a = (x, y + 41. * j as f32);
            let m = if x == 457. { -1. } else { m };
            let b = (
                x + m * (99. + 117. * hash(j, x as i32)),
                a.1 - 147. + 54. * rnd(j),
            );
            p.poly(
                &[(x - w * 0.39, a.1 + 23.), b, (x + w * 0.31, a.1 - 15.)],
                0x101b2c,
            );
            for k in 0..13 {
                let u = hash(k, j);
                let dx = lerp(x, b.0, u);
                let dy = lerp(a.1, b.1, u);
                p.egg(
                    dx,
                    dy,
                    13. + rnd(k + 4) * 16.,
                    5. + hash(k, j + 5) * 6.,
                    -m * 0.47 + 2.2 * (rnd(k + j) - 0.5),
                    if k % 3 == 0 { 0x203842 } else { 0x101e2b },
                    0.87,
                );
            }
        }
    }
    p.all(|x, y, b| mul(b, 0.91 + 0.17 * hash(x as i32, y as i32)));
}

fn twigs(p: &mut Art, t: f32, side: f32) {
    for i in 0..8 {
        let start = if side > 0. { 0. } else { 1020. };
        let h = 25. + 77. * i as f32 + 29. * (rnd(i + 243) - 0.5);
        let mut prev = (start, h);
        let len = 120. + hash(i, side as i32 + 42) * 220.;
        for j in 1..=16 {
            let u = j as f32 / 16.;
            let wind = (t * 1.18 + u * 3. + i as f32).sin();
            let tip = (
                start + side * len * u,
                h + u * (wind * 16. - 106. + 37. * (i as f32).cos()) + 19. * (u * 4.).sin(),
            );
            p.line(prev, tip, 13. - 12. * u, 0x091323);
            for k in [-1., 1.] {
                if hash(i * 53 + j, k as i32) < 0.37 {
                    continue;
                }
                let phi = (tip.1 * 0.026 + t * 1.4).sin();
                let angle = side * (k * (0.64 + rnd(j + i) * 0.37) - 0.21 + 0.23 * phi);
                let r = 12. + 17. * hash(i, j);
                let (x, y) = rot(tip.0, tip.1, side * r, angle);
                p.egg(
                    x,
                    y,
                    r + 3.,
                    7. + rnd(j) * 5.,
                    angle,
                    if j % 3 == 0 { 0x1b3842 } else { 0x0b1928 },
                    0.96,
                );
                p.stroke(tip, (x, y), 1.2, 0x779c83, 0.33);
            }
            prev = tip;
        }
    }
}
pub(super) fn gaze(p: &mut Art, t: f32) {
    let dusk = ease(1., 11., t);
    p.boxa(0., 0., 1020., 600., 0x100e28, dusk * 0.32);
    for (i, &(x, y, s)) in PAIRS.iter().enumerate() {
        let step = i as f32;
        let q = ease(2. + step * 1.24, 5.6 + step * 1.24, t) * ease(18.9, 16.3, t);
        let blink = ease(0.0, 0.21, ((t * 1.36 + step * 1.7).sin()).abs());
        let iris = 3.1 * (t * 0.97 + step).sin();
        for sign in [-1., 1.] {
            let x = x + sign * 24. * s;
            let h = lerp(11., 6.7 * blink, q) * s;
            let w = lerp(7., 15., q) * s;
            let a = if i < 3 { 1. } else { q };
            p.glow(x, y, 39. * s, 38. * s, 0xff983e, a * (0.48 - 0.24 * q));
            p.area(x - w, y - h, x + w, y + h, |u, v, b| {
                let dx = (u - x) / w;
                let dy = (v - y) / h.max(0.2);
                let shape = dx * dx + dy.abs() * (0.73 + 0.27 * dy.abs());
                let cut = ease(1.06, 0.88, shape);
                let mask = (1. - q) + q * cut;
                let mut ink = grad(0xffc06d, 0xffec9e, q);
                if (u - x - iris * s).abs() < 3.8 * s && dy.abs() < 0.98 {
                    ink = mix(ink, c(0x19162a), q);
                }
                if (v - y).abs() < 1.2 || (u - x).abs() < 1.2 {
                    ink = mix(ink, c(0x3b2936), 1. - q);
                }
                mix(b, ink, mask * a)
            });
        }
    }
    twigs(p, t, 1.);
    twigs(p, t + 0.7, -1.);
    for i in 0..100 {
        let x = (rnd(i) * 1050. + t * (3. + rnd(i + 6) * 6.)) % 1050.;
        let y = 245. + hash(i, 12) * 324. + 15. * (t * 0.84 + i as f32).sin();
        let a = (t * 1.5 + hash(i, 5) * 6.).sin().max(0.);
        p.glow(x, y, 8., 8., 0xffbc62, 0.41 * a);
        p.egg(x, y, 1.6, 1.4, 0., 0xffecac, a);
    }
    for x in [36., 924.] {
        p.rect(x, 0., 19., 600., 0x0a1020);
        p.boxa(x + 18., 0., 3., 600., 0x8c807e, 0.7);
    }
    p.rect(0., 551., 1020., 10., 0x0a1220);
    p.fade(0., 561., 1020., 39., 0x374151, 0x101321);
    p.boxa(0., 548., 1020., 3., 0xf1cfa0, 0.47);
}
