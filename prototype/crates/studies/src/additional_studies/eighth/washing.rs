use super::*;
// A glazed blue-green tiled shower wall, a recessed shelf, a single overhead light.
pub(super) fn window(p: &mut Art) {
    p.all(|x, y, _| {
        let u = x + 6.;
        let v = y + 33.;
        let a = u.rem_euclid(126.);
        let b = v.rem_euclid(194.);
        let side = a.min(126. - a);
        let end = b.min(194. - b);
        let d = side.min(end);
        let speck = hash((u / 126.) as i32, (v / 194.) as i32);
        let glaze = 0.18
            + 0.24 * speck
            + 0.1 * noise(x * 0.012, y * 0.011)
            + 0.1 * noise(x * 0.059, y * 0.04);
        let tile = grad(0x163d40, 0x699e98, glaze);
        let rim = 0.29 * ease(5., 1., d) * (if a < 6. || b < 6. { 1. } else { -0.3 });
        let k = 0.54 + 0.5 * ease(685., 10., y) + 0.31 * ease(430., 0., (x - 703.).abs());
        mix(mul(tile, k + rim), c(0x9ca99e), 0.42 * ease(2.4, 0.74, d))
    });
    p.glow(723., 0., 327., 431., 0xfff8cf, 0.51);
    // A recessed niche and its lip, with pump bottles sitting on the sill.
    p.fade(18., 273., 326., 265., 0x385753, 0x708886);
    p.poly(
        &[(18., 274.), (36., 291.), (36., 511.), (18., 535.)],
        0x293f3c,
    );
    p.poly(
        &[(344., 274.), (329., 291.), (329., 511.), (344., 535.)],
        0x71928b,
    );
    p.poly(
        &[(18., 535.), (36., 511.), (329., 511.), (344., 535.)],
        0xabc4ba,
    );
    p.fade(15., 534., 332., 10., 0x7d9486, 0x254344);
    for (x, y, w, lo, hi) in [
        (91., 363., 35., 0x502718, 0xb97831),
        (185., 391., 38., 0x29423c, 0x497c69),
        (272., 345., 33., 0x948778, 0xe8ddbf),
    ] {
        p.egg(x - 3., 518., w + 9., 7., 0., 0x142127, 0.69);
        p.rect(x - 11., y - 28., 22., 34., 0x536861);
        p.line((x, y - 28.), (x, y - 41.), 7., 0xadbbae);
        p.line((x - 11., y - 42.), (x + 24., y - 42.), 8., 0x536760);
        p.line((x - 10., y - 45.), (x + 24., y - 45.), 1.8, 0xdbe0cb);
        p.area(x - w, y - 13., x + w, 521., |u, v, b| {
            let k = (u - x) / w;
            if v < y - 13. + 19. * k.powi(4) || v > 520. - 5. * k * k {
                return b;
            }
            let f = 0.12 + 0.7 * (1. - k * k) + 0.47 * ease(0.24, 0., (k - 0.62).abs());
            let col = grad(lo, hi, f);
            if v > y + 38. && v < y + 91. && k.abs() < 0.8 {
                let dark = (v - y > 57. && v - y < 61.) || (v - y > 70. && v - y < 73.);
                return mul(c(if dark { 0x5d5948 } else { 0xdedbc3 }), 0.68 + 0.26 * f);
            }
            col
        })
    }
    // Brushed steel wall arm and bell. The ellipse below is shared by the nozzle grid.
    p.oval(214., 88., 34., 36., 0x1b2b30);
    p.oval(214., 87., 30., 32., 0xbac7c6);
    p.oval(214., 86., 24., 26., 0x576a6a);
    for (d, w, col) in [
        (6., 23., 0x273337),
        (1., 22., 0x677a7c),
        (-4., 9., 0xe9ebe1),
        (-7., 3., 0xffffff),
    ] {
        p.line((214., 87. + d), (497., 87. + d), w, col);
        p.curve(
            (497., 87. + d),
            (534. - d, 87. + d),
            (534. - d, 125.),
            w,
            col,
        )
    }
    p.fade(512., 109., 44., 29., 0xe9e3ce, 0x363e43);
    p.area(374., 123., 694., 191., |x, y, b| {
        let u = (x - 534.) / 160.;
        if y < 126. + 50. * u.abs().powf(1.65) {
            return b;
        }
        let k = 0.33 + 0.22 * (u * 11.).sin() + 0.47 * ease(0.22, 0., (u + 0.35).abs()) + 0.29 * u;
        grad(0x1b292f, 0xf5ebd6, k)
    });
    for (y, r, h, col) in [
        (187., 164., 28., 0x253538),
        (183., 164., 26., 0xdfe7dd),
        (190., 162., 26., 0x809291),
        (191., 153., 22., 0x223337),
    ] {
        p.oval(534., y, r, h, col)
    }
    for j in 0..95 {
        let (x, y) = nozzle(j);
        p.oval(x, y, 3.4, 1.8, 0x8eaaa8);
        p.oval(x, y + 1., 2.2, 1.4, 0x344446)
    }
    p.glow(608., 162., 64., 52., 0xfff7ce, 0.43);
    grain(p, 0.056)
}
fn nozzle(i: i32) -> Pt {
    let a = i as f32 * 2.39996;
    let r = ((i as f32 + 0.5) / 95.).sqrt();
    (534. + r * 146. * a.cos(), 191. + r * 19. * a.sin())
}
// Two separable passes model the soft view beyond the glass. Refraction
// inside a bead still samples the sharper, inverted image of the far wall.
fn defocus(p: &mut Art) {
    let mut scratch = vec![[0.; 3]; p.px.len()];
    let r = (13. / p.unit).round().max(1.) as usize;
    let norm = 1. / (2 * r + 1) as f32;
    for _ in 0..2 {
        for vertical in [false, true] {
            let (src, dst, n, lines, step) = if vertical {
                (&scratch, &mut p.px, p.h, p.w, p.w)
            } else {
                (&p.px, &mut scratch, p.w, p.h, 1)
            };
            for row in 0..lines {
                let base = if vertical { row } else { row * p.w };
                let at = |i: usize| base + i.min(n - 1) * step;
                let mut acc = src[base].map(|v| v * (r + 1) as f32);
                for i in 1..=r {
                    for k in 0..3 {
                        acc[k] += src[at(i)][k]
                    }
                }
                for i in 0..n {
                    dst[at(i)] = acc.map(|v| (v * norm).clamp(0., 1.));
                    let prev = src[at(i.saturating_sub(r))];
                    let next = src[at(i + r + 1)];
                    for k in 0..3 {
                        acc[k] += next[k] - prev[k]
                    }
                }
            }
        }
    }
}
fn light(b: Color, q: f32) -> Color {
    mix(b, c(0xcadcd3), 0.12 * q)
}
fn shower(p: &mut Art, t: f32) {
    let pressure = ease(0.45, 1.69, t) * ease(14.55, 13.4, t);
    for i in 0..95 {
        let (x, y) = nozzle(i);
        let v = 537. + rnd(i) * 107.;
        let dx = (x - 534.) * 0.93;
        let jet = |q: f32| (x + dx * q, y + v * q + 485. * q * q);
        // Trace the parcels back to their own emission time. Flow breaks up
        // farther below the head. Nothing remains suspended when the tap shuts.
        for j in 0..12 {
            let f = j as f32 * 0.047;
            let source = t - f;
            let a = ease(0.43 + 0.27 * rnd(i), 1.46, source)
                * ease(14.43, 13.63 + 0.33 * rnd(i), source);
            if a < 0.02 {
                continue;
            }
            let width = (1.03 + hash(i, 6) * 1.31) * (1. - f);
            let weight = a * (0.13 + 0.25 * rnd(i)) * ease(0.58, 0.17, f);
            p.stroke(jet(f), jet(f + 0.047), width, 0xe5faff, weight)
        }
        for j in 0..10 {
            let birth = (t * 1.86 + hash(i, j + 9)).floor();
            let f = (t * 1.86 + hash(i, j + 9) - birth) / 1.86;
            let emitted = t - f;
            let a = ease(0.43 + 0.27 * rnd(i), 1.46, emitted)
                * ease(14.43, 13.63 + 0.33 * rnd(i), emitted);
            if a < 0.02 {
                continue;
            }
            let (u, w) = jet(f);
            let r = hash(i + j * 69, birth as i32);
            let end = jet(f + 0.009 + 0.025 * r);
            let bias = (r - 0.5) * f * f * 22.;
            p.stroke(
                (u + bias, w),
                (end.0 + bias, end.1),
                1.3 + r,
                0xf6ffff,
                a * (0.18 + 0.51 * r),
            );
        }
        if i % 7 == 0 && t > 14.1 {
            let since = t - 14.2 - rnd(i) * 2.92;
            if (-0.5..1.).contains(&since) {
                let d = since.max(0.);
                let h = y + d * d * 860.;
                p.egg(
                    x,
                    h,
                    3.3,
                    4. + d * 4.,
                    0.,
                    0xf1ffff,
                    ease(-0.5, 0., since) * 0.86,
                )
            }
        }
    }
    p.glow(518., 557., 392., 383., 0xd9f1ef, pressure * 0.12);
}

// Fine mist rises from the warm splash zone behind the glass. Its front
// reaches the top later, then dissipates from the bottom when the water stops.
fn vapour(p: &mut Art, t: f32) {
    let fog = ease(1.4, 11.8, t) * ease(24., 14., t);
    if t < 0.84 {
        return;
    }
    p.all(|x, y, b| {
        let height = 600. - y;
        let arrival = t - height / 96.;
        let warm = ease(0.85, 3.53, arrival) * ease(17.67, 13.75, arrival);
        let z = height - t * 96.;
        let gust = noise(0.0048 * x + 4., 0.0049 * z);
        let bend = 66. * (gust - 0.5) + 39. * (z * 0.008 + x * 0.002).sin();
        let cloud = noise((x + bend) * 0.008, z * 0.007 + gust * 0.66);
        let wisp = noise((x - bend * 0.42) * 0.016, z * 0.012 + cloud * 1.52);
        let plume = ease(515., 95., (x - 545. + bend * 1.3).abs() - 0.19 * height);
        let density = ease(0.28, 0.83, 0.66 * cloud + 0.34 * wisp);
        let light = ease(460., 40., (x - 689.).abs());
        let steam = warm * plume * (0.05 + 0.43 * density) * (0.78 + 0.36 * light);
        let pane = fog * (0.035 + 0.16 * ease(0.24, 0.81, noise(x * 0.007, y * 0.008)));
        mix(mix(b, c(0xe4f0e9), steam), c(0xbbd8d2), pane)
    })
}
fn drop(p: &mut Art, base: &Art, x: f32, y: f32, r: f32, s: f32, q: f32) {
    if r < 0.6 {
        return;
    }
    p.area(
        x - r - 2.,
        y - r * s - 2.,
        x + r + 2.,
        y + r * s + 3.,
        |u, v, b| {
            let a = (u - x) / r;
            let h = (v - y) / (r * s);
            let a = a * (1. - 0.19 * h);
            let d = a.hypot(h);
            if d > 1.1 {
                return b;
            }
            let l = 1. - d * d;
            let mut col = light(base.at(x - a * (54. + r * 5.), y - h * (76. + r * 6.)), q);
            col = mul(col, 0.89 + 0.43 * h - 0.37 * ease(0.62, 0.95, d));
            let glint = ease(0.30, 0., (a + 0.35).hypot(h + 0.54))
                + 0.7 * ease(0.17, 0., (d - 0.82).abs()) * ease(0.16, 0.76, h)
                + 0.45 * ease(0.12, 0., (l - 0.09).abs()) * ease(-0.12, -0.9, a);
            mix(
                b,
                mix(col, c(0xfffce5), glint * (0.90 + q * 0.28)),
                ease(1.09, 0.87, d) * (0.65 + 0.35 * ease(1., 8., r)),
            )
        },
    )
}
// x, y, release time, radius, free sliding speed, and distance to a dry patch.
// The second large bead follows the wet path cleared by the first one.
const RUNS: [(f32, f32, f32, f32, f32, f32); 7] = [
    (455., 75., 0.57, 15., 162., 740.),
    (821., 176., 1.89, 6.6, 112., 169.),
    (240., 364., 2.86, 8.7, 135., 363.),
    (455., 75., 6.18, 13.8, 224., 730.),
    (617., 26., 8.62, 12.2, 128., 346.),
    (132., 122., 10.73, 7.3, 103., 226.),
    (768., 261., 14.13, 9.5, 145., 491.),
];
fn travel(i: usize, t: f32) -> f32 {
    let (_, _, start, _, speed, stop) = RUNS[i];
    let age = (t - start).max(0.);
    let tau = if i == 3 { 0.14 } else { 0.31 };
    let d = speed * (age - tau * (1. - (-age / tau).exp()));
    // A small bead can pin again as it meets a drier part of the glass.
    let brake = (d - stop + 28.).max(0.);
    d.min(stop - 28.) + 28. * (1. - (-brake / 28.).exp())
}
fn contact(i: usize, j: i32) -> (f32, f32) {
    let seed = if i == 3 { 0 } else { i as i32 };
    (
        68. + j as f32 * 117. + hash(seed + 11, j) * 49.,
        (hash(j + 29, seed) - 0.5) * 8.,
    )
}
fn route(i: usize, d: f32) -> f32 {
    let mut x = RUNS[i].0;
    for j in 0..5 {
        let (y, dx) = contact(i, j);
        x += dx * ease(y - 17., y + 6., d)
    }
    x
}
pub(super) fn water(p: &mut Art, base: &Art, t: f32) {
    shower(p, t);
    vapour(p, t);
    defocus(p);
    // Fine, stationary texture on the pane breaks up flat defocused tones.
    p.all(|x, y, b| mul(b, 0.962 + 0.076 * hash(x as i32, y as i32)));
    let q = ease(1., 11., t) * ease(22., 15., t);
    let front: [f32; RUNS.len()] = std::array::from_fn(|i| travel(i, t));
    // Condensation is cleared only *after* a running drop has passed.
    for j in 0..1040 {
        let x = rnd(j) * 1020.;
        let y = hash(j, 35) * 600.;
        let r = 1.24 + hash(j, 80).powi(5) * 8.6;
        let mut size = r * (0.49 + 0.51 * ease(hash(j, 26) * 8., hash(j, 26) * 8. + 3., t));
        for (i, (x0, y0, _, radius, _, _)) in RUNS.into_iter().enumerate() {
            let d = y - y0;
            if d < -radius || d > front[i] + radius || (x - x0).abs() > 34. {
                continue;
            }
            if (x - route(i, d)).abs() < r * 0.7 + radius * 0.79 {
                size *= ease(d + radius * 0.1, d - radius, front[i])
            }
        }
        drop(p, base, x, y, size, 1.02 + 0.11 * hash(j, 12), q);
    }
    for (i, (x0, y0, start, r, speed, stop)) in RUNS.into_iter().enumerate() {
        let d = front[i];
        let age = t - start;
        if i == 3 && age < -1.6 {
            continue;
        }
        let moving = (d - travel(i, t - 0.04)) / (0.04 * speed);
        let fade = ease(stop / speed + 3.7, stop / speed + 0.1, age);
        if d > 0. && fade > 0.001 {
            // The cleared film is translucent with a short refracting meniscus,
            // narrowing behind the bead. It becomes misted over again.
            p.area(x0 - 32., y0, x0 + 32., (y0 + d).min(600.), |x, y, b| {
                let v = y - y0;
                let behind = d - v;
                let u = x - route(i, v);
                let neck = ease(45., 0., behind);
                let w = r * (0.14 + 0.15 * noise(v * 0.041, x0) + 0.41 * neck);
                let film = ease(w + 1.6, w - 0.6, u.abs())
                    * ease(0., 18., v)
                    * fade
                    * ease(speed * 2.35, 0., behind);
                let edge = ease(1.45, 0., (u.abs() - w * 0.69).abs());
                let lens = mul(
                    light(base.at(x + u * 2., y - 6.), q),
                    1.04 + edge * 0.23 * u / w,
                );
                mix(b, lens, film * (0.52 + 0.34 * neck))
            });
        }
        let mut volume = r.powi(3);
        for j in 0..5 {
            let (v, _) = contact(i, j);
            if v + y0 > 600. || v > stop || i == 3 {
                continue;
            }
            let small = r * (0.32 + 0.25 * hash(j, i as i32 + 93));
            let joined = ease(v - r - small, v, d);
            drop(
                p,
                base,
                route(i, v + 6.),
                y0 + v,
                small * (1. - joined),
                1.09,
                q,
            );
            volume += joined * small.powi(3);
        }
        let growth = if i == 3 {
            ease(-1.6, 0., age)
        } else {
            0.66 + 0.34 * ease(-1.9, 0., age)
        };
        let stretch = 1.07 + 0.45 * moving;
        if y0 + d < 650. {
            drop(
                p,
                base,
                route(i, d),
                y0 + d,
                volume.cbrt() * growth / stretch.sqrt(),
                stretch,
                q,
            )
        }
    }
    drop(p, base, 455., 75., 12.5 * ease(12., 18., t), 1.08, q);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beads_do_not_reverse_or_slide_before_release() {
        for (i, (_, _, start, _, speed, stop)) in RUNS.into_iter().enumerate() {
            assert_eq!(travel(i, start), 0.);
            let mut last = 0.;
            for k in 0..=432 {
                let d = travel(i, k as f32 / 24.);
                assert!(d >= last && d <= stop && d - last <= speed / 24. + 0.001);
                assert!((route(i, d) - route(i, last)).abs() < 2.7);
                last = d;
            }
        }
        for y in 0..600 {
            assert_eq!(route(0, y as f32), route(3, y as f32))
        }
    }
}
