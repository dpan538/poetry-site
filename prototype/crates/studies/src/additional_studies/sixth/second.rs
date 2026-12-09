use super::super::super::{hash, mix, noise, smooth, tint};
use super::super::paint::{Painting, Point};
use super::interiors::letters;

pub(super) fn typewriter_background(p: &mut Painting) {
    p.wash(|[x, y], _| {
        let grain = noise(x * 10. + y * 4., y * 78.) * 0.19;
        let edge = 1. - smooth(0.25, 0.87, ((x - 0.42).powi(2) + (y - 0.63).powi(2)).sqrt());
        mix(tint(0x6A505C), tint(0xB27D70), edge * 0.64 + grain)
    });
    for i in 0..96 {
        let y = hash(i, 6);
        let x = hash(i, 7);
        p.line([x, y], [x + 0.07 * hash(i, 9), y + 0.002], 0.0014, 0xA97C68);
    }
    // The typewriter sits against a sash window. Light is interrupted by
    // the frame and falls across the clear work surface.
    p.rect([0., 0., 1., 0.292], 0x384552);
    for bay in 0..3 {
        let x = 0.014 + 0.332 * bay as f32;
        p.rect([x, 0., x + 0.312, 0.237], 0x91ABBC);
        for j in 0..5 {
            let l = x + j as f32 * 0.061;
            let top = 0.022 + 0.117 * hash(j, 12 + bay);
            p.rect(
                [l, top, l + 0.058, 0.238],
                [0x65768A, 0x59677D, 0x495C6D][(j + bay) as usize % 3],
            );
            p.rect([l - 0.002, top - 0.005, l + 0.059, top + 0.005], 0x45536B);
            for k in 0..3 {
                for col in 0..3 {
                    let a = l + 0.007 + col as f32 * 0.018;
                    let b = top + 0.014 + k as f32 * 0.032;
                    if b < 0.205 {
                        p.rect(
                            [a, b, a + 0.009, b + 0.015],
                            if hash(k * 3 + col, j + 3 * bay) > 0.71 {
                                0xF9D29A
                            } else {
                                0x3D5063
                            },
                        );
                    }
                }
            }
        }
        p.rect([x, 0.091, x + 0.312, 0.105], 0x47535F);
        p.rect([x + 0.308, 0., x + 0.313, 0.239], 0xB29D8C);
    }
    p.rect([0., 0.238, 1., 0.261], 0xB89A80);
    p.rect([0., 0.260, 1., 0.291], 0x654958);
    for x in [0.08, 0.92] {
        let far = 0.5 + (x - 0.5) * 0.63;
        p.line([far, 0.292], [0.5 + (x - 0.5) * 1.25, 1.], 0.0016, 0x72505A);
    }
    p.glow([0.52, 0.7694], [0.46, 0.21], 0x513E57, 0.87);
    p.polygon(
        &[
            [0.141, 0.3412],
            [0.853, 0.3412],
            [0.866, 0.4791],
            [0.923, 0.7780],
            [0.893, 0.9402],
            [0.107, 0.9402],
            [0.076, 0.7841],
            [0.134, 0.4852],
        ],
        0x3D5A56,
    );
    p.polygon(
        &[
            [0.152, 0.4230],
            [0.848, 0.4230],
            [0.888, 0.7426],
            [0.87, 0.8487],
            [0.132, 0.8487],
            [0.110, 0.7463],
        ],
        0x526F66,
    );
    p.polygon(
        &[
            [0.148, 0.4339],
            [0.851, 0.4339],
            [0.868, 0.6267],
            [0.129, 0.6267],
        ],
        0x819681,
    );
    p.oval([0.255, 0.5657], [0.082, 0.038], 0x4B6575);
    p.oval([0.745, 0.5657], [0.082, 0.038], 0x4B6575);
    p.oval([0.255, 0.5596], [0.066, 0.026], 0x4A526B);
    p.oval([0.745, 0.5596], [0.066, 0.026], 0x4A526B);
    p.oval([0.255, 0.5596], [0.011, 0.010], 0xCFB292);
    p.oval([0.745, 0.5596], [0.011, 0.010], 0xCFB292);
    p.line([0.268, 0.5572], [0.735, 0.5572], 0.010, 0x594F69);
    p.line([0.302, 0.5608], [0.702, 0.5608], 0.004, 0xA6566B);
    p.polygon(
        &[
            [0.17, 0.6133],
            [0.827, 0.6133],
            [0.903, 0.8341],
            [0.872, 0.9000],
            [0.124, 0.9000],
            [0.097, 0.8353],
        ],
        0x4F6A66,
    );
    for row in 0..4 {
        for col in 0..13 {
            let x = key_x(row, col);
            let y = key_y(row);
            key(p, x, y, 0.);
        }
    }
    p.oval([0.502, 0.9049], [0.139, 0.028], 0x354A65);
    p.line([0.375, 0.8975], [0.627, 0.8975], 0.013, 0x7E9A97);
    p.line([0.380, 0.8866], [0.62, 0.8866], 0.004, 0xA9B6A8);
    p.line([0.112, 0.9268], [0.893, 0.9268], 0.006, 0x7E9A9B);
}

fn key_x(row: usize, col: usize) -> f32 {
    0.502
        + (col as f32 - 6.) * (0.043 + 0.002 * row as f32)
        + (if row % 2 == 0 { 0.003 } else { -0.010 })
}
fn key_y(row: usize) -> f32 {
    0.644 + row as f32 * 0.0586
}
fn key(p: &mut Painting, x: f32, y: f32, press: f32) {
    p.oval([x, y + 0.008], [0.018, 0.026], 0x444A56);
    p.oval([x, y + press * 0.014], [0.015, 0.019], 0xC5C6AB);
    p.oval([x, y - 0.004 + press * 0.014], [0.011, 0.013], 0xE2D9CB);
    p.line(
        [x - 0.0026, y - 0.005 + press * 0.014],
        [x + 0.003, y - 0.005 + press * 0.014],
        0.0018,
        0x747780,
    );
}

const IMPACT_X: f32 = 0.496;
const PRINT_Y: f32 = 0.355;
const PITCH: f32 = 0.0229;
const LINE: f32 = 0.113;
const THIRD: &str = "SHOULD I EVEN CARE?";
const FIRST: &str = "WHAT VALUE I CARRY?";
const SECOND: &str = "WHAT WORTH I HOLD?";

struct Typing {
    visible: usize,
    travel: f32,
    press: f32,
    key: Option<char>,
}

fn typing(t: f32, start: f32, text: &str) -> Typing {
    let interval = 0.246;
    let clock = (t - start).max(0.) / interval;
    let count = (clock.floor() as usize).min(text.len());
    let phase = clock.fract();
    let key = if t >= start {
        text.as_bytes().get(count).copied().map(char::from)
    } else {
        None
    };
    let impact = 0.44;
    let advance = if key.is_some() {
        smooth(0.55, 0.96, phase)
    } else {
        0.
    };
    Typing {
        visible: count + usize::from(key.is_some() && phase >= impact),
        travel: (count as f32 + advance) * PITCH,
        press: if key.is_some() {
            smooth(0.09, impact, phase) * (1. - smooth(impact, 0.81, phase))
        } else {
            0.
        },
        key,
    }
}

pub(super) fn typewriter(p: &mut Painting, t: f32) {
    let line1 = typing(t, 1.05, FIRST);
    let line2 = typing(t, 8.04, SECOND);
    let line3 = typing(t, 14.54, THIRD);
    let returned = smooth(6.32, 7.53, t);
    let return2 = smooth(12.98, 14.12, t);
    let feed = smooth(6.24, 6.70, t) + smooth(12.90, 13.36, t);
    // The escapement lets the carriage advance only after the type head
    // touches the paper. Ink and paper then move together on the platen.
    let travel = line1.travel * (1. - returned)
        + line2.travel * returned * (1. - return2)
        + line3.travel * return2;
    let text_left = IMPACT_X - travel;
    let left = text_left - 0.032;
    let right = left + 0.526;
    let top = 0.104 - LINE * feed;
    let bottom = 0.495;
    p.rect(
        [left + 0.010, top + 0.012, right + 0.016, bottom + 0.021],
        0x725F6B,
    );
    p.rect([left, top, right, bottom], 0xD5C9B9);
    p.rect([left + 0.008, top + 0.010, right - 0.008, bottom], 0xF5EFE7);
    p.rect(
        [left + 0.008, bottom - 0.051, right - 0.008, bottom],
        0xCEC2AF,
    );
    letters(
        p,
        &FIRST[..line1.visible],
        |x, y| {
            [
                text_left + x * PITCH / 6.,
                PRINT_Y - LINE * feed + y * 0.0085,
            ]
        },
        0x332D39,
    );
    letters(
        p,
        &SECOND[..line2.visible],
        |x, y| {
            [
                text_left + x * PITCH / 6.,
                PRINT_Y + LINE * (1. - feed) + y * 0.0085,
            ]
        },
        0x332D39,
    );

    letters(
        p,
        &THIRD[..line3.visible],
        |x, y| {
            [
                text_left + x * PITCH / 6.,
                PRINT_Y + LINE * (2. - feed) + y * 0.0085,
            ]
        },
        0x332D39,
    );
    // The knobs, carriage end plates, bail and space bar are separate from
    // the frame. Only the parts fixed to the platen travel with the paper.
    p.line([0.066, 0.503], [0.933, 0.503], 0.017, 0x546265);
    p.line([0.071, 0.500], [0.928, 0.500], 0.0040, 0xAAB3A6);
    p.line(
        [left - 0.017, 0.476],
        [right + 0.024, 0.476],
        0.019,
        0x4D5759,
    );
    p.line(
        [left - 0.009, 0.466],
        [right + 0.011, 0.466],
        0.0058,
        0xA8A89B,
    );
    for at in [left + 0.065, right - 0.067] {
        p.oval([at, 0.464], [0.016, 0.019], 0x453F50);
        p.oval([at, 0.459], [0.012, 0.011], 0x6E686D);
    }
    for (x, dir) in [(left - 0.017, -1.), (right + 0.019, 1.)] {
        p.oval([x, 0.486], [0.021, 0.034], 0x545365);
        p.oval([x + dir * 0.006, 0.471], [0.018, 0.021], 0x928F8B);
        p.line(
            [x + dir * 0.012, 0.463],
            [x + dir * 0.012, 0.491],
            0.003,
            0xA9A298,
        );
    }
    let lever_time = if t < 10. { t } else { t - 6.66 };
    let flick = smooth(6.15, 6.32, lever_time) * (1. - smooth(7.23, 7.59, lever_time));
    p.line(
        [left - 0.023, 0.480],
        [left - 0.015 - 0.044 * flick, 0.427 - 0.023 * flick],
        0.0065,
        0xAEA99F,
    );
    p.line(
        [left - 0.015 - 0.044 * flick, 0.427 - 0.023 * flick],
        [left + 0.035 - 0.047 * flick, 0.428 - 0.023 * flick],
        0.006,
        0xC5BEB0,
    );

    let input = if t < 7.80 {
        &line1
    } else if t < 14.3 {
        &line2
    } else {
        &line3
    };
    if let Some(press_key) = input.key
        && input.press > 0.
    {
        if press_key == ' ' {
            p.line([0.374, 0.907], [0.630, 0.907], 0.010, 0x7B9185);
        } else {
            let layout = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM?"];
            for (row, keys) in layout.iter().enumerate() {
                if let Some(col) = keys.find(press_key) {
                    key(p, key_x(row + 1, col + 1), key_y(row + 1), input.press);
                }
            }
            // This radial type bar swings up from the basket to the ribbon
            // and returns before the next character reaches the print point.
            let swing = input.press;
            let at = [
                IMPACT_X + 0.018 * (1. - swing),
                0.563 - (0.563 - PRINT_Y - 0.031) * swing,
            ];
            p.line([0.506, 0.575], at, 0.0046, 0x8B8A88);
            p.line(at, [at[0] + 0.013, at[1]], 0.005, 0x6E656C);
            p.line(
                [IMPACT_X - 0.016, at[1] + 0.006],
                [IMPACT_X + 0.016, at[1] + 0.006],
                0.003,
                0x784D58,
            );
        }
    }
    p.polygon(
        &[
            [0.469, 0.536],
            [0.529, 0.536],
            [0.519, 0.580],
            [0.484, 0.580],
        ],
        0xA2A59B,
    );
    p.line([0.469, 0.540], [0.529, 0.540], 0.0041, 0xC8C5B2);
}

pub(super) fn dry_ground(p: &mut Painting) {
    p.wash(|[x, y], _| {
        let volume =
            (1. - smooth(0.10, 1.3, ((x - 0.18).powi(2) + (y - 0.05).powi(2)).sqrt())) * 0.43;
        mix(tint(0x9D8F87), tint(0xC0B0A3), 0.38 + volume)
    });
}

const CRACK: [Point; 11] = [
    [0.106, 0.412],
    [0.191, 0.398],
    [0.259, 0.451],
    [0.337, 0.445],
    [0.402, 0.529],
    [0.468, 0.518],
    [0.552, 0.611],
    [0.603, 0.603],
    [0.690, 0.716],
    [0.793, 0.739],
    [0.936, 0.862],
];

fn split(p: &mut Painting, points: &[Point], progress: f32, radius: f32) {
    for (i, pair) in points.windows(2).enumerate() {
        let f = (progress * (points.len() - 1) as f32 - i as f32).clamp(0., 1.);
        if f <= 0. {
            break;
        }
        let a = pair[0];
        let b = std::array::from_fn(|j| a[j] + (pair[1][j] - a[j]) * f);
        let width = radius * (0.40 + 0.63 * a[1]) * (0.60 + 0.43 * f);
        p.line(
            [a[0], a[1] + width * 0.8],
            [b[0], b[1] + width * 0.8],
            width * 1.12,
            0xE7BA91,
        );
        p.line(a, b, width * 0.97, 0x785C60);
        p.line(a, b, width * 0.53, 0x463E50);
    }
}

pub(super) fn grow(p: &mut Painting, t: f32) {
    let crack = smooth(0.47, 3.98, t);
    split(p, &CRACK, crack, 0.008);
    let forks = [
        [CRACK[2], [0.218, 0.553], [0.174, 0.583], [0.154, 0.643]],
        [CRACK[4], [0.455, 0.439], [0.441, 0.352], [0.492, 0.302]],
        [CRACK[6], [0.504, 0.740], [0.574, 0.806], [0.602, 0.931]],
        [CRACK[8], [0.751, 0.630], [0.807, 0.596], [0.868, 0.511]],
    ];
    for (i, fork) in forks.iter().enumerate() {
        split(
            p,
            fork,
            smooth(1.7 + i as f32 * 0.44, 4.35 + i as f32 * 0.42, t),
            0.0045,
        );
    }
    let wind = |x: f32, t: f32| {
        (t * 1.78 - x * 6.0).sin() * 0.22 + (t * 3.13 - x * 8.).sin() * 0.09 + 0.23
    };
    for segment in 1..CRACK.len() {
        let [a, b] = [CRACK[segment - 1], CRACK[segment]];
        for i in 0..8 {
            let seed = (segment * 8 + i) as i32;
            let u = hash(seed, 89);
            let root = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
            let sprout = 2.86 + segment as f32 * 0.142 + 1.19 * hash(seed, 90);
            let height = (0.051 + 0.24 * hash(seed, 91))
                * (0.69 + 0.52 * root[1])
                * smooth(sprout, sprout + 5.0, t);
            if height < 0.003 {
                continue;
            }
            let out = (hash(seed, 92) - 0.58) * 0.69;
            let gust = wind(root[0], t) * smooth(5.2, 8.2, t);
            let point = |u: f32| {
                [
                    root[0] + height * (out * u + gust * u * u),
                    root[1] - height * u,
                ]
            };
            let ink = [0x62983C, 0x95BE51, 0x558F48, 0xACC75C, 0x86B860][seed as usize % 5];
            p.polygon(
                &[
                    point(0.),
                    point(0.50),
                    point(1.),
                    [point(0.49)[0] + 0.0039, point(0.49)[1]],
                    [root[0] + 0.0043, root[1]],
                ],
                ink,
            );
            p.line(point(0.43), point(0.79), 0.0014, 0xB4C875);
        }
    }
    // Use the very same segments and interpolation as split(). A flower
    // never has an independent screen coordinate, even during a gust.
    for (i, (branch, seg, u, height, ink)) in BLOOMS.into_iter().enumerate() {
        let path: &[Point] = if branch == 0 {
            &CRACK
        } else {
            &forks[branch - 1]
        };
        let [x, y] = root_on(path, seg, u);
        let delay = 5.28 + i as f32 * 0.36;
        let growth = smooth(delay, delay + 2.60, t);
        if growth < 0.008 {
            continue;
        }
        let h = height * growth;
        let sway = (wind(x, t) * 0.42 + 0.16 * (i as f32 * 4.52).cos()) / 1.7;
        let stem = |v: f32| {
            [
                x + h * v * v * sway,
                y - h * v * (1. - 0.42 * sway * sway * v * v),
            ]
        };
        let tip = stem(1.);
        for k in 0..12 {
            let a = k as f32 / 12.;
            p.line(
                stem(a),
                stem(a + 1. / 12.),
                (0.0048 - 0.0025 * a) * growth,
                0x38694A,
            );
        }
        for (v, dir) in [(0.23, -1.), (0.49, 1.), (0.68, -1.)] {
            let [a, b] = stem(v);
            let l = smooth(v, 1., growth) * height * (1.1 - v);
            if l < 0.001 {
                continue;
            }
            let end = [a + dir * 0.235 * l, b - 0.31 * l];
            p.polygon(
                &[
                    [a, b],
                    [a + dir * 0.14 * l, b - 0.068 * l],
                    end,
                    [a + dir * 0.062 * l, b - 0.21 * l],
                ],
                if dir > 0. { 0x669644 } else { 0x4A884E },
            );
            p.line([a, b], end, 0.0011, 0x94B858);
        }
        let bud = smooth(delay + 1.50, delay + 2.74, t);
        if bud < 0.002 {
            continue;
        }
        let open = smooth(delay + 2.55, delay + 4.20, t);
        let [cx, cy] = tip;
        p.oval(tip, [0.009 * bud, 0.015 * bud], 0x4C753B);
        for j in 0..8 {
            let a = j as f32 * std::f32::consts::TAU / 8. + 0.34 * sway;
            let vx = a.cos() * (0.002 + open * 0.016);
            let vy = a.sin() * open * 0.020 - 0.014 * (1. - open);
            let end = [cx + vx * bud, cy + vy * bud];
            p.line(tip, end, (0.004 + open * 0.004) * bud, ink);
        }
        if open > 0.01 {
            p.oval(tip, [0.0058 * open, 0.0082 * open], 0xEDAD49);
        }
    }
}

fn root_on(path: &[Point], i: usize, u: f32) -> Point {
    std::array::from_fn(|j| path[i][j] + u * (path[i + 1][j] - path[i][j]))
}

const BLOOMS: [(usize, usize, f32, f32, u32); 11] = [
    (0, 1, 0.59, 0.237, 0xF5DA8D),
    (1, 1, 0.77, 0.155, 0xEF6F6D),
    (0, 3, 0.23, 0.26, 0xD64463),
    (2, 1, 0.58, 0.159, 0xFBE6C4),
    (0, 4, 0.42, 0.185, 0xF69556),
    (3, 0, 0.78, 0.205, 0xFFE0A4),
    (0, 6, 0.67, 0.302, 0xDF4663),
    (0, 7, 0.42, 0.231, 0xF8BA51),
    (4, 1, 0.68, 0.22, 0xF36667),
    (0, 8, 0.53, 0.177, 0xFAD4BE),
    (0, 9, 0.55, 0.27, 0xDE4961),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carriage_advances_after_ink_is_transferred() {
        let start = 1.05;
        let before_strike = typing(start + 0.246 * 0.35, start, FIRST);
        assert_eq!(before_strike.visible, 0);
        assert_eq!(before_strike.travel, 0.);
        let at_strike = typing(start + 0.246 * 0.45, start, FIRST);
        assert_eq!(at_strike.visible, 1);
        assert_eq!(at_strike.travel, 0.);
        let after_advance = typing(start + 0.246 * 1.18, start, FIRST);
        assert_eq!(after_advance.visible, 1);
        assert_eq!(after_advance.travel, PITCH);
    }
}
