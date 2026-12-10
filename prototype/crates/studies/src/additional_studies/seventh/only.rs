use super::ink::*;
fn mark(i: i32, j: i32) -> bool {
    if !(-9..=9).contains(&i) || j.abs() > 2 {
        return false;
    }
    let col = i + 9;
    let letter = letter(b"STILL"[(col / 4) as usize]);
    col % 4 < 3 && (letter & (1 << (14 - (j + 2) * 3 - col % 4))) != 0
}
pub(super) fn city(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x11112e, 0xb36a96);
    p.glow(872., 99., 430., 220., 0xec8292, 0.32);
    for i in 0..122 {
        p.oval(rnd(i) * 1020., rnd(i + 100) * 162., 0.9, 0.9, 0xcac9ff)
    }
    for i in 0..17 {
        let x = i as f32 * 68. - 28.;
        let y = 124. + rnd(i) * 220.;
        p.rect(x, y, 68., 600., 0x302a4b);
        p.rect(x + 14., y - 17., 14., 19., 0x302a4b);
        for j in 0..54 {
            if hash(i, j) > 0.7 {
                p.rect(
                    x + 6. + (j % 4) as f32 * 16.,
                    y + 11. + (j / 4) as f32 * 26.,
                    7.,
                    13.,
                    0xe9a299,
                )
            }
        }
    }
    for (x, y) in [(165., 68.), (750., 61.)] {
        p.rect(x, y, 58., 48., 0x1d192d);
        p.poly(&[(x - 7., y), (x + 31., y - 20.), (x + 64., y)], 0x15162a);
        for k in 0..9 {
            p.rect(x + k as f32 * 6., y, 1.3, 46., 0x443146)
        }
        for k in [0., 43.] {
            p.line((x + k + 6., y + 40.), (x + k + 6., 134.), 5., 0x17192a)
        }
        p.line((x, y + 43.), (x + 56., 132.), 2., 0x15162a);
        p.line((x + 56., y + 43.), (x, 132.), 2., 0x15162a);
    }
    for x in [293., 605., 891.] {
        p.rect(x, 89., 12., 44., 0x18192b);
        p.rect(x - 3., 89., 18., 4., 0x101324)
    }
    p.line((524., 128.), (524., 39.), 3., 0x13182b);
    p.line((506., 56.), (539., 56.), 2., 0x171624);
    p.fade(96., 122., 827., 478., 0x47364e, 0x15172f);
    p.rect(85., 119., 848., 10., 0x17192b);
    p.rect(90., 117., 838., 2., 0xca7c8f);
    for j in -4..=7 {
        let y = 310. + j as f32 * 38.;
        p.rect(97., y + 15., 825., 3., 0x16172c);
        for i in -12..=12 {
            let x = 510. + i as f32 * 32.;
            p.rect(x - 11., y - 14., 22., 29., 0x121628);
            p.rect(x - 9., y - 11., 18., 23., 0x212944);
            p.rect(x - 11., y + 12., 22., 2., 0x745263);
        }
    }
    for x in [96., 243., 372., 644., 773., 915.] {
        p.rect(x, 130., 6., 470., 0x584054);
        p.rect(x + 6., 130., 3., 470., 0x191b32)
    }
}
pub(super) fn withdraw(p: &mut Art, t: f32) {
    let dusk = ease(6., 8.5, t);
    let q = (3.95 * (1. - ease(-0.6, 6.6, t))).exp();
    let light = 1. - ease(12., 16.8, t);
    p.all(|_, _, b| mul(b, 0.58 + 0.42 * light));
    p.glow(524., 39., 26., 24., 0xff663d, 0.55 + 0.23 * (t * 2.).cos());
    p.oval(524., 39., 3., 3., 0xffcf98);
    for j in -4..=7 {
        for i in -12..=12 {
            let x = 510. + i as f32 * 32.;
            let y = 310. + j as f32 * 38.;
            let r = hash(i + 92, j);
            let night = if mark(i, j) {
                1.
            } else {
                ease(8.65, 10.1, t) * if r > 0.62 { 1. } else { 0. }
            };
            let end = 10. + hash(i, j + 22) * 5.25;
            let a = night * (1. - ease(end, end + 0.28, t));
            if a < 0.01 {
                continue;
            }
            let col = if r > 0.87 {
                0x9fe5e7
            } else if r < 0.34 {
                0xff936a
            } else {
                0xffdda0
            };
            p.glow(x, y, 26., 29., col, a * 0.27);
            p.boxa(x - 9., y - 11., 18., 23., col, a);
            p.boxa(x - 9., y - 11., 18., rnd(22 * j + i) * 9., 0x601f30, 0.6);
            p.rect(x - 1., y - 11., 1.6, 23., 0x473049);
            p.rect(x - 9., y - 3., 18., 1.5, 0x443049);
            if r > 0.79 {
                p.boxa(x + 3., y - 11., 5., 23., 0x41334d, 0.65)
            }
        }
    }
    for x in [114., 824.] {
        for j in 0..10 {
            let y = 207. + 38. * j as f32;
            p.rect(x, y, 77., 3., 0x121326);
            p.rect(x, y - 13., 77., 2., 0x151529);
            for k in 0..10 {
                p.rect(x + k as f32 * 8., y - 13., 1.6, 13., 0x14162c)
            }
            for d in [0., 9.] {
                p.line((x + 4. + d, y), (x + 62. + d, y + 38.), 2., 0x151529)
            }
        }
    }
    if dusk >= 1. {
        return;
    }
    // The central subpixel stays on the optical axis as the bezel comes into view.
    let chroma = ease(3.85, 1.1, t);
    p.all(|x, y, b| {
        let u = (x - 510.) / q;
        let v = (y - 310.) / q;
        let dx = u.abs() - 392.;
        let dy = v.abs() - 149.;
        let d = dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.);
        if d > 52. {
            return b;
        }
        let mut col = if d > 48. {
            c(0xbab5d3)
        } else if d > 43. {
            c(0x424362)
        } else if d > 26. {
            c(0x070b16)
        } else if u < -388. && v.abs() < 57. {
            c(0x060915)
        } else {
            let i = (u / 32.).round() as i32;
            let j = (v / 38.).round() as i32;
            let s = u / 32. - i as f32 + 0.5;
            let h = (v / 38. - j as f32).abs();
            let on = mark(i, j);
            let a = if on { 1. } else { 0.115 };
            let rgb = [0xff3845, 0x57ffab, 0x43a0ff][((s * 3.) as usize).min(2)];
            let bar = (1. - ease(0.35, 0.47, ((s * 3.).fract() - 0.5).abs()))
                * (1. - ease(0.39, 0.46, h));
            let bulb = mul(c(rgb), bar * a);
            let cell = if on {
                grad(0xc5fff2, 0xffd296, dusk)
            } else {
                c(0x203353)
            };
            let edge = 1.
                - ease(
                    0.39 - 0.12 * dusk,
                    0.43 - 0.12 * dusk,
                    h.max((s - 0.5).abs()),
                );
            mix(mix(c(0x10172e), cell, edge), bulb, chroma)
        };
        if d < 25. && v > 150. && v < 155. && u.abs() < 84. {
            col = c(0xc6ceec)
        }
        mix(col, b, dusk)
    });
}
