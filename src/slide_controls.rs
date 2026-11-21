//! Local thumbnail gestures send stable slide IDs to the validated controller.
use std::{cell::{Cell, RefCell}, rc::Rc};
use adw::{gdk, gtk, prelude::*};

#[derive(Clone, Debug)]
pub enum Action { Move { id: String, boundary: usize }, Duplicate { id: String }, Delete { id: String } }
type Handler = Rc<RefCell<Option<Rc<dyn Fn(Action)>>>>;
#[derive(Clone)]
pub struct Controls { token: String, handler: Handler }
impl Controls {
    pub fn new(list: &gtk::ListBox) -> Self {
        let this = Self {token:lectern::model::new_id(),handler:Rc::new(RefCell::new(None))};
        let target = gtk::DropTarget::new(String::static_type(),gdk::DragAction::MOVE); target.set_preload(true);
        let hover = Rc::new(Cell::new(None::<f64>));
        let position = hover.clone();
        list.add_tick_callback(move |list,_| {
            if let Some(y) = position.get() {
                if let Some(scroll) = list.ancestor(gtk::ScrolledWindow::static_type()).and_then(|widget|widget.downcast::<gtk::ScrolledWindow>().ok()) {
                    let adjustment = scroll.vadjustment();
                    let delta = if y < 32.0 {-8.0} else if y > scroll.height() as f64 - 32.0 {8.0} else {0.0};
                    if delta != 0.0 { adjustment.set_value((adjustment.value()+delta).clamp(adjustment.lower(),(adjustment.upper()-adjustment.page_size()).max(adjustment.lower()))); }
                    if let Some(bounds) = list.compute_bounds(&scroll) { mark(list,y-bounds.y() as f64); }
                }
            }
            adw::glib::ControlFlow::Continue
        });
        let position = hover.clone(); let weak = list.downgrade();
        target.connect_leave(move |_| { position.set(None); if let Some(list) = weak.upgrade() { clear_marks(&list); } });
        let weak = list.downgrade(); let controls = this.clone(); let position=hover.clone();
        target.connect_motion(move |target,_,y| {
            let Some(list) = weak.upgrade() else { return gdk::DragAction::empty(); };
            clear_marks(&list);
            if target.value().and_then(|value|value.get::<String>().ok()).and_then(|value|controls.id(&value)).is_none() { return gdk::DragAction::empty(); }
            if let Some(scroll) = list.ancestor(gtk::ScrolledWindow::static_type()) {
                if let Some(bounds) = list.compute_bounds(&scroll) { position.set(Some(y+bounds.y() as f64)); }
            }
            mark(&list,y);
            gdk::DragAction::MOVE
        });
        let weak = list.downgrade(); let controls = this.clone(); let position=hover.clone();
        target.connect_drop(move |_,value,_,y| {
            position.set(None);
            let Some(list) = weak.upgrade() else { return false; }; clear_marks(&list);
            let Some(id) = value.get::<String>().ok().and_then(|value|controls.id(&value)) else {return false;};
            let boundary = if let Some(row) = list.row_at_y(y as i32) {
                row.index() as usize + usize::from(y >= row.allocation().y() as f64 + row.height() as f64 / 2.0)
            } else {
                let mut count=0; while list.row_at_index(count).is_some() {count+=1;} count as usize
            };
            controls.send(Action::Move {id,boundary}); true
        });
        list.add_controller(target); this
    }
    fn id(&self, value: &str) -> Option<String> { value.strip_prefix(&format!("{}:",self.token)).filter(|id|!id.is_empty()).map(str::to_owned) }
    fn send(&self, action: Action) { let handler=self.handler.borrow().clone(); if let Some(handler)=handler {handler(action);} }
    pub fn set_handler(&self, handler: impl Fn(Action) + 'static) { *self.handler.borrow_mut()=Some(Rc::new(handler)); }
    pub fn row(&self, row: &gtk::ListBoxRow, id: &str, count: usize) {
        let source = gtk::DragSource::new(); source.set_actions(gdk::DragAction::MOVE);
        let payload=format!("{}:{id}",self.token);
        source.connect_prepare(move |_,_,_|Some(gdk::ContentProvider::for_value(&payload.to_value())));
        let weak = row.downgrade();
        source.connect_drag_begin(move |source,_| { if let Some(row)=weak.upgrade() { source.set_icon(Some(&gtk::WidgetPaintable::new(Some(&row))),0,0); } });
        row.add_controller(source);
        let gesture=gtk::GestureClick::new(); gesture.set_button(3);
        let weak=row.downgrade(); let controls=self.clone(); let id=id.to_string();
        gesture.connect_pressed(move |gesture,_,x,y| {
            let Some(row)=weak.upgrade() else {return;};
            gesture.set_state(gtk::EventSequenceState::Claimed);
            let menu=gtk::Popover::new(); menu.set_parent(&row);
            menu.set_pointing_to(Some(&gdk::Rectangle::new(x as i32,y as i32,1,1)));
            let choices=gtk::Box::new(gtk::Orientation::Vertical,4);
            for (label,delete) in [("Duplicate slide",false),("Delete slide",true)] {
                let button=gtk::Button::with_label(label); button.add_css_class("flat");
                if delete {button.add_css_class("destructive-action");button.set_sensitive(count>1);}
                let weak_menu=menu.downgrade(); let controls=controls.clone(); let id=id.clone();
                button.connect_clicked(move |_| {
                    if let Some(menu)=weak_menu.upgrade() {menu.popdown();}
                    controls.send(if delete {Action::Delete {id:id.clone()}} else {Action::Duplicate {id:id.clone()}});
                }); choices.append(&button);
            }
            menu.set_child(Some(&choices)); menu.connect_closed(|menu| { if menu.parent().is_some() { menu.unparent(); } }); menu.popup();
        }); row.add_controller(gesture);
        // Popovers are transient children; release them before ListBoxRow disposal.
        row.connect_unrealize(|row| {
            let mut child=row.first_child();
            while let Some(widget)=child { child=widget.next_sibling(); if widget.is::<gtk::Popover>() {widget.unparent();} }
        });
    }
}
fn clear_marks(list: &gtk::ListBox) {
    let mut index=0;
    while let Some(row)=list.row_at_index(index) {row.remove_css_class("drop-before");row.remove_css_class("drop-after");index+=1;}
}

fn mark(list: &gtk::ListBox, y: f64) {
    clear_marks(list);
    if let Some(row) = list.row_at_y(y as i32) {
        row.add_css_class(if y < row.allocation().y() as f64 + row.height() as f64 / 2.0 {"drop-before"} else {"drop-after"});
    }
}
