//! Session-only image cache and directory watches. Never changes deck geometry.
use std::{cell::{Cell, RefCell}, collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, rc::Rc};
use adw::{gio, glib, prelude::*};
use lectern::{figures::{self, Stamp, View, Views}, model::{AssetSource, Deck, LinkedAsset}};

#[derive(Clone, Debug, PartialEq)]
struct Seen { asset: LinkedAsset, path: Result<PathBuf,String>, stamp: Result<Stamp,String> }

pub struct Links {
    pub views: Rc<RefCell<Views>>,
    media_sources: Rc<RefCell<BTreeMap<String,PathBuf>>>,
    desired: RefCell<(Vec<LinkedAsset>, Option<PathBuf>)>,
    seen: RefCell<BTreeMap<String,Seen>>,
    monitors: RefCell<Vec<gio::FileMonitor>>,
    invalidated: Rc<Cell<bool>>,
    busy: Cell<bool>,
    generation: Cell<u64>,
    changed: Cell<bool>,
    events: Rc<Cell<u64>>,
}
impl Links {
    pub fn new(views: Rc<RefCell<Views>>, media_sources:Rc<RefCell<BTreeMap<String,PathBuf>>>) -> Rc<Self> {
        Rc::new(Self { views, media_sources, desired:RefCell::new((Vec::new(),None)), seen:RefCell::new(BTreeMap::new()),
            monitors:RefCell::new(Vec::new()), invalidated:Rc::new(Cell::new(true)), busy:Cell::new(false),generation:Cell::new(0),changed:Cell::new(false),events:Rc::new(Cell::new(0)) })
    }
    pub fn is_loading(&self) -> bool { self.busy.get() }
    pub fn take_changed(&self) -> bool { self.changed.replace(false) }
    pub fn is_busy(&self) -> bool { self.busy.get() || self.changed.get() }
    pub fn invalidate(&self) { self.invalidated.set(true); }
    pub fn event_count(&self) -> u64 { self.events.get() }

    fn watch(&self, assets: &[LinkedAsset], directory: Option<&Path>) {
        for monitor in self.monitors.borrow_mut().drain(..) { monitor.cancel(); }
        let targets: Vec<PathBuf> = assets.iter().filter_map(|asset| match &asset.source {
            AssetSource::External {path} => Some(PathBuf::from(path)),
            AssetSource::Project {path} | AssetSource::Owned {path} => directory.map(|directory| directory.join(path)),
        }).collect();
        let roots: BTreeSet<_> = targets.iter().filter_map(|path|
            path.ancestors().skip(1).find(|parent| parent.is_dir()).map(Path::to_path_buf)).collect();
        for root in roots {
            let Ok(monitor) = gio::File::for_path(&root).monitor_directory(gio::FileMonitorFlags::WATCH_MOVES,gio::Cancellable::NONE) else { continue; };
            let invalidated = self.invalidated.clone(); let targets = targets.clone();
            let events = self.events.clone();
            monitor.connect_changed(move |_,file,other,_| {
                if [Some(file),other].into_iter().flatten().filter_map(|file| file.path()).any(|path|
                    targets.iter().any(|target| path == *target || target.starts_with(&path))) {
                    invalidated.set(true);
                    events.set(events.get().wrapping_add(1));
                }
            });
            self.monitors.borrow_mut().push(monitor);
        }
    }

    /// Gio events trigger rereads. Periodic stat reconciliation also recovers
    /// missing/replaced parent directories and filesystems with limited watches.
    pub fn poll(self: &Rc<Self>, deck: &Deck, directory: Option<PathBuf>) {
        let mut used: BTreeSet<&str> = deck.slides.iter().flat_map(|slide| &slide.elements)
            .flat_map(|element| element.content.asset_ids()).collect();
        if let Some(b)=&deck.bibliography{used.insert(&b.asset_id);}
        if let Some(id)=deck.template.background_asset_id.as_deref() {used.insert(id);}
        if let Some(id) = deck.template.logo_asset_id.as_deref() { used.insert(id); }
        let assets: Vec<_> = deck.assets.iter().filter(|asset| used.contains(asset.id.as_str())).cloned().collect();
        *self.media_sources.borrow_mut()=assets.iter().filter(|asset|asset.media_type.is_video()).filter_map(|asset|figures::resolve(asset,directory.as_deref()).ok().map(|path|(asset.id.clone(),path))).collect();
        let desired = (assets.clone(),directory.clone());
        if *self.desired.borrow() != desired {
            self.generation.set(self.generation.get().wrapping_add(1));
            self.watch(&assets,directory.as_deref());
            let mut views = self.views.borrow_mut();
            let old = self.desired.borrow();
            views.retain(|id,_| used.contains(id.as_str()));
            self.seen.borrow_mut().retain(|id,_| used.contains(id.as_str()));
            for asset in &assets {
                if old.1 != directory || !old.0.contains(asset) {
                    views.insert(asset.id.clone(),View {bibliography:None,image:None,message:if asset.media_type==lectern::model::MediaType::Bibtex{"Loading bibliography…".into()}else{"Loading figure…".into()}});
                    self.seen.borrow_mut().remove(&asset.id);
                }
            }
            drop(old); drop(views);
            *self.desired.borrow_mut() = desired; self.invalidated.set(true); self.changed.set(true);
        }
        if self.busy.replace(true) { return; }
        if assets.is_empty() { self.busy.set(false); return; }
        let previous = self.seen.borrow().clone();
        let mut sizes: BTreeMap<_,_> = self.views.borrow().iter().map(|(id,view)| (id.clone(),view.image.as_ref().map_or(0,|image| image.png.len()))).collect();
        let force = self.invalidated.replace(false); let generation = self.generation.get();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let result = gio::spawn_blocking(move || {
                let mut updates = Vec::new();
                let mut budget: usize = sizes.values().sum();
                for asset in assets {
                    let path = figures::resolve(&asset,directory.as_deref());
                    let stamp = path.as_ref().map_err(Clone::clone).and_then(|path| if asset.media_type.is_video(){lectern::video::stamp(path)}else{figures::stamp(path)});
                    let seen = Seen {asset:asset.clone(),path:path.clone(),stamp:stamp.clone()};
                    if !force && previous.get(&asset.id) == Some(&seen) { continue; }
                    budget = budget.saturating_sub(sizes.remove(&asset.id).unwrap_or(0));
                    if asset.media_type==lectern::model::MediaType::Bibtex {
                        let result=stamp.and_then(|_|path.and_then(|p|lectern::citations::load(&p)));
                        let view=match result {Ok(entries)=>View{bibliography:Some(entries),image:None,message:String::new()},Err(e)=>View{bibliography:None,image:None,message:format!("Bibliography: {e}")}};
                        updates.push((asset.id,seen,view));continue;
                    }
                    if asset.media_type==lectern::model::MediaType::Html {let message=stamp.and_then(|_|path.and_then(|p|lectern::interactive::load(&p))).err().unwrap_or_default();updates.push((asset.id,seen,View{bibliography:None,image:None,message}));continue;}
                    let loaded = stamp.and_then(|_| path.and_then(|path| if asset.media_type.is_video(){lectern::video::load(&path,asset.media_type)}else{figures::load(&path,asset.media_type)}));
                    let view = match loaded {
                        Ok(image) if budget + image.png.len() <= figures::MAX_CACHE_BYTES => {
                            budget += image.png.len(); View {bibliography:None, image:Some(image),message:String::new() }
                        }
                        Ok(_) => View {bibliography:None, image:None,message:"Figure preview cache is full (128 MiB).".into() },
                        Err(message) => View {bibliography:None,image:None,message},
                    };
                    updates.push((asset.id,seen,view));
                }
                updates
            }).await;
            let Some(this) = weak.upgrade() else { return; };
            this.busy.set(false);
            if this.generation.get() != generation { this.invalidated.set(true); return; }
            match result {
                Ok(updates) => {
                    let mut views = this.views.borrow_mut();
                    for (id,seen,mut view) in updates {
                        if view.bibliography.is_none()&&seen.asset.media_type==lectern::model::MediaType::Bibtex {view.bibliography=views.get(&id).and_then(|v|v.bibliography.clone());}
                        this.seen.borrow_mut().insert(id.clone(),seen);
                        let differs = views.get(&id).is_none_or(|old| old.message != view.message || old.bibliography!=view.bibliography
                            || old.image.as_ref().map(|image| &image.revision) != view.image.as_ref().map(|image| &image.revision));
                        if differs { views.insert(id,view); this.changed.set(true); }
                    }
                }
                Err(error) => { eprintln!("Figure loading task stopped: {error:?}"); this.invalidated.set(true); }
            }
        });
    }
}
