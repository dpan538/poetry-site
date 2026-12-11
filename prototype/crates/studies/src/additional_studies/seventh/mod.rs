//! Manuscript studies 38–47. All coordinates are in a square-pixel 1020×600 film plane.
mod aisle;
mod album;
mod bottle;
mod breakfast;
mod counter;
mod feet;
use super::ink;
mod laundry;
mod only;
mod paper;
mod siren;
mod snapshot;
mod spring;
mod stage;
mod window;
mod winter;
mod wrapper;
use crate::scene::{Material, Sample};
use ink::*;

pub(in crate::scene) fn duration(kind: u8) -> f32 {
    [16., 13., 18., 15., 14., 16., 20., 15., 14., 16.][(kind - 38) as usize]
}

pub(in crate::scene) struct Artwork {
    kind: u8,
    base: Art,
    frame: Art,
    paper: Option<paper::Motion>,
    sunlight: breakfast::Sunlight,
    bottle: Option<bottle::Bottle>,
    album: Option<album::Album>,
    scratch: Option<Art>,
}
impl Artwork {
    pub(in crate::scene) fn new(kind: u8, cols: usize, rows: usize) -> Self {
        let mut base = Art::new(cols, rows);
        let mut bottle = None;
        let mut sunlight = breakfast::Sunlight::default();
        match kind {
            38 => aisle::shop(&mut base),
            39 => wrapper::carpet(&mut base),
            40 => window::outside(&mut base),
            41 => breakfast::interior(&mut base, &mut sunlight),
            42 => feet::snow(&mut base),
            43 => only::city(&mut base),
            44 => spring::shop(&mut base),
            45 => siren::sea(&mut base),
            46 => bottle = Some(bottle::glass(&mut base)),
            47 => winter::wall(&mut base),
            _ => unreachable!(),
        }
        Self {
            kind,
            sunlight,
            bottle,
            album: (kind == 44).then(|| album::Album::new(cols, rows)),
            frame: base.clone(),
            paper: (kind == 39).then(paper::Motion::solve),
            scratch: matches!(kind, 38 | 44 | 45 | 46 | 47).then(|| Art::new(cols, rows)),
            base,
        }
    }
    pub(in crate::scene) fn update(&mut self, t: f32) {
        let t = t.clamp(0., duration(self.kind));
        let p = &mut self.frame;
        p.px.copy_from_slice(&self.base.px);
        match self.kind {
            38 => aisle::run(p, t, self.scratch.as_mut().unwrap(), &self.base),
            39 => wrapper::peel(p, t, self.paper.as_ref().unwrap(), &self.base),
            40 => window::gaze(p, t),
            41 => breakfast::dining(p, t, &self.sunlight),
            42 => feet::hops(p, t),
            43 => only::withdraw(p, t),
            44 => {
                let a = self.scratch.as_mut().unwrap();
                if t < 11.6 {
                    spring::open(p, t, a);
                }
                if t > 8. {
                    self.album.as_mut().unwrap().turn(p, a, t);
                }
            }
            45 => siren::sing(p, t, self.scratch.as_mut().unwrap()),
            46 => bottle::bend(
                p,
                t,
                self.scratch.as_mut().unwrap(),
                self.bottle.as_mut().unwrap(),
            ),
            47 => winter::thaw(p, t, self.scratch.as_mut().unwrap()),
            _ => unreachable!(),
        }
    }
    pub(in crate::scene) fn sample(&self, x: usize, y: usize) -> Sample {
        Sample::new(self.frame.px[y * self.frame.w + x], Material::Solid)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seventh_seeks_without_history() {
        for k in 38..=47 {
            let mut a = Artwork::new(k, 204, 120);
            a.update(0.);
            let first = a.frame.px.clone();
            a.update(6.25);
            let m = a.frame.px.clone();
            a.update(duration(k));
            assert!(m != a.frame.px, "{k}");
            assert!(m.iter().flatten().all(|v| v.is_finite()));
            a.update(6.25);
            assert!(a.frame.px == m, "{k}");
            a.update(0.);
            assert!(a.frame.px == first && m != first, "{k}");
        }
    }
}
