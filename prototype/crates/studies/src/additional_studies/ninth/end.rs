//! Looking aft. The quay and its lights recede together. Foam stays on the
//! water as we leave it behind, while the rail and the flagstaff stay with us.
use super::figure::*;
use super::*;

const HORIZON: f32 = 220.;
const LENS: f32 = 680.;
const EYE: f32 = 3.25;
const SUN: f32 = 251.;

// A stationary sky plate. Keep thin high strands separate from the cloud bank
// so the sun can disappear *behind* their edges before it reaches the wharf.
pub(super) fn bay(p: &mut Art) {
    p.area(0.,0.,1020.,285.,|x,y,_|{
        let v = y + 13.*noise(x*0.003,y*0.011) - 0.019*x;
        let haze = 0.46*noise(x*0.005,v*0.055) + 0.27*noise(x*0.013,v*0.11)
            + 0.19*noise(x*0.027,v*0.254) + 0.08*noise(x*0.08,v*0.39);
        let storm = 0.65*noise(x*0.004+0.6,v*0.016) + 0.35*noise(x*0.009,v*0.046);
        [haze,storm,noise(x*0.002+17.,y*0.034)]
    })
}

#[derive(Clone, Copy)]
struct Dusk {
    horizon:f32,
    sun:f32,
    night:f32,
    far:f32,
    quay:f32,
}

impl Dusk {
    fn new(t:f32)->Self {
        let horizon = HORIZON + 2.4*(t*1.27).sin() + 1.4*(t*2.13).sin();
        let far = LENS/(60. + 4.9*t);
        Self { horizon, sun:horizon - 118.+147.*ease(0.,15.,t),
            night:ease(3.2,15.,t),far,quay:horizon+EYE*far }
    }
    fn lamp(self,i:i32)->f32{
        510.+ ((i as f32-5.)*15.+(rnd(i+238)-0.5)*7.5)*self.far
    }
}

fn sky(p:&mut Art,d:Dusk){
    p.area(0.,0.,1020.,d.quay+3.,|x,y,[haze,storm,thread]|{
        let h = y/d.horizon;
        let bright = ease(540.,0.,(x-SUN).abs());
        let warm = mix(grad(0x282640,0xda7880,h),c(0xffab77),bright*ease(-0.4,0.87,h));
        let cool = mix(grad(0x070e22,0x354366,h),c(0xc15b59),bright*ease(0.62,1.14,h));
        let mut col=mix(warm,cool,d.night);
        let r = ((x-SUN)*(x-SUN)+(y-d.sun)*(y-d.sun)*1.12).sqrt();
        let v = 1.-d.night;
        col = mix(col,c(0xffd68c),ease(210.,18.,r)*v*0.72);
        col = mix(col,c(0xfff0c1),ease(55.,20.,r)*v*0.76);
        col = mix(col,grad(0xfffed8,0xff7840,ease(125.,208.,y)),ease(28.,26.,r));
        let density = 0.53*haze+0.39*storm+0.08*thread+0.07*(1.-bright);
        let dark=grad(0x483049,0x0d152c,d.night);
        let lit=grad(0xff997b,0x764463,d.night);
        let clouds=mix(lit,dark,ease(0.40,0.64,density));
        col=mix(col,clouds,0.94*ease(0.43,0.64,density));
        mix(col,grad(0xc57076,0x68435c,d.night),ease(0.76,1.13,h)*0.47)
    });
    for i in 0..66 {
        let x=1018.*rnd(201+i);
        let y=133.*rnd(i+460);
        p.egg(x,y,1.,1.,0.,0xdde8ff,d.night*d.night*rnd(i+92)*0.88);
    }
}

// Shoreline in metres relative to the quay. The skyline is well behind it.
fn shore(p:&mut Art,d:Dusk){
    for j in 0..2 {
        let s=LENS/(LENS/d.far + [1030.,335.][j]);
        let bound= (538./s/12.) as i32+1;
        for i in -bound..=bound{
            let x = 510.+12.*i as f32*s;
            let k=i+1602*j as i32;
            let h = (5.+rnd(k)*12.+noise(i as f32*0.063,32.+j as f32)*19.+rnd(k+70).powi(10)*40.)*s*(0.55+0.45*ease(46.,240.,(x-SUN).abs()));
            let foot=d.horizon+s*EYE;
            let y=foot-h;
            let wall=if j==0 {0x523750} else {0x222033};
            p.boxa(x,y,12.6*s,h+1.,wall,if j==0{0.55}else{0.89});
            if rnd(k+8)<0.4{p.boxa(x+3.*s,y-2.1*s,6.*s,2.1*s,wall,0.72)}
            for q in 0..3 {
                let b=k*17+q;
                let by=y+4.+((rnd(b+7)*0.7*h)/(2.9*s)).floor()*s*2.9;
                p.boxa(x+(1.+rnd(b+17)*7.)*s,by,s*1.5+1.,1.4,0xffcd86,(0.23+0.6*d.night)*rnd(b));
            }
        }
        let bottom=d.horizon+EYE*s;
        p.rect(0.,bottom,1021.,d.quay-bottom+2.,if j==0 {0x52445c} else {0x272537});
    }
    // A long low warehouse roof, stacks and the skeletons of the gantries.
    let f=Frame::new((510.,d.quay),d.far,0.);
    for i in -9..=9{
        let x=i as f32*9.;
        let y=-1.9-rnd(i+21)*2.1;
        if x.abs()<18.{continue}
        f.poly(p,&[(x,0.),(x,y),(x+3.,y-0.8),(x+9.1,y),(x+9.1,0.)],0x161624);
        if i%2==0{ f.line(p,(x+6.,y),(x+6.,y-2.4),0.6,0x171625,1.); }
        for u in 0..5{
            let a=x+1.+1.4*u as f32;
            f.line(p,(a,y+0.62),(a+0.7,y+0.62),0.33,0xffaf68,(0.38+0.5*d.night)*rnd(i*47+u))
        }
    }
    for (x,y) in [(13.,-11.),(22.,-8.5),(-40.,-7.5)]{
        let s=if x>0.{1.}else{-1.};
        f.line(p,(x,0.),(x,y),0.43,0x151323,1.);
        f.line(p,(x-1.6,0.),(x,y*0.55),0.26,0x151323,1.);
        let boom=(x-s*7.,y*0.68-2.8);
        let back=(x+s*3.,y*0.68+0.2);
        f.line(p,boom,back,0.32,0x151323,1.);
        for a in [back,boom,(x-s*4.,y*0.68-1.6)] {f.line(p,a,(x,y-0.65),0.11,0x281a2a,0.98)}
        f.line(p,(x,y-0.65),(x,y),0.16,0x211423,1.);
        f.line(p,boom,shift(boom,0.,2.8),0.079,0x201624,0.92);
        f.spot(p,x,y-0.65,0.15,0.13,0xff5541,0.95);
    }
    p.rect(0.,d.quay-1.2*d.far,1020.,1.2*d.far+2.,0x100f19);
    for i in -4..=14{
        let x=d.lamp(i);
        if !(-32. ..1053.).contains(&x){continue}
        let y=d.quay-(2.3+rnd(i+55)*0.76)*d.far;
        p.line((x,y),(x,d.quay),1.6,0x14101b);
        let red = i%4!=3;let strength=0.38+0.62*rnd(i+92);p.glow(x,y,24.*strength+4.,20.*strength+3.,if red{0xff913d}else{0x69bbf2},strength*(0.23+0.46*d.night));
        p.oval(x,y,2.8*strength,2.5*strength,if red{0xffda93}else{0xb3dcf9});
        p.oval(x,y,1.3,1.3,0xfffde3);
    }
}

// Distances in the frame of the ferry. A patch of churned water drifts aft
// at the speed of the boat. Dividing by depth gives its actual screen speed.
fn depth(y:f32,d:Dusk)->f32{LENS*EYE/(y-d.horizon).max(1.)}

fn water(p:&mut Art,d:Dusk,t:f32){
    let sunset=ease(d.horizon+8.,d.horizon-19.,d.sun);
    let far=mix(c(0x9d6377),c(0x443650),d.night);
    let near=grad(0x27283b,0x0c1527,d.night);
    let glint=grad(0xffac69,0xb15659,d.night);
    let milk=grad(0xffdbbd,0xadc4d2,d.night);
    let shadow=grad(0x271e32,0x050e1b,d.night);
    let separation=15.*d.far;
    let lights:[f32;19]=std::array::from_fn(|i| d.lamp(i as i32-4));
    p.area(0.,d.quay,1020.,600.,|x,y,old|{
        if y<d.quay{return old}
        let dist = depth(y,d);
        let u = (x-510.)*dist/LENS;
        let v = dist-4.9*t;
        let h = ease(0.,310.,y-d.quay);
        let k = 1./(1.+0.0052*(y-d.quay));
        let swell=noise(x*0.009+k*t*0.34, y*0.086+t*1.35);
        let ripple=noise(x*0.026+swell*1.7,y*0.23+t*1.86);
        let fine=noise(x*0.083-t*0.8,y*0.59+t);
        let slope = (0.48*swell + 0.37*ripple + 0.15*fine)-0.5;
        let mut col=mix(far,near,ease(0.,0.77,h)*0.75+0.23);
        // Long, intermittent reflections on facets directed at the viewer.
        let streak = (x-SUN+30.*slope+13.*(swell-0.5)).abs();
        let band = ease(139.+67.*h, 6.,streak);
        let spec = ease(0.045,0.29,slope+band*0.135);
        col=mix(col,shadow,ease(-0.01,-0.25,slope));
        col=mix(col,glint,band*(0.26+spec*0.7)*(1.-0.77*d.night));
        col=mix(col,c(0xfff3b4),ease(1.,0.04,streak/55.)*ease(0.015,0.16,slope)*sunset);
        col=mix(col,grad(0xda9b9b,0x6a719b,d.night),0.54*spec*(1.-band));
        let lensx=x+slope*69.+9.*(ripple-0.5);
        let k=(((lensx-510.)/separation).round()+9.).clamp(1.,17.) as usize;
        let mut i=k;
        for j in [k-1,k+1]{if (lensx-lights[j]).abs()<(lensx-lights[i]).abs(){i=j}}
        let beam=(lensx-lights[i]).abs();
        let f=ease(13.+h*31.,1.,beam)*ease(0.025,0.19,slope)*ease(185.,0.,y-d.quay);
        col=mix(col,c(if i%4!=3{0xffb862}else{0x9bd5fc}),f*(0.65+0.35*d.night)*(0.38+0.62*rnd(i as i32+88)));
        // Two curls peeling off the stern and aerated, streaky prop wash.
        let drift=(v*0.18).sin()*0.21+0.008*dist*(v*0.081).sin();
        let side=(u+drift).abs();
        let turb=noise(u*0.79,v*0.95);
        let chop=noise(u*2.97+t*0.23,v*3.4+turb);
        let froth=0.32*turb+0.23*chop+0.31*fine+0.14*ripple;
        let edge=side - (1.72+dist*0.12+0.9*(turb-0.5)+0.52*(chop-0.5));
        let lip=ease(0.66+dist*0.011,0.,edge.abs());
        let trail=ease(2.5+0.039*dist,0.22,side);
        let age=ease((LENS/d.far).min(83.),6.,dist);
        let churn=(0.48*trail+0.69*lip+0.13*ease(0.25,-1.,edge))*age;
        let crest=ease(0.54,0.98,froth+0.52*churn)*ease(0.025,0.29,churn);
        col=mix(col,grad(0x9392a3,0x536d89,d.night),churn*0.89);
        mix(col,milk,crest*0.92)
    });
}

// Short lengths of fabric joined at their edges. Each link bends, but
// cannot lengthen as the gust travels from the luff to the two loose tips.
fn ribbon(t:f32)->[Pt;45]{
    let mut pts=[(863.,54.);45];
    for i in 1..pts.len(){
        let u=i as f32/44.;
        let q=t*4.3-u*8.6;
        let bend=0.21+0.14*(1.9*t-u*3.).sin() + (0.26+u*0.36)*q.sin()
            + 0.17*u*(q*2.7+0.5*t).cos();
        pts[i]=shift(pts[i-1],-5.8*bend.cos(),5.8*bend.sin())
    }
    pts
}
fn stern(p:&mut Art,d:Dusk,t:f32){
    let pts=ribbon(t);
    let at=|i:usize,v:f32|{
        let u=i as f32/44.;
        let q=v;
        let (x,y)=pts[i];
        (x, y+94.*q*(1.-u*0.29)+q*u*7.*(4.3*t-8.6*u+0.53).cos())
    };
    for i in 0..44{
        let a=pts[i];
        let b=pts[i+1];
        // Rasterise one ruled strip. The half-open x range prevents a dark
        // stitching line where two translucent triangles would overlap.
        let top=at(i,0.);
        let bottom=at(i,1.);
        let tangent=(a.1-b.1)/5.8;
        let next=if i<43{(b.1-pts[i+2].1)/5.8}else{tangent};
        p.area(b.0-6.,a.1-9.,a.0+2.,bottom.1+9.,|x,y,bg|{
            if x<b.0||x>=a.0{return bg}
            let q=(a.0-x)/(a.0-b.0);
            let u=(i as f32+q)/44.;
            let l=lerp(top.1,b.1,q);
            let r=lerp(bottom.1,at(i+1,1.).1,q);
            let v=(y-l)/(r-l);
            let notch=(u-0.685).max(0.)*1.58;
            if v<0.||v>1.||(v-0.5).abs()<notch{return bg}
            let bend=lerp(tangent,next,q);
            let strength=0.46-0.48*bend-0.26*v+0.1*(22.*u+4.*v-t*5.).sin();
            let cloth=grad(0x81202b,0xf6552b,strength);
            let seam=(v-0.5).abs()>0.477 || ((v-0.5).abs()-notch<0.024 && notch>0.);
            let fabric=if seam{mix(cloth,c(0xffbb87),0.43)}else{cloth};
            mix(fabric,c(0x241624),d.night*0.61)
        });
    }
    p.rect(862.,36.,12.,530.,0x100e19);
    p.boxa(862.,36.,2.8,494.,0xffb375,0.82-d.night*0.58);
    p.rect(872.,36.,2.,500.,0x393042);
    p.oval(868.,36.,9.,8.,0x241e29);
    p.egg(865.,33.,5.,2.2,-0.33,0xf6b377,0.77-0.53*d.night);
    for a in [54.,148.]{
        p.line((858.,a),(875.,a+1.),4.,0x2d2330);
        p.stroke((858.,a-1.),(868.,a-1.),1.8,0xf9cd8d,0.66);
    }
    for x in [142.,868.]{
        p.rect(x-9.,546.,18.,61.,0x0b0c13);
        p.boxa(x-9.,550.,3.,56.,0xf3b171,0.39-0.25*d.night);
        p.rect(x-14.,539.,28.,21.,0x100f16);
    }
    p.fade(0.,518.,1020.,31.,0x6a4940,0x12131e);
    p.rect(0.,535.,1020.,16.,0x0e0e17);
    p.rect(0.,546.,1020.,3.,0x211c28);
    p.area(0.,517.,1020.,536.,|x,y,col|{
        let glow=ease(536.,519.,y)*ease(411.,0.,(x-SUN).abs());
        mix(mix(col,c(0x161727),0.71*d.night),c(0xffcb86),glow*(1.-0.88*d.night)*(0.74+0.26*noise(x*0.1,y*0.52)))
    });
    p.boxa(0.,518.,1020.,1.9,0xc0ad9d,0.49-0.22*d.night);
    for x in [142.,868.]{
        p.rect(x-21.,516.,42.,36.,0x12111b);
        p.fade(x-20.,516.,40.,18.,0x504350,0x171622);
        p.oval(x,537.,5.,5.,0x090a10);
        p.egg(x-1.,535.,3.2,1.7,-0.19,0xe29d68,0.5);
    }
    p.rect(855.,493.,26.,24.,0x110e18);
    p.rect(852.,493.,32.,5.,0x30293a);
}
pub(super) fn sail(p:&mut Art,_:&Art,t:f32){
    let d=Dusk::new(t);
    sky(p,d);
    shore(p,d);
    water(p,d,t);
    stern(p,d,t)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn cloth_is_tied_and_wake_recedes(){
        let mut last=f32::MAX;
        for i in 0..=150{
            let t=i as f32*0.1;
            let d=Dusk::new(t);
            let pts=ribbon(t);
            assert_eq!(pts[0],(863.,54.));
            for a in pts.windows(2){assert!((len(delta(a[1],a[0]))-5.8).abs()<0.001)}
            let z=8.+4.9*t;
            let y=EYE*LENS/z;
            assert!(y<last && y>d.quay-d.horizon);
            assert!((depth(y+d.horizon,d)-z).abs()<0.001);
            last=y;
        }
    }
}
