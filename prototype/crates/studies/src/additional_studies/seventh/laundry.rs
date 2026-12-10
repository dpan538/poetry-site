use super::ink::*;
pub(super) fn spin(p: &mut Art, t: f32) {
    for (j, x) in [175., 510., 845.].into_iter().enumerate() {
        let stop = [8., 12.5, 23.][j];
        let s = t.min(stop);
        let z = (s - stop + 3.).max(0.);
        let phase = (s - z * z / 6.) * [2.25, 2.74, 2.05][j];
        let run = 1. - ease(stop - 3., stop, t);
        let (sn, cs) = phase.sin_cos();
        let cloth = [
            [0xc9dedb, 0xfef5dc, 0x889c9d, 0x6694a7],
            [0x983f48, 0xf6a169, 0x64213d, 0xedcdc0],
            [0x253754, 0x337880, 0x193043, 0x85b8bf],
        ][j];
        let mut folds = [(0., 0., 0., 0., [0.; 3]); 11];
        for (k, item) in folds.iter_mut().enumerate() {
            let u = (phase / TAU + rnd(k as i32 * 77 + j as i32)).fract();
            let a = 1.38 + u.min(0.67) * 4.84;
            let fall = ((u - 0.67) / 0.33).max(0.);
            let size = 49. + 19. * rnd(k as i32 + 712);
            let vx = (a.cos() * (1. - fall) + 1.38_f32.cos() * fall) * size;
            let vy = (a.sin() + (1.38_f32.sin() - a.sin()) * fall * fall) * size;
            let relax = ease(stop - 2.6, stop, t);
            let ang = a * 0.8 + (TAU - 0.67 * 4.84 * 0.8) * fall;
            *item = (
                lerp(vx, (k % 4) as f32 * 43. - 64., relax),
                lerp(vy, 27. + (k / 4) as f32 * 26., relax),
                ang.cos(),
                ang.sin(),
                c(cloth[k % 4]),
            );
        }
        p.area(x - 114., 207., x + 114., 435., |i, v, b| {
            let u = i - x;
            let y = v - 321.;
            let r = u * u + y * y;
            if r > 113. * 113. {
                return b;
            }
            let a = u * cs + y * sn;
            let d = y * cs - u * sn;
            let mut ink = grad(0x101a2b, 0x5d8795, (y + 75.) / 190.);
            if r > 90. * 90. {
                ink = mul(
                    ink,
                    if (a + 200.).rem_euclid(12.) < 4. && (d + 200.).rem_euclid(12.) < 5. {
                        0.47
                    } else {
                        1.35
                    },
                )
            }
            // Composite from the glass inward. An opaque fold hides all
            // the fabric behind it, including its fine lighting calculation.
            let mut front = [0.; 3];
            let mut through = 1.;
            for &(cx, cy, k, l, col) in folds.iter().rev() {
                let m = u - cx;
                let n = y - cy;
                if m.abs() > 77. || n.abs() > 77. {
                    continue;
                }
                let q = (m * k + n * l) / 62.;
                if q.abs() >= 1. {
                    continue;
                }
                let h = (n * k - m * l) / 34. + 0.29 * (q * 4.).sin();
                let f = q * q + h * h;
                if f < 1. {
                    let lit = mul(
                        col,
                        0.74 - 0.3 * h
                            + 0.13 * (q * 10. + h * 4.).sin()
                            + 0.085 * (q * 24. - h * 5. + (h * 4.).sin()).sin()
                            + 0.042 * (h * 29. + q * 14.).cos(),
                    );
                    let alpha = ((1. - f) * 7.).min(1.);
                    for ch in 0..3 {
                        front[ch] += through * alpha * lit[ch];
                    }
                    through *= 1. - alpha;
                    if through == 0. {
                        break;
                    }
                }
            }
            for ch in 0..3 {
                ink[ch] = front[ch] + through * ink[ch];
            }
            let level = 36.
                + 75. * ease(stop - 3., stop, t)
                + (u * 0.048 + phase * 2.).sin() * 4. * run
                + (u * 0.09 - phase).cos() * 3. * run;
            if y > level {
                ink = mix(ink, c(0x77989f), 0.25 + 0.13 * (y - level).min(2.))
            }
            if (y - level).abs() < 2.3 {
                ink = mix(ink, c(0xe4ffff), 0.6)
            }
            ink = mul(ink, 1. - 0.63 * ease(7900., 12769., r));
            mix(
                ink,
                c(0xbdebf6),
                0.32 * ease(54., 22., (u + 0.63 * y + 65.).abs())
                    + 0.12 * ease(16., 10., (u + 0.63 * y + 28.).abs()),
            )
        });
        for i in 0..32 {
            let u = 163. * rnd(i + 100) - 81.;
            let y =
                356. + 75. * ease(stop - 3., stop, t) + (phase * 2. + u * 0.048).sin() * 4. * run
                    - 9. * rnd(i);
            p.egg(x + u, y, 1. + rnd(i + 60) * 3., 2., 0., 0xe8ffff, 0.5)
        }
        p.arc(x, 321., 106., 106., 3.44, 4.52, 3.8, 0xc0e2e8);
        p.arc(x, 321., 109., 109., 0.24, 1.3, 2., 0x7dc7d6);
    }
}
