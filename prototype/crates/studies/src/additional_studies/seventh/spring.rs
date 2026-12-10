use super::ink::*;

const INK: u32 = 0x323340;
const PAPER: u32 = 0xede0c3;
pub(super) fn shop(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0xd0b698, 0xf2e5c4);
    for col in 0..6 {
        let x = col as f32 * 183. - 26.;
        p.boxa(x - 7., 0., 1.7, 600., INK, 0.55);
        for j in 0..58 {
            let y = j as f32 * 11. + 2.;
            let mut u = x;
            while u < x + 144. {
                let w = 9. + hash(u as i32, j) * 26.;
                p.boxa(u, y, w, 6., INK, 0.36 + hash(u as i32, 6) * 0.37);
                u += w + 4.;
            }
        }
    }
    for i in 0..17000 {
        let x = rnd(i) * 1020.;
        let y = hash(i, 8) * 600.;
        p.boxa(x, y, 0.9, 4., PAPER, 0.39);
    }
    // The card sits on the newspaper, all its print shares one paper transform.
    p.boxa(140., 57., 759., 520., 0x281734, 0.33);
    p.rect(135., 45., 750., 518., PAPER);
    p.rect(161., 70., 698., 466., 0x554340);
    p.rect(164., 73., 692., 460., 0xecdcb9);
    p.rect(173., 82., 674., 448., 0x97756b);
    p.fade(175., 84., 670., 444., 0x6a908a, 0xe6c79c);
    p.oval(494., 312., 202., 202., 0xf7dfb0);
    for j in 0..19 {
        p.boxa(175., 364. + j as f32 * 8., 670., 3., 0x9d715d, 0.24);
    }
    p.egg(517., 431., 208., 39., 0., 0x664234, 0.44);
    p.boxa(736., 110., 72., 83., 0xffedc4, 0.85);
    for j in 0..9 {
        p.egg(773., 147., 7., 28., j as f32 * 0.35, 0xc45c4a, 0.49);
    }
    p.oval(773., 147., 9., 9., 0xffcc67);
    for i in 0..4 {
        p.stroke(
            (710., 159. + i as f32 * 8.),
            (820., 169. + i as f32 * 8.),
            1.6,
            INK,
            0.65,
        );
    }
}

fn curled(a: &mut Art, t: f32) {
    let breath = 3. * (t * 2.35).sin();
    a.egg(537., 313. - breath, 177., 142. + breath, -0.24, INK, 1.);
    a.egg(
        535.,
        309. - breath,
        167.,
        134. + breath,
        -0.24,
        0xbe6945,
        1.,
    );
    for j in 0..12 {
        let u = 3.41 + j as f32 * 0.239;
        let x = 536. + 164. * u.cos();
        let y = 306. - breath + (136. + breath) * u.sin();
        a.poly(
            &[
                (x - 13. * u.sin(), y + 10. * u.cos()),
                (x + 13. * u.sin(), y - 10. * u.cos()),
                (x - (44. + rnd(j) * 36.) * u.cos(), y - 66. * u.sin()),
            ],
            0x513a39,
        );
    }
    a.egg(504., 339., 110., 83., -0.13, 0x844535, 1.);
    a.egg(530., 344., 99., 64., -0.38, 0xf4deb7, 1.);
    for (x, y) in [(380., 370.), (451., 378.)] {
        a.egg(x, y, 48., 25., -0.12, INK, 1.);
        a.egg(x, y, 44., 22., -0.12, 0xffe6bf, 1.);
        for dx in [-14., -4.] {
            a.stroke((x + dx, y + 9.), (x + dx + 2., y + 18.), 2.3, INK, 0.76);
        }
    }
    let twitch = 10. * ease(0.82, 1., (t * 2.18).sin());
    a.poly(
        &[
            (305., 323.),
            (286. - twitch, 216. + twitch),
            (382., 261.),
            (437., 238.),
            (489., 199.),
            (476., 319.),
        ],
        INK,
    );
    a.poly(
        &[(312., 289.), (301. - twitch, 234. + twitch), (357., 266.)],
        0xdc9079,
    );
    a.poly(&[(420., 261.), (478., 218.), (467., 288.)], 0xdc9079);
    a.egg(394., 303., 98., 76., -0.03, INK, 1.);
    a.egg(394., 307., 91., 69., -0.03, 0xd67a4d, 1.);
    for j in -1i32..=1 {
        let x = 391. + j as f32 * 23.;
        a.poly(
            &[
                (x - 10., 239.),
                (x + 9., 238.),
                (x - j as f32 * 9., 280. - j.abs() as f32 * 11.),
            ],
            INK,
        );
    }
    for sign in [-1., 1.] {
        let x = 391. + sign * 44.;
        a.egg(391. + 21. * sign, 339., 32., 24., 0., 0xffe3b6, 1.);
        a.curve((x - 19., 301.), (x, 318.), (x + 19., 299.), 5., INK);
        a.curve(
            (391., 335.),
            (392. + 12. * sign, 348.),
            (391. + 23. * sign, 337.),
            2.5,
            INK,
        );
        for j in 0..3 {
            let y = 329. + j as f32 * 9.;
            a.stroke(
                (391. + 37. * sign, y),
                (391. + 131. * sign, y + (-15. + j as f32 * 12.)),
                2.,
                0xffedc7,
                0.96,
            );
        }
    }
    a.poly(&[(380., 324.), (402., 324.), (391., 336.)], INK);
    // A tapering tail wraps around the paws. Only its free tip stirs.
    for j in 0..=96 {
        let u = j as f32 / 96.;
        let phi = -0.11 + 2.46 * u;
        let x = 520. + 168. * phi.cos();
        let y = 313. + 118. * phi.sin() + ease(0.78, 1., u) * 8. * (t * 1.4).sin();
        let w = 36. - u * 17.;
        a.oval(
            x,
            y,
            w,
            w,
            if j % 21 < 8 || j > 84 { INK } else { 0xd47e49 },
        );
    }
}

pub(super) fn open(p: &mut Art, t: f32, a: &mut Art) {
    a.px.copy_from_slice(&p.px);
    curled(a, t);
    // A rising wash restores the old print, running along the fibres first.
    let u = ease(0.24, 10.4, t);
    let angle = -0.116 + 0.044 * u;
    let (sn, cs) = angle.sin_cos();
    let scale = 1.19 - 0.11 * u;
    p.all(|x, y, _| {
        let dx = (x - 510.) / scale;
        let dy = (y - 300.) / scale;
        let xx = 510. + dx * cs + dy * sn;
        let yy = 300. + dy * cs - dx * sn;
        let ink = a.at(xx, yy);
        let grain = hash(x as i32, y as i32);
        let q = ease(
            -0.15,
            0.12,
            u * 1.48 - 0.24 - xx * 0.00098 + noise(x * 0.023, y * 0.019) * 0.18,
        );
        let v = 0.33 * ink[0] + 0.53 * ink[1] + 0.14 * ink[2];
        let b = mix(grad(0x282938, 0xf1dfbc, v), ink, q);
        mul(
            b,
            0.88 + 0.19 * grain + 0.045 * (xx * 1.22).sin() * (yy * 1.22).sin(),
        )
    });
    // Render the woody skeleton first. A later stretch of bark must never
    // overprint the petals that have already opened at a lower node.
    let mut buds = Vec::with_capacity(2 * 24 * 4);
    for side in [0, 1] {
        let mut prev = if side == 0 {
            (-32., 495.)
        } else {
            (1076., 530.)
        };
        for j in 1..=24 {
            let f = j as f32 / 24.;
            let sign = if side == 0 { 1. } else { -1. };
            let end = (
                (if side == 0 { -32. } else { 1076. })
                    + sign
                        * ((405. - side as f32 * 117.) * f - 49. * (f * 6. + side as f32).sin()
                            + 10. * (f * 19.).sin()),
                511. - (448. - side as f32 * 135.) * f + 13. * (5. * f).cos(),
            );
            let end = if side == 0 { (end.0, end.1 - 20.) } else { end };
            branch(p, prev, end, 19. - f * 16.);
            let i = j + side * 35;
            let tip = (
                end.0 + sign * (hash(i, 5) - 0.55) * 187.,
                end.1 - 40. - rnd(i) * 42.,
            );
            branch(p, end, tip, 3.);
            for k in 0..4 {
                let h = [0.09, 0.42, 0.67, 1.][k as usize];
                let s = ease(
                    1. + f * 4. + hash(i, k) * 3.,
                    3.1 + f * 4. + hash(i, k) * 3.,
                    t,
                );
                let x = lerp(end.0, tip.0, h);
                let y = lerp(end.1, tip.1, h);
                if s > 0.01 {
                    let radius = s * (8.5 + hash(k, i) * 12.);
                    let node = (x, y);
                    let angle = if k % 2 == 0 { -2.35 } else { -0.65 };
                    let pos = rot(x, y, if k == 3 { 0. } else { radius * 0.63 }, angle);
                    p.line(node, pos, 2.1, 0x684039);
                    buds.push((pos, radius, hash(i, k)));
                }
            }
            prev = end;
        }
    }
    for ((x, y), r, q) in buds {
        flower(p, x, y, r, q, t);
    }
    for j in 0..39 {
        let u = ((t - 4.) * (0.09 + 0.055 * rnd(j)) - hash(j, 8) * 1.3).max(0.);
        let x = 95. + hash(j, 19) * 755. + 70. * (u * 7. + j as f32).sin();
        if u > 0. {
            p.egg(x, 710. * u - 50., 9., 4.5, u * 14., 0xffb5aa, 0.9);
        }
    }
}
fn branch(p: &mut Art, a: Pt, b: Pt, w: f32) {
    p.line(a, b, w, 0x432936);
    p.stroke(a, b, w * 0.38, 0x926054, 0.66);
}
fn flower(p: &mut Art, x: f32, y: f32, r: f32, q: f32, t: f32) {
    for k in 0..5 {
        let phi = q * 6. + k as f32 * TAU / 5. + 0.14 * (t * 2. + q * 6.).sin();
        let (u, v) = rot(x, y, r * 0.54, phi);
        p.egg(
            u,
            v,
            0.62 * r,
            0.4 * r,
            phi,
            if q < 0.38 {
                0xffddd0
            } else if q < 0.71 {
                0xea7982
            } else {
                0xc94459
            },
            0.96,
        );
    }
    p.oval(x, y, r * 0.23, r * 0.23, 0xffbd51);
}
