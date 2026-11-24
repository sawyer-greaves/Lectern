//! Bounded editor pasteboard geometry. Presentation output still clips to paper.
use crate::model::{Dimensions,Rect};
/// One slide of pasteboard beyond each edge; objects may span up to two slides.
pub fn valid_rect(r:Rect,s:Dimensions)->bool {
    let (w,h)=(s.width as f64,s.height as f64);
    [r.x,r.y,r.width,r.height].iter().all(|n|n.is_finite()) &&
    r.width>=1.0&&r.height>=1.0&&r.width<=2.0*w&&r.height<=2.0*h&&
    r.x>=-w&&r.y>=-h&&r.x+r.width<=2.0*w&&r.y+r.height<=2.0*h
}
pub fn on_slide(r:Rect,s:Dimensions)->bool {
    r.x>=0.0&&r.y>=0.0&&r.x+r.width<=s.width as f64&&r.y+r.height<=s.height as f64
}
pub fn clamp_position(mut r:Rect,s:Dimensions)->Rect {
    r.x=r.x.clamp(-(s.width as f64),2.0*s.width as f64-r.width);
    r.y=r.y.clamp(-(s.height as f64),2.0*s.height as f64-r.height);r
}
/// Recover without resizing unless the object is larger than the slide.
pub fn bring_onto_slide(mut r:Rect,s:Dimensions)->Rect {
    let scale=(s.width as f64/r.width).min(s.height as f64/r.height).min(1.0);
    r.width=(r.width*scale).clamp(1.0,s.width as f64);r.height=(r.height*scale).clamp(1.0,s.height as f64);
    r.x=r.x.clamp(0.0,s.width as f64-r.width);r.y=r.y.clamp(0.0,s.height as f64-r.height);r
}
