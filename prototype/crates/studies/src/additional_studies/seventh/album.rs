use super::ink::*;
pub(super) const PAGE_SCALE: f32 = 0.18;
pub(super) const PAGE_TOP: f32 = 196.8 - 600. * PAGE_SCALE;
const PAPER: u32 = 0xf5dfb6;
const ROSE: u32 = 0xb7413b;
const INK: u32 = 0x472d37;

// Integrate the printed area covered by a screen pixel. The fractional weights
// keep even fine ink strokes continuous as the camera recedes.
fn print_sample(page: &Art, u: f32, v: f32, footprint: f32) -> Color {
    if footprint <= page.unit * 1.001 {
        return page.at(u, v);
    }
    let half = footprint * 0.5;
    let left = ((u - half) / page.unit).max(0.);
    let right = ((u + half) / page.unit).min(page.w as f32);
    let top = ((v - half) / page.unit).max(0.);
    let bottom = ((v + half) / page.unit).min(page.h as f32);
    let area = (right - left) * (bottom - top);
    if area < 0.0001 {
        return page.at(u, v);
    }
    let mut total = [0.; 3];
    for j in top as usize..bottom.ceil() as usize {
        let wy = bottom.min(j as f32 + 1.) - top.max(j as f32);
        for i in left as usize..right.ceil() as usize {
            let wx = right.min(i as f32 + 1.) - left.max(i as f32);
            let ink = page.px[j * page.w + i];
            for channel in 0..3 {
                total[channel] += ink[channel] * wx * wy;
            }
        }
    }
    mul(total, 1. / area)
}

// Draw the cloth cover and page block at the current magnification. Enlarging
// a distant raster of the book rest would also enlarge its pixel steps.
fn binding(back: Color, u: f32, v: f32, footprint: f32) -> Color {
    let edge = (u / 1020.).min(1.);
    let coverage = |d: f32| (0.5 + d / footprint).clamp(0., 1.);
    let cloth = coverage(
        (1054. - u)
            .min(v + 32. - 14. * edge)
            .min(634. + 4. * edge - v),
    );
    if cloth == 0. {
        return back;
    }
    let paper = coverage(
        (1031. - u)
            .min(v + 13. - 16. * edge)
            .min(618. + 8. * edge - v),
    );
    let pages = grad(0xb99c80, 0xe5d3b9, ease(626., 598., v));
    let linen = grad(0x722f3a, 0x964a51, ease(0., 0.22, edge));
    mix(back, mix(linen, pages, paper), cloth)
}

// The paper turns around a moving cylindrical fold. Both sides are
// sampled by arc length, so print doesn't stretch when the leaf curls.
pub(super) struct Album {
    shelf: Art,
    recto: Art,
    verso: Art,
}
impl Album {
    pub(super) fn new(w: usize, h: usize) -> Self {
        let mut shelf = Art::new(w, h);
        super::counter::paint(&mut shelf);
        let mut verso = Art::new(w, h);
        super::snapshot::print(&mut verso);
        Self {
            shelf,
            recto: Art::new(w, h),
            verso,
        }
    }
    pub(super) fn turn(&mut self, p: &mut Art, old: &mut Art, t: f32) {
        let turn = ease(8., 11.6, t);
        if turn < 1. {
            old.px.copy_from_slice(&p.px);
        }
        willow(&mut self.recto, t);
        // Pause on the complete spread before the shop comes into view.
        let spread = ease(12., 14.85, t);
        let depart = ease(15.6, 19.6, t);
        let pull = spread * 0.82 + depart * 0.18;
        let size = 1. - 0.526 * spread - (0.474 - PAGE_SCALE) * depart;
        let seam = 510. * spread;
        let top = 156. * spread + (PAGE_TOP - 156.) * depart;
        let footprint = p.unit / size;
        p.all(|x, y, _| {
            let dx = (x - seam) / size;
            let edge = dx.abs() / 1020.;
            let dy = (y - top) / size - 18. * pull * edge + 17. * pull * (edge * PI).sin();
            if turn >= 1. {
                let d = (1020. - dx.abs()).min(dy).min(600. - dy);
                let coverage = (0.5 + d / footprint).clamp(0., 1.);
                let back = if coverage < 1. {
                    let v = (y - top) / size;
                    let shop = self
                        .shelf
                        .at(510. + dx * PAGE_SCALE, PAGE_TOP + v * PAGE_SCALE);
                    binding(shop, dx.abs(), v, footprint)
                } else {
                    [0.; 3]
                };
                if coverage == 0. {
                    return back;
                }
                let ink = if dx < 0. {
                    print_sample(&self.verso, 1020. + dx, dy, footprint)
                } else {
                    print_sample(&self.recto, dx, dy, footprint)
                };
                let shade = 0.996 - pull * (0.24 * ease(0.13, 0., edge) + 0.05 * edge);
                return mix(back, mul(ink, shade), coverage);
            }
            let paper = |u: f32, v: f32| self.recto.at(u, v);
            let q = turn + 0.12 * (dy / 600. - 0.5) * (PI * turn).sin();
            let r = 108. * (PI * q).sin();
            let tangent = 1020. * (1. - q) - PI * 0.5 * r;
            let fold = tangent + r;
            let free = 1020. * (1. - 2. * q);
            if dx >= fold {
                return mul(
                    paper(dx, dy),
                    1. - 0.39 * ease(1., 0., (dx - fold) / (1. + r * 0.85)),
                );
            }
            if dx < free {
                return mul(old.at(dx, dy), 1. - 0.23 * ease(free - r, free, dx));
            }
            let phi = ((dx - tangent) / r.max(0.001)).clamp(0., 1.).asin();
            let arc = if dx < tangent {
                tangent + PI * r + tangent - dx
            } else {
                tangent + r * (PI - phi)
            };
            let back = self.verso.at(1020. - arc, dy);
            mul(back, 0.94 - 0.49 * phi.sin() + 0.22 * (phi * 2.).sin())
        });
    }
}

fn willow(p: &mut Art, t: f32) {
    p.fade(0., 0., 1020., 600., 0x79aeb3, 0xffebbe);
    p.glow(707., 317., 443., 344., 0xffe6bc, 0.88);
    p.oval(715., 206., 99., 99., 0xffe3a9);
    for j in 0..15 {
        let x = 175. + rnd(j) * 870.;
        p.egg(
            x,
            212. + hash(j, 6) * 166.,
            53. + hash(j, 7) * 118.,
            3. + rnd(j + 83) * 6.,
            -0.02,
            0xffedcd,
            0.46,
        );
    }
    p.area(0., 268., 1020., 600., |x, y, b| {
        let hill = 336. + 31. * (x * 0.012).sin() + 38. * noise(x * 0.007, 7.);
        if y < hill {
            return b;
        }
        if y < 393. + 27. * (x * 0.008).cos() {
            return grad(0x608989, 0x9cbbb0, (y - hill) * 0.017);
        }
        if y < 438. + 6. * (x * 0.026).sin() {
            return c(0x406961);
        }
        grad(0xa6c8b3, 0x42838b, (y - 441.) / 143.)
    });
    for i in 0..132 {
        let y = 446. + rnd(i) * 131.;
        let x = hash(i, 18) * 1012. + 7. * (t * 1.2 + i as f32).sin();
        p.egg(
            x,
            y,
            4. + hash(i, 5) * 48.,
            1.4,
            0.,
            if (x - 713.).abs() < 99. {
                0xffdf9a
            } else {
                0xd6e0c3
            },
            0.46,
        );
    }
    p.poly(
        &[
            (0., 397.),
            (240., 478.),
            (479., 544.),
            (576., 600.),
            (0., 600.),
        ],
        0x52654d,
    );
    for i in 0..235 {
        let x = hash(i, 8) * 430.;
        let y = 430. + 0.27 * x + hash(i, 77) * 112.;
        p.egg(
            x,
            y,
            12.,
            3.,
            -1. + 0.42 * (x * 0.015 + t).sin(),
            if i % 3 == 0 { 0xadb757 } else { 0x78914c },
            0.85,
        );
    }
    // Boughs share a trunk. The delay grows down each flexible frond.
    p.poly(
        &[
            (75., 552.),
            (121., 439.),
            (130., 296.),
            (102., 185.),
            (155., 41.),
            (202., 38.),
            (151., 175.),
            (202., 299.),
            (167., 458.),
            (219., 546.),
        ],
        0x2d4643,
    );
    for j in 0..5 {
        let h = 219. - j as f32 * 23.;
        let start = (145., h + 73.);
        let end = (270. + j as f32 * 91., h - 62.);
        let ctrl = (249. + j as f32 * 29., h - 147.);
        p.curve(start, ctrl, end, 23. - j as f32 * 3., 0x314741);
        for i in 0..18 {
            let v = 0.18 + 0.82 * i as f32 / 17.;
            let u = 1. - v;
            let x = u * u * start.0 + 2. * u * v * ctrl.0 + v * v * end.0;
            let y = u * u * start.1 + 2. * u * v * ctrl.1 + v * v * end.1;
            let len = 65. + hash(i, j) * 219.;
            let mut last = (x, y);
            for k in 1..=16 {
                let f = k as f32 / 16.;
                let gust = (t * 1.55 + x * 0.012 - f * 2.7).sin();
                let pt = (x + f * (24. + gust * 18. + hash(i, 8) * 22.), y + f * len);
                let col = [0x304f43, 0x557848, 0x778d4d, 0x90a856, 0x526b44][(j + i) as usize % 5];
                p.stroke(last, pt, 1.7, col, 0.91);
                p.egg(
                    pt.0,
                    pt.1,
                    12.,
                    3.3,
                    1.22 - gust * 0.25 + if k % 2 == 0 { 0.32 } else { -0.31 },
                    col,
                    0.94,
                );
                last = pt;
            }
        }
    }
    let (x, y) = (788. + 30. * (t * 0.96).sin(), 150. + 20. * (t * 1.34).cos());
    let (sn, cs) = (-0.32 + 0.17 * (t * 1.28).sin()).sin_cos();
    let point = |u: f32, v: f32| (x + u * cs - v * sn, y + u * sn + v * cs);
    let tail = point(0., 99.);
    p.curve((309., 416.), (642., 385.), (x, y), 1.95, 0x70423c);
    // A lone kite flyer on the bank.
    p.oval(284., 399., 10., 11., 0x303338);
    p.poly(
        &[(278., 410.), (291., 409.), (301., 464.), (268., 464.)],
        0x863539,
    );
    p.line((289., 424.), (309., 416.), 6., 0x863539);
    p.line((279., 458.), (273., 485.), 6., INK);
    p.line((290., 458.), (296., 484.), 6., INK);
    p.egg(285., 485., 26., 4., 0., 0x283835, 0.72);
    for side in [-1., 1.] {
        p.poly(
            &[point(0., -72.), point(side * 62., 0.), (x, y)],
            if side < 0. { 0xbf3830 } else { 0x8c2630 },
        );
        p.poly(
            &[(x, y), point(side * 62., 0.), tail],
            if side < 0. { 0xe87539 } else { 0xc13632 },
        );
    }
    p.line(point(-62., 0.), point(62., 0.), 2.5, PAPER);
    p.line(point(0., -72.), tail, 2.1, PAPER);
    let mut last = tail;
    for j in 1..=30 {
        let f = j as f32 / 30.;
        let pt = (
            tail.0 + f * (41. + 32. * (t * 2.1 - f * 7.).sin()),
            tail.1 + 158. * f,
        );
        p.line(last, pt, 2.1, ROSE);
        if j % 5 == 0 {
            p.poly(
                &[
                    (pt.0 - 12., pt.1 - 9.),
                    (pt.0 + 11., pt.1 + 7.),
                    (pt.0 + 14., pt.1 - 5.),
                    (pt.0 - 11., pt.1 + 5.),
                ],
                ROSE,
            );
        }
        last = pt;
    }
    for (inset, col, w) in [(0., PAPER, 27.), (29., INK, 3.), (35., PAPER, 3.)] {
        for (x, y, dx, dy) in [
            (inset, inset, 1020. - 2. * inset, w),
            (inset, 600. - inset - w, 1020. - 2. * inset, w),
            (inset, inset, w, 600. - 2. * inset),
            (1020. - inset - w, inset, w, 600. - 2. * inset),
        ] {
            p.rect(x, y, dx, dy, col);
        }
    }
}
