//! Presentation-only state: monotonic stopwatch and bounded navigation, never deck edits.
use std::time::Duration;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Stopwatch {elapsed:Duration,since:Option<Duration>,started:bool}
impl Stopwatch {
    pub fn running(&self)->bool{self.since.is_some()}
    pub fn started(&self)->bool{self.started}
    pub fn elapsed(&self,now:Duration)->Duration{self.elapsed+self.since.map_or(Duration::ZERO,|since|now.saturating_sub(since))}
    pub fn start(&mut self,now:Duration){if self.since.is_none(){self.since=Some(now);}self.started=true;}
    pub fn pause(&mut self,now:Duration){self.elapsed=self.elapsed(now);self.since=None;}
    pub fn reset(&mut self){*self=Self::default();}
}
pub fn format_time(elapsed:Duration)->String{let seconds=elapsed.as_secs();if seconds>=3600{format!("{}:{:02}:{:02}",seconds/3600,seconds/60%60,seconds%60)}else{format!("{:02}:{:02}",seconds/60,seconds%60)}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Navigation {Previous,Next,First,Last}
#[derive(Clone,Debug)]
pub struct Talk {pub index:usize,pub count:usize,pub step:usize,steps:Vec<usize>,pub clock:Stopwatch}
impl Talk {
    pub fn new(count:usize,index:usize)->Result<Self,String>{if count==0||index>=count{return Err("The presentation has no valid starting slide.".into());}Ok(Self{index,count,step:0,steps:vec![0;count],clock:Default::default()})}
    pub fn with_appearances(steps:Vec<usize>,index:usize)->Result<Self,String>{
        let mut talk=Self::new(steps.len(),index)?;talk.steps=steps;Ok(talk)
    }
    pub fn total_steps(&self)->usize{self.steps[self.index]}
    pub fn can_previous(&self)->bool{self.index>0||self.step>0}
    pub fn can_next(&self)->bool{self.index+1<self.count||self.step<self.total_steps()}
    pub fn navigate(&mut self,action:Navigation,now:Duration)->bool{
        let before=(self.index,self.step);
        match action {
            Navigation::Next if self.step<self.total_steps()=>self.step+=1,
            Navigation::Next if self.index+1<self.count=>{self.index+=1;self.step=0;},
            Navigation::Previous if self.step>0=>self.step-=1,
            Navigation::Previous if self.index>0=>{self.index-=1;self.step=self.total_steps();},
            Navigation::First=>{self.index=0;self.step=0;},
            Navigation::Last=>{self.index=self.count-1;self.step=0;},
            _=>(),
        }
        let changed=before!=(self.index,self.step);
        if changed && (self.index>before.0 || (self.index==before.0 && self.step>before.1)) && !self.clock.started(){self.clock.start(now);}
        changed
    }
    pub fn upcoming(&self)->Option<usize>{(self.index+1<self.count).then_some(self.index+1)}
}
/// A separate display must have a different desktop area, not a mirrored geometry.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DisplayArea {pub x:i32,pub y:i32,pub width:i32,pub height:i32}
pub fn audience_display(areas:&[DisplayArea],presenter:usize)->Option<usize>{let own=areas.get(presenter)?;areas.iter().enumerate().filter(|(i,a)|*i!=presenter && *a!=own).max_by_key(|(_,a)|i64::from(a.width)*i64::from(a.height)).map(|(i,_)|i)}
/// Prefer a known external output; otherwise choose the largest area. Keep the
/// console on its existing area where possible, or choose another output.
pub fn display_pair(areas:&[DisplayArea],owner:usize,external:&[bool])->Option<(usize,usize)>{
    areas.get(owner)?;let audience=areas.iter().enumerate().filter(|(_,a)|a.width>0 && a.height>0).max_by_key(|(i,a)|(external.get(*i).copied().unwrap_or(false),i64::from(a.width)*i64::from(a.height)))?.0;
    let console=if areas[owner]!=areas[audience]{owner}else{audience_display(areas,audience)?};Some((audience,console))
}
