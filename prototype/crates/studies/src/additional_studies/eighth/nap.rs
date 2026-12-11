use super::*;

// Pillow view. The camera looks up along the room's centreline.
// All horizontal planes recede towards the same point below the picture.
const X: f32 = 536.;
const Y: f32 = 260.;
const F: f32 = 1020.;
const SIN: f32 = 0.674;
const COS: f32 = 0.7387;
fn plane(u: f32, v: f32, height: f32) -> Pt {
    let z = F + COS * v + SIN * height;
    (X + u * F / z, Y + (SIN * v - COS * height) * F / z)
}
pub(super) fn room(p: &mut Art) {
    p.all(|x, y, _| {
        let n = 0.062 * noise(0.008 * x, 0.009 * y) + 0.034 * noise(0.045 * x, 0.048 * y);
        let sun = ease(-120., 148., x + 0.71 * y) * ease(770., 415., x + 0.71 * y);
        let wall = if y < 449. {
            grad(0xb49887, 0x776b68, x / 1140.)
        } else {
            grad(0x9b806d, 0xc0a482, (y - 449.) / 170.)
        };
        let light = mul(wall, 0.89 + n - 0.22 * ease(58., 1., (y - 449.).abs()));
        mix(
            light,
            c(0xffdfac),
            sun * (0.24 + 0.32 * noise(x * 0.006, y * 0.011)),
        )
    });
    for (y, h, col) in [
        (446., 4., 0x604e45),
        (450., 10., 0xb29884),
        (460., 3., 0x7d695b),
        (463., 4., 0xdbc2a0),
        (467., 2., 0x705647),
    ] {
        p.rect(0., y, 1020., h, col)
    }
    // A window on the far wall, its uprights converging upwards.
    p.poly(
        &[(-30., 501.), (591., 501.), (599., 600.), (-30., 600.)],
        0x725542,
    );
    p.poly(
        &[(-30., 512.), (578., 512.), (584., 600.), (-30., 600.)],
        0xffedb5,
    );
    p.area(0., 512., 575., 600., |x, y, _| {
        let n = 0.62 * noise(x * 0.014, y * 0.017) + 0.38 * noise(x * 0.053, y * 0.046);
        grad(
            0x98b790,
            0xffefc6,
            ease(0.22, 0.69, n) + 0.31 * ease(592., 510., y),
        )
    });
    p.line((0., 488.), (632., 488.), 8., 0x624632);
    p.line((0., 486.), (630., 486.), 1.8, 0xd3a26b);
    p.oval(632., 488., 9., 8., 0x765030);
    for j in 0..22 {
        let x = 10. + j as f32 * 28.;
        p.arc(x, 493., 5., 10., 0., TAU, 2., 0x705140)
    }
    let (a, b) = plane(0., 0., 115.);
    p.glow(a + 9., b - 7., 139., 96., 0x463731, 0.53);
    for (r, col) in [
        (80., 0x7d695b),
        (77., 0xc7ab92),
        (71., 0x947b68),
        (68., 0xb49b87),
        (58., 0x917563),
        (55., 0xba9e81),
        (39., 0x655045),
        (33., 0x392b24),
        (28., 0x94613b),
        (22., 0x63442e),
    ] {
        p.oval(a, b, r, 0.695 * r, col)
    }
    grain(p, 0.048);
}
fn turn(t: f32) -> f32 {
    0.92 * t + 0.30 * (t - 5.).max(0.).powi(2) - 0.3
}
fn fan(p: &mut Art, t: f32) {
    let turn = turn(t);
    let (x, y) = (X, Y);
    let mount = plane(0., 0., 115.);
    p.line(mount, (x, y), 11., 0x3e3028);
    p.line((x - 2.8, mount.1), (x - 2.8, y), 2.3, 0xba8d59);
    p.oval(x, mount.1 + 7., 13., 8., 0x48342b);
    for i in 0..3 {
        let a = turn + TAU * i as f32 / 3.;
        let (sn, cs) = a.sin_cos();
        let f = |u: f32, v: f32| plane(u * cs - v * sn, u * sn + v * cs, 0.);
        p.line(f(20., 0.), f(85., 0.), 13., 0x4c382a);
        for k in 0..2 {
            let d = 4. - k as f32 * 4.;
            let h = |u, v| {
                let (z, w) = f(u, v);
                (z, w + d)
            };
            p.poly(
                &[
                    h(58., -16.),
                    h(225., -29.),
                    h(282., -24.),
                    h(293., -14.),
                    h(291., 11.),
                    h(283., 21.),
                    h(195., 28.),
                    h(58., 17.),
                ],
                if k == 0 { 0x34292a } else { 0x6a4830 },
            )
        }
        p.stroke(f(62., -14.), f(281., -21.), 2., 0xf1ba77, 0.67);
        for j in -5..6 {
            let m = j as f32 * 3.;
            p.stroke(f(59., m), f(280., m * 1.45), 1.6, 0xbe8053, 0.22 * rnd(j))
        }
        for j in [-7., 7.] {
            let (u, v) = f(72., j);
            p.oval(u, v, 3., 2., 0xc19161)
        }
    }

    for (dy, r, col) in [
        (-6., 51., 0x372926),
        (1., 51., 0x815b39),
        (5., 50., 0x3c3028),
        (10., 47., 0x735134),
        (13., 42., 0x3d2c25),
        (17., 32., 0x916a45),
        (18., 28., 0x533728),
        (20., 11., 0x271f1c),
        (22., 7., 0xb68751),
    ] {
        p.oval(x, y + dy, r, r * SIN, col)
    }
    for j in 0..20 {
        let a = j as f32 * TAU / 20.;
        p.egg(
            x + a.cos() * 37.,
            y + 13. + a.sin() * 25.,
            2.,
            3.5,
            a,
            0x1e1717,
            0.83,
        )
    }
}
// A short blink, a slower one, then the effort to open the eyes one last time.
// The upper lid covers more of the view and drops faster than it rises.
fn lid(t: f32) -> f32 {
    let blink = |start, closed, release, open| ease(start, closed, t) * ease(open, release, t);
    let tired = 0.10 * ease(3., 7., t) + 0.19 * ease(7.5, 10.6, t);
    let rest = tired + (1. - tired) * ease(11.25, 14.48, t);
    let blink = blink(2.94, 3.10, 3.14, 3.42)
        .max(blink(6.39, 6.65, 6.74, 7.23))
        .max(blink(9.2, 9.67, 9.81, 10.79) * 0.92);
    rest + (1. - rest) * blink
}
pub(super) fn sleep(p: &mut Art, _: &Art, t: f32) {
    let late = ease(1.35, 11.6, t);
    let closed = lid(t);
    if closed >= 0.9999 {
        p.px.fill([0.; 3]);
        return;
    }
    p.area(0., 0., 891., 445., |x, y, b| {
        let u = x + 0.64 * y;
        let foliage = noise(
            x * 0.011 + 0.106 * t,
            y * 0.016 + 0.055 * (t + x * 0.018).sin(),
        );
        let pool = ease(92., 224., u) * ease(770., 502., u);
        mix(b, c(0xffe6b3), pool * (0.16 + 0.43 * foliage))
    });
    p.area(0., 498., 652., 600., |x, y, b| {
        let v = (y - 498.) / 102.;
        let u = x - v * (x - X) / 570. - v * v * 14. * (t * 1.14 - 0.51 * v).sin();
        let fold = (u * 0.112 + 0.78 * (u * 0.033).sin() + 0.4 * v).cos();
        let density =
            0.55 + 0.23 * fold + 0.16 * (u * 0.051).sin() + 0.065 * hash(x as i32, y as i32);
        let edge = ease(612., 607., u) * ease(496., 503., y);
        let hem = ease(7., 0., (u - 603.).abs()).max(ease(6., 0., (y - 511.).abs()));
        mix(
            b,
            grad(0xb59472, 0xfff9d6, density),
            edge * (0.66 + 0.21 * hem + 0.08 * fold),
        )
    });
    p.glow(136., 536., 513., 324., 0xffe4ae, 0.39);
    // Diffuse shadow displaced away from the window and onto the ceiling.
    for i in 0..3 {
        let a = turn(t) + TAU * i as f32 / 3.;
        for j in 0..17 {
            let r = 47. + j as f32 * 15.;
            let (x, y) = plane(r * a.cos() + 93., r * a.sin() - 84., 115.);
            p.glow(x, y, 78., 51., 0x433742, 0.036)
        }
    }
    fan(p, t);
    p.all(|x, y, b| {
        let dx = (x - 510.) / 510.;
        let bow = dx * dx;
        let edge = ((y - 300.) / 300.).abs().powi(2) + 0.32 * bow;
        let fading = mix(mul(b, 1. - 0.396 * late), c(0x28213e), 0.21 * late);
        let seam = 401. - 44. * bow;
        let gap = (1. - closed) * (1. - 0.27 * bow);
        let top = seam - 708. * gap;
        let bottom = seam + 425. * gap;
        let visible =
            ease(-102., 99., y - top) * ease(-94., 94., bottom - y) * ease(1., 0.84, closed);
        mul(fading, visible * (1. - (0.05 + 0.22 * late) * edge))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn eyes_reopen_after_blinks_then_stay_shut() {
        assert!(lid(3.12) > 0.999 && lid(3.5) < 0.05);
        assert!(lid(6.7) > 0.999 && lid(7.4) < 0.15);
        assert!(lid(10.9) > lid(7.4));
        for n in 348..=360 {
            assert_eq!(lid(n as f32 / 24.), 1.);
        }
    }
    #[test]
    fn accelerating_blades_remain_visible_without_reversing() {
        let mut step = 0.;
        for frame in 121..=360 {
            let t = frame as f32 / 24.;
            let delta = turn(t) - turn(t - 1. / 24.);
            assert!(delta > step && delta < PI / 3.);
            step = delta;
            let (x, y) = plane(295. * turn(t).cos(), 295. * turn(t).sin(), 0.);
            assert!((0. ..1020.).contains(&x) && (0. ..446.).contains(&y));
        }
    }
}
