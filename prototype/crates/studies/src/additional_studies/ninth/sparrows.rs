use super::*;

pub(super) fn morning(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x719bbb, 0xffecc8);
    p.glow(736., 156., 385., 300., 0xffefbd, 0.92);
    p.oval(736., 156., 62., 62., 0xfffbe4);
    ridge(p, 491., 181., 2.1, 0xb2b4bc);
    for i in 0..17 {
        let x = 73. * i as f32 - 65.;
        let y = 385. + 88. * rnd(i + 71);
        let h = 38. + 35. * rnd(i + 83);
        p.rect(x - 58., y, 116., 170., 0x736968);
        p.rect(x + 16., y - 61., 16., 66., 0x786762);
        p.poly(
            &[
                (x - 70., y),
                (x, y - h),
                (x + 70., y),
                (x + 62., y + 7.),
                (x - 63., y + 7.),
            ],
            0xece8dc,
        );
        p.line((x, y - h), (x - 70., y), 9., 0xfff8e2);
        for dx in [-34., 17.] {
            p.rect(x + dx, y + 24., 21., 42., 0x384151)
        }
    }
    for i in 0..21 {
        let x = 1020. * rnd(11 + i);
        let y = 250. + 290. * rnd(i + 75);
        let trunk = rnd(i + 45) * 84. - 42.;
        taper(
            p,
            (x, 600.),
            (x + trunk, y + 132.),
            (x, y),
            14.,
            2.,
            0x545265,
        );
        for j in 0..6 {
            let a = (x + 0.4 * trunk, y + 29. + 32. * j as f32);
            let dx = (hash(i, j) - 0.5) * 240.;
            taper(
                p,
                a,
                (a.0 + dx, a.1 - 37.),
                (x + dx * 1.1, a.1 - 123.),
                7.,
                0.8,
                0x565469,
            )
        }
    }
    soften(p, 6.);
    soften(p, 4.);
    for i in 0..83 {
        let x = rnd(i) * 1020.;
        let y = 380. + rnd(i + 811) * 220.;
        let r = 2. + 15. * rnd(817 + i);
        p.egg(x, y, r, r, 0., 0xfff9dd, 0.05 + 0.21 * rnd(127 + i));
    }
    p.curve((0., 149.), (480., 265.), (1020., 245.), 2.1, 0x656576);
    p.curve((0., 163.), (490., 278.), (1020., 266.), 1.2, 0x747480);
    taper(
        p,
        (-40., 310.),
        (107., 174.),
        (196., -40.),
        45.,
        6.,
        0x30232a,
    );
    taper(p, (110., 127.), (233., 72.), (367., -8.), 10., 1., 0x39262c);
    taper(
        p,
        (160., 106.),
        (253., 134.),
        (316., 94.),
        5.,
        0.8,
        0x442e2d,
    );
    p.curve((177., 101.), (238., 118.), (272., 101.), 5., 0xf5f3e7);
}
use super::figure::*;
#[derive(Clone, Copy)]
struct Perch {
    u: f32,
    release: f32,
    dir: f32,
    size: f32,
}
const BIRDS: [Perch; 4] = [
    Perch {
        u: 288.,
        release: 5.07,
        dir: -1.,
        size: 1.12,
    },
    Perch {
        u: 445.,
        release: 7.2,
        dir: 1.,
        size: 0.98,
    },
    Perch {
        u: 600.,
        release: 3.35,
        dir: 1.,
        size: 1.07,
    },
    Perch {
        u: 751.,
        release: 8.8,
        dir: -1.,
        size: 0.87,
    },
];

fn branch(u: f32, t: f32) -> Pt {
    // The thick end is clamped. Removing a point load acts most strongly
    // near the tip, with a short rebound and a slower return.
    let mut y = 458. - u * 0.24 + 14. * (u * 0.008).sin() + 6. * (u * 0.019).sin();
    for perch in BIRDS {
        let d = t - perch.release;
        let a = perch.u;
        let along = u.max(0.);
        let (j, k) = (along.min(a) / 760., along.max(a) / 760.);
        let bend = 6.8 * perch.size * j * j * (3. * k - j);
        let contact = ease(-0.28, -0.09, d) * ease(0.055, -0.05, d);
        let rebound = if d < 0. {
            0.
        } else {
            1. - (-3.34 * d).exp() * ((d * 17.).cos() + 0.196 * (17. * d).sin())
        };
        y += bend * (0.125 * contact - rebound);
    }
    (u, y + 0.0021 * u * (t * 1.8).sin())
}
fn bark(u: f32) -> f32 {
    35. * (1. - u / 1030.).max(0.).powf(1.5) + 1.
}
fn perch_top(u: f32, t: f32) -> Pt {
    let (x, y) = branch(u, t);
    (x, y - bark(u) * 0.48)
}

fn feathers(p: &mut Art, f: Frame, beat: f32, open: f32, near: bool) {
    let fade = if near { 1. } else { 0.86 };
    let offset = if near { -1. } else { 1. };
    let [deep, brown, light] = if near {
        [0x39262a, 0x69412e, 0xbb8757]
    } else {
        [0x453336, 0x654333, 0xac7b55]
    };
    // Only the projected span changes with the stroke. Distal feathers
    // lag the wrist, and overlap more as the wrist folds on the upstroke.
    let lift = |q: f32| {
        let a = beat - q * 0.51;
        let theta = 0.22 + 1.19 * a.cos();
        let tuck = 1. - 0.39 * (-a.sin()).max(0.);
        (
            q * (theta.cos() * offset * 17. - 12. - 13. * (1. - tuck)),
            q * (-theta.sin() * 105. * tuck) * fade,
        )
    };
    let root = if near { (8., -10.) } else { (12., -13.) };
    let arm = |q: f32| {
        let (u, v) = lift(q);
        let folded = quad(root, (-16., -34.), (-60., 8.), q);
        let reach = (root.0 + 12. * (q * PI).sin() + u, root.1 + v);
        let o = point(folded, reach, open);
        f.at(o.0, o.1)
    };
    let end = |q: f32| {
        let (u, v) = lift(0.14 + 0.86 * q);
        let chord = 21. * (1. - q) + 36. * (q * PI).sin().max(0.).powf(0.89);
        let folded = quad((2., 5.), (-27., 18.), (-64., 11.), q);
        let air = 1.3 * (q * PI * 11.).sin();
        let gap = 8. * q + 7. * (q * 3.).sin();
        let fan = (
            root.0 + u - chord - gap + air,
            root.1 + v + 7. * (1. - q) - 0.82 * air * beat.cos(),
        );
        let o = point(folded, fan, open);
        f.at(o.0, o.1)
    };
    let mut fan = [(0., 0.); 42];
    for j in 0..=20 {
        let r = j as f32 / 20.;
        fan[j] = arm(r);
        fan[41 - j] = end(r);
    }
    p.poly(&fan, deep);
    let scale = len(f.x);
    for j in (0..14).rev() {
        let q = (j as f32 + 0.48) / 14.;
        let a = arm(q * 0.79);
        let b = end(q);
        let back = end((q - 0.033).max(0.));
        let tip = end((q + 0.033).min(1.));
        let n = point(a, b, 0.6);
        let curve = shift(point(n, b, 0.46), -2. * f.x.0, 0.49 * scale);
        let w = point(arm(q * 0.81), tip, 0.52);
        let near = point(arm(q * 0.73), back, 0.52);
        p.poly(
            &[a, w, tip, b, back, near],
            if j % 3 == 1 { deep } else { brown },
        );
        p.stroke(n, curve, 0.89 * scale, light, 0.46);
        p.stroke(curve, b, 0.86 * scale, light, 0.5)
    }
    // Pale covert bars wrap around the forewing rather than remaining
    // fixed, even as the strong backlight shows through the primary tips.
    for j in 0..=20 {
        let q = j as f32 / 20.;
        let b = arm(q);
        let a = arm((q - 0.05).max(0.));
        let d = end(q);
        let c = end((q - 0.05).max(0.));
        let h = 0.46 + 0.06 * (q * 12.).sin();
        p.poly(&[a, b, point(b, d, h), point(a, c, h)], brown);
        p.stroke(
            point(a, c, 0.27),
            point(b, d, 0.27),
            2.4 * scale,
            light,
            0.91,
        );
        p.stroke(a, b, 1.45 * scale, 0xf5c482, 0.86);
        if (0.08..0.55).contains(&q) {
            p.stroke(
                point(a, c, 0.49),
                point(b, d, 0.49),
                2.21 * scale,
                0xffe0ae,
                0.93,
            )
        }
    }
}

fn flight_path(b: Perch, t: f32) -> Pt {
    let d = (t - b.release).max(0.);
    let (x, y) = perch_top(b.u, t.min(b.release));
    // A short push precedes the first downstroke. Resolve the resulting
    // velocity into upward flight and a growing horizontal component.
    let up = 236. * d + 47. * (1. - (-5.4 * d).exp());
    (x + b.dir * (127. * d + 154. * d * d), y - up)
}
fn bird(p: &mut Art, b: Perch, t: f32, seed: i32) {
    let peri = flight_path(b, t);
    if peri.1 < -166. {
        return;
    }
    let size = b.size;
    let age = t - b.release;
    let crouch = ease(-0.44, -0.138, age) * ease(0.006, -0.134, age);
    let extend = ease(-0.146, 0.08, age);
    let open = ease(-0.161, 0.072, age);
    let tuck = ease(0., 0.164, age);
    let phase = 3.93 + 0.58 * rnd(317 + seed);
    let beat = age * TAU * phase;
    let beat_rise = ease(0.02, 0.16, age) * 4.3 * (beat - 0.48).cos();
    let nod = ease(0.62, 0.98, (t * 3.14 + seed as f32 * 7.1).sin()) * (1. - open);
    let chest = shift(
        peri,
        b.dir * size * (5. * crouch + 7. * extend),
        size * (-41. + crouch * 7.3 - extend * 9. + beat_rise),
    );
    let pitch = -0.053 * extend - 0.21 * ease(0.46, 0.15, age) * extend + 0.031 * nod;
    let f = Frame::rotated(chest, b.dir * size, size, pitch * b.dir);
    if open > 0.001 {
        feathers(p, f, beat, open, false)
    }
    for j in [-1., 1.] {
        let x = b.u + j * 9. * b.dir * size;
        let rest = perch_top(x, t.min(b.release));
        let lift_off = shift(
            rest,
            peri.0 - b.u,
            peri.1 - perch_top(b.u, t.min(b.release)).1,
        );
        let pad = point(lift_off, f.at(-29. + j * 5., 14.), tuck);
        let ankle = point(
            f.at(-5. + j * 9., 24. - crouch * 5.),
            f.at(-25. + j * 4., 12.),
            tuck,
        );
        let u = b.dir * size;
        p.line(f.at(j * 8., 15.), ankle, size * 3.24, 0x6b422e);
        p.line(ankle, pad, size * 2.17, 0x884629);
        let grip = (1. - tuck) * size;
        for dir in [-0.57, 1.] {
            p.curve(
                shift(pad, -dir * 0.83 * u, -0.75 * grip),
                shift(pad, dir * 6. * u, -0.9 * grip),
                shift(pad, dir * 6.6 * u, 4.2 * grip),
                size * 1.89,
                0x442724,
            )
        }
    }
    let tail = Frame::rotated(
        f.at(-25., -1.),
        size * b.dir,
        size,
        (pitch - 0.29 + 0.44 * extend + 0.065 * nod) * b.dir,
    );
    tail.shape(
        p,
        &[
            (0., -11.),
            (-25., -9.),
            (-64., -4.),
            (-63., 3.),
            (-55., 6.),
            (-4., 9.),
        ],
        0x38272a,
    );
    for j in 0..4 {
        let v = j as f32 * 3.;
        tail.line(p, (-13., v - 6.), (-59., v - 4.), 1.4, 0xa47955, 0.68)
    }
    f.shape(
        p,
        &[
            (-48., 0.78),
            (-28., -19.),
            (-8., -30.),
            (20., -29.),
            (36., -18.),
            (38., 1.),
            (25., 19.),
            (9., 27.),
            (-8., 25.),
            (-21., 19.),
        ],
        0x714630,
    );
    f.shape(
        p,
        &[
            (-32., 6.),
            (-12., -16.),
            (11., -21.),
            (32., -18.),
            (37., -4.),
            (32., 12.),
            (17., 24.),
            (-1., 27.),
            (-18., 20.),
        ],
        0xc3a07a,
    );
    f.wash(
        p,
        &[
            (-4., 17.),
            (10., 6.),
            (32., -14.),
            (37., -3.),
            (29., 14.),
            (16., 24.),
            (1., 26.),
        ],
        0xffe2b3,
        0.91,
    );
    f.wash(
        p,
        &[
            (-33., -10.),
            (-16., -28.),
            (14., -32.),
            (19., -19.),
            (-6., -6.),
        ],
        0xb17243,
        0.94,
    );
    for j in 0..108 {
        let u = rnd(j + 68) * 43. - 15.;
        let v = rnd(j + 47) * 27. - 9.;
        f.line(
            p,
            (u, v),
            (u - 6., v + 4.),
            0.91,
            if j % 3 != 1 { 0xfff5d8 } else { 0x78503a },
            0.28,
        )
    }
    let h = Frame::rotated(
        f.at(22. + 6. * nod + 3. * extend, -21. + 4. * nod - 3. * extend),
        b.dir * size,
        size,
        (pitch + 0.49 * nod + 0.06 * (t * 4.).sin()) * b.dir,
    );
    h.shape(
        p,
        &[
            (-23., 3.),
            (-21., -10.),
            (-14., -18.),
            (-4., -22.),
            (8., -19.),
            (17., -12.),
            (21., -2.),
            (19., 9.),
            (11., 18.),
            (-3., 20.),
            (-20., 10.),
        ],
        0x713824,
    );
    h.wash(
        p,
        &[
            (-24., -1.),
            (-16., -15.),
            (1., -21.),
            (13., -16.),
            (12., -12.),
            (-5., -16.),
            (-19., -6.),
        ],
        0xd68b4b,
        0.55,
    );
    h.shape(
        p,
        &[
            (-16., 6.),
            (-7., -4.),
            (6., -8.),
            (20., -5.),
            (21., 8.),
            (11., 18.),
            (0., 16.),
            (-5., 12.),
            (-16., 13.),
        ],
        0xfee3b9,
    );
    h.shape(
        p,
        &[(5., 1.), (11., -5.), (21., -3.), (20., 6.), (13., 5.)],
        0x332225,
    );
    h.shape(
        p,
        &[(11., 12.), (19., 6.), (20., 14.), (12., 23.), (7., 18.)],
        0x362326,
    );
    h.spot(p, -1., 6., 5.1, 4.45, 0x352629, 1.);
    let blink = ease(0.012, 0.09, (t - (0.981 + 1.33 * seed as f32)).abs()).max(open);
    h.spot(p, 12., -1., 4., 3.8 * blink, 0x100e14, 0.96);
    h.spot(p, 12.74, -2.37, 1.41, 1.19, 0xfffce1, blink);
    h.poly(
        p,
        &[(19., 0.2), (23., 0.8), (34., 5.5), (22., 9.), (18., 8.)],
        0x251d23,
    );
    h.line(p, (21., 2.), (30., 4.6), 1.1, 0xf4d397, 0.88);
    h.line(p, (17., 5.6), (31., 5.6), 0.97, 0x7d5745, 0.91);
    feathers(p, f, beat, open, true)
}
pub(super) fn flight(p: &mut Art, _: &Art, t: f32) {
    let mut last = branch(-12., t);
    for j in 0..100 {
        let x = j as f32 * 10.;
        let next = branch(x, t);
        let w = bark(x);
        p.line(last, next, w, 0x302128);
        p.stroke(
            (last.0, last.1 - w * 0.24),
            (x, next.1 - w * 0.24),
            w * 0.23,
            0xa27655,
            0.56,
        );
        last = next
    }
    last = branch(-12., t);
    for j in 0..100 {
        let x = j as f32 * 10.;
        let next = branch(x, t);
        let w = bark(x);
        if noise(x * 0.023, 1.) > 0.22 {
            p.stroke(
                (last.0, last.1 - w * 0.5),
                (x, next.1 - w * 0.5),
                w * 0.33 + 2.,
                0xfff7e5,
                1. - BIRDS
                    .iter()
                    .map(|b| ease(b.release, b.release + 0.32, t) * ease(76., 32., (b.u - x).abs()))
                    .fold(0_f32, f32::max),
            )
        }
        last = next
    }
    for (u, v, h) in [
        (66., 195., 527.),
        (95., 223., 247.),
        (513., 629., 443.),
        (811., 967., 151.),
        (852., 995., 242.),
    ] {
        let a = branch(u, t);
        let tip = (v, h + (a.1 - branch(u, 0.).1) * 1.12);
        let mid = (u + 15., lerp(a.1, tip.1, 0.61));
        taper(p, a, mid, tip, (970. - u) * 0.013 + 3., 1., 0x33232a);
        for k in 2..7 {
            let s = quad(a, mid, tip, k as f32 / 7.);
            let end = (s.0 + 24. + rnd(k) * 47., s.1 + 48. * (hash(k, 7) - 0.5));
            p.line(s, end, 1.45, 0x473531);
            p.egg(end.0, end.1, 4., 2., -0.4, 0x8f5935, 1.)
        }
    }
    for (i, b) in BIRDS.into_iter().enumerate() {
        bird(p, b, t, i as i32);
        let age = t - b.release;
        for j in 0..58 {
            let time = age - 0.29 * rnd(j);
            if time < 0. || time > 1.75 {
                continue;
            }
            let drift = hash(i as i32, j) - 0.5;
            let root = perch_top(b.u + drift * 121., t - time);
            let px = root.0 + time * (drift * 126. + 22.);
            let py = root.1 + time * (445. * time - 90. * rnd(j + 7));
            let r = 0.9 + rnd(j + 43) * 2.65;
            p.egg(px, py, r, r, 0., 0xfffaf0, 0.85);
        }
    }
    for i in 0..86 {
        let x =
            (rnd(i) * 1080. + t * 13. + 8. * (t * 1.7 + i as f32).sin()).rem_euclid(1080.) - 30.;
        let y = (rnd(i + 72) * 640. + t * (14. + 28. * rnd(i + 418))).rem_euclid(640.) - 20.;
        let r = 1.5 + 4. * rnd(i + 31).powi(4);
        p.glow(x, y, 2. * r, 2. * r, 0xfffbdf, 0.8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn takeoff_is_continuous_and_uses_the_moving_perch() {
        for b in BIRDS {
            let start = flight_path(b, b.release);
            for t in [0., b.release - 0.4, b.release] {
                assert_eq!(flight_path(b, t), perch_top(b.u, t))
            }
            assert!(len(delta(start, flight_path(b, b.release + 0.001))) < 0.6);
            for i in 1..40 {
                let t = b.release + i as f32 / 24.;
                let pos = flight_path(b, t);
                assert!(pos.1 < perch_top(b.u, t).1);
                assert!((pos.0 - b.u) * b.dir > 0.)
            }
        }
    }
}
