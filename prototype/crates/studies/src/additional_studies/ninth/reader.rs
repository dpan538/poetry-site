use super::figure::*;
use super::*;
const FRAME: u32 = 0x211b29;
pub(super) fn opposite(p: &mut Art) {
    p.fade(0., 0., 1020., 600., 0x35374f, 0x201d31);
    town(p, 386., 3.25, 43, true);
    p.glow(152., 193., 290., 296., 0x4481a5, 0.36);
    // Late light on the brickwork and lintels across the street.
    p.fade(325., 0., 695., 600., 0x7c4846, 0x292134);
    p.area(325., 0., 1020., 600., |x, y, b| {
        let v = (y / 11.).floor();
        let u = ((x + 16. * (v % 2.)) / 32.).floor();
        mul(
            b,
            0.75 + hash(u as i32, v as i32) * 0.41 - 0.18 * ease(2., 0., y % 11.),
        )
    });
    for i in 0..3 {
        let x = 360. + i as f32 * 260.;
        p.rect(x - 8., 34., 222., 13., 0x292030);
        p.rect(x - 8., 31., 222., 4., 0xaa7b6c);
        p.rect(x, 47., 204., 261., FRAME);
        if i == 1 {
            p.fade(x + 11., 56., 182., 248., 0xf4974d, 0xffde91);
            p.glow(x + 93., 169., 101., 148., 0xffeca4, 0.84);
            let lamp = x + 144.;
            p.line((lamp, 56.), (lamp, 112.), 1.9, 0x663223);
            p.glow(lamp, 128., 57., 69., 0xffeb96, 0.85);
            p.oval(lamp, 129., 8., 9., 0xffffe3);
            p.poly(
                &[
                    (lamp - 22., 126.),
                    (lamp - 10., 103.),
                    (lamp + 11., 103.),
                    (lamp + 21., 126.),
                ],
                0x8c382b,
            );
            p.oval(lamp, 126., 21., 3., 0xffc357);
            p.boxa(lamp - 6., 103., 8., 20., 0xb85030, 0.81);
            for u in [11., 20., 27., 175., 181.] {
                p.boxa(x + u, 56., 10., 247., 0xb45235, 0.7);
            }
            p.rect(x, 87., 204., 9., FRAME);
        } else {
            p.fade(x + 12., 56., 178., 245., 0x24304a, 0x151f31);
            for j in 0..15 {
                p.rect(x + 12., 59. + j as f32 * 8., 178., 4., 0x3d4557)
            }
            p.rect(x, 173., 202., 10., FRAME);
            p.rect(x + 98., 50., 9., 258., FRAME);
            p.glow(x + 46., 245., 45., 55., 0x9f5148, 0.27)
        }
        p.rect(x - 11., 308., 226., 11., 0x967468);
        p.rect(x - 11., 318., 226., 10., 0x231f2e);
        p.rect(x - 5., 377., 212., 181., 0x14182a);
        p.fade(x + 9., 389., 180., 170., 0x93504e, 0x392337);
    }
    p.rect(0., 0., 46., 600., 0x101624);
    p.rect(45., 0., 8., 600., 0x494658);
    p.rect(244., 0., 30., 600., 0x131928);
    p.rect(271., 0., 4., 600., 0x8e6f61);
    p.rect(968., 0., 52., 600., 0x161728);
    p.rect(0., 441., 1020., 39., 0x262131);
    p.glow(720., 168., 233., 223., 0xfe8240, 0.18)
}
fn wave(p: &mut Art, base: &Art, t: f32) {
    let raise = ease(2.19, 3.82, t) * ease(10.45, 9.29, t);
    let turn = ease(0.73, 2.81, t) * ease(11.01, 9.57, t);
    // One slow sweep, a pause with her palm still raised, then a much
    // smaller movement before the reader is left with an empty window.
    let gesture = |start: f32, end: f32| {
        let u = ((t - start) / (end - start)).clamp(0., 1.);
        (u * TAU).sin() * (u * PI).sin() * 1.28
    };
    let wave = gesture(3.66, 5.93) + 0.69 * gesture(7.06, 9.09);
    let exit = ease(10.24, 12.77, t);
    let x = 744. - 7.3 * turn + 1.25 * (t * 1.86).sin() + 129. * exit;
    let f = Frame::new(
        (
            x,
            202.8 + 1.5 * (1.57 * t).sin() + 2.1 * (exit * PI * 3.).sin(),
        ),
        1.75,
        0.,
    );
    greeting(p, f, raise, wave, turn);
    // The person is inside, set back from the sharply lit sash.
    let mut interior = p.clone();
    soften(&mut interior, 4.35);
    soften(&mut interior, 3.8);
    p.area(655., 130., 795., 299., |x, y, _| interior.at(x, y));
    // The hand passes behind the jamb as the elbow comes forward.
    p.area(570., 96., 655., 299., |x, y, _| base.at(x, y));
    p.area(795., 96., 961., 382., |x, y, _| base.at(x, y));
    p.area(573., 299., 858., 377., |x, y, _| base.at(x, y));
    p.rect(620., 299., 204., 10., FRAME);
    p.rect(608., 308., 226., 10., 0x936a60);
    p.rect(610., 308., 225., 2.4, 0xd3976d);
    p.glow(659., 151., 76., 114., 0xffad57, 0.16);
    p.boxa(636., 97., 157., 202., 0xffc66b, 0.035);
    p.veil(
        &[(643., 96.), (669., 96.), (684., 299.), (665., 299.)],
        0xffb763,
        0.092,
    );
}
fn page(p: &mut Art, t: f32) {
    let spine = 484.;
    let paper = |sign: f32, u: f32, v: f32| {
        let y = 342. + v * 311. - 49. * (u * PI * 0.82).sin() + 14. * u + u * sign * 16.;
        (spine + sign * u * (330. + v * 137.) - 33. * v, y)
    };
    // The open book rests on a dark sill. The camera racks focus without
    // lifting the book off it, even when the figure has left the window.
    p.fade(0., 369., 1020., 231., 0x633f3a, 0x241d29);
    p.rect(0., 368., 1020., 3.8, 0x986048);
    p.area(0., 371., 1020., 600., |x, y, b| {
        let grain = noise(0.008 * x, 0.63 * y + 0.15 * (0.02 * x).sin());
        mul(b, 0.83 + 0.27 * grain)
    });
    p.veil(
        &[(127., 372.), (868., 372.), (992., 600.), (0., 600.)],
        0x100d17,
        0.66,
    );
    // The gutter below either page picks up the light from the facing leaf.
    p.area(0., 266., 1020., 600., |x, y, b| {
        let mut v = (y - 342.) / 311.;
        let side = (x - spine + 33. * v).signum();
        let mut u = 0.;
        let mut top = 0.;
        for _ in 0..4 {
            u = ((x - spine + 33. * v) / (330. + 137. * v)).abs();
            top = paper(side, u, 0.).1;
            v = (y - top) / 311.;
        }
        if v < -0.032 || u > 1.046 {
            return b;
        }
        let binding = 1. - ease(1.02, 1.046, u);
        let cover = mix(b, c(0x71372e), binding * ease(-0.032, -0.026, v));
        let page = grad(
            0x9f7959,
            0xf3d6a6,
            0.25 + 0.8 * ease(0., 0.18, u) - 0.33 * ease(0.42, 1., u)
                + 0.07 * noise(x * 0.28, y * 0.9),
        );
        let edges = mul(page, 0.86 + 0.14 * ((y - top) * 1.42).cos());
        let pageblock = mix(cover, edges, ease(-0.024, -0.02, v) * ease(1.023, 1.018, u));
        mix(pageblock, page, ease(0., 0.003, v) * ease(1.002, 1., u))
    });
    let lines = [
        [
            "One summer, our paths crossed in time;",
            "Perhaps we never truly met,",
            "Or longer since faded from your mind.",
            "",
            "Still, you wave from where you stand,",
            "Your eyes fixed past me,",
            "their light no longer gleams.",
            "",
            "On pages read before thousands times,",
            "Now silents across through the nights.",
        ],
        [
            "Days without breeze, without joy,",
            "without weeping's release,",
            "Without echoes, without thoughts",
            "that wander free,",
            "And without your figure in the",
            "empty space I could see.",
            "",
            "Return to home, please,",
            "I will wait in hope,",
            "though words now fail to bridge our worlds.",
        ],
    ];
    for (i, text) in lines.iter().enumerate() {
        let side = if i == 0 { -1. } else { 1. };
        // The text gently undulates across the *surface* of a leaf. The paper
        // edge, the spine, and the distance between letters stay put.
        let ink = |side: f32, u: f32, v: f32| {
            let phase = u * side * 15.3 + v * 6.8 - t * 2.7;
            let swell = 0.38 + 0.62 * ease(8.92, 12.6, t);
            let bend = (phase.sin() + 0.34 * (phase * 0.57 - v * 8. + t * 0.88).cos()) * swell;
            paper(side, u + 0.0021 * phase.cos() * swell, v + 0.0092 * bend)
        };
        for (line_index, line) in text.iter().enumerate() {
            let v = 0.109 + line_index as f32 * 0.077;
            let mut u = if i == 0 { 0.89 } else { 0.11 };
            let start = u;
            for ch in line.bytes() {
                let bits = letter(ch.to_ascii_uppercase());
                let h = if ch.is_ascii_uppercase() {
                    0.032
                } else {
                    0.024
                };
                let detail =
                    |a: f32, b: f32| ink(side, u + side * (a * 0.00528 + b * 0.002), v - b * h);
                for bit in 0..15 {
                    if (bits >> (14 - bit)) & 1 == 0 {
                        continue;
                    }
                    let k = (bit % 3) as f32;
                    let l = 1. - (bit / 3) as f32 * 0.25;
                    let a = detail(k, l);
                    let nxt = if bit < 12 && (bits >> (11 - bit)) & 1 == 1 {
                        detail(k, l - 0.25)
                    } else if bit % 3 < 2 && (bits >> (13 - bit)) & 1 == 1 {
                        detail(k + 1., l)
                    } else {
                        detail(k + 0.23, l)
                    };
                    p.stroke(a, nxt, 1.37, 0x433032, 0.84);
                }
                if ch == b',' || ch == b';' {
                    p.stroke(detail(1., 0.07), detail(0.55, -0.22), 1.3, 0x443027, 0.88)
                }
                if ch == 39 {
                    p.stroke(detail(0.5, 1.), detail(0.5, 0.74), 1., 0x443027, 0.82)
                }
                u += side
                    * if ch.is_ascii_punctuation() {
                        0.011
                    } else {
                        0.0202
                    };
            }
            if i == 0 && line_index == 4 {
                for j in 0..29 {
                    let at = |k: f32| {
                        ink(
                            side,
                            lerp(start, u, k / 29.),
                            v + 0.016 + 0.003 * (k * 0.68).sin(),
                        )
                    };
                    p.stroke(at(j as f32), at(j as f32 + 1.), 1.87, 0x983124, 0.79);
                }
            }
        }
    }
    p.glow(173., 461., 286., 164., 0xffb665, 0.16)
}
pub(super) fn read(p: &mut Art, base: &Art, t: f32) {
    let focus = ease(1.9, 4.1, t) * ease(13.9, 12.22, t);
    wave(p, base, t);
    soften(p, 7.8 * (1. - focus) + 0.78);
    soften(p, 5.2 * (1. - focus));
    p.glow(333., 266., 213., 355., 0xb0bfd2, 0.12);
    page(p, t);
    if focus > 0.04 {
        let mut blurred = p.clone();
        soften(&mut blurred, 4.1 * focus);
        p.area(0., 305., 1020., 600., |x, y, b| {
            mix(b, blurred.at(x, y), ease(300., 369., y) * focus)
        })
    }
}
