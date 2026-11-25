//! Native paint selection. A role remains a role even when its hex matches a fixed color.
use adw::{gtk, prelude::*};
use std::{cell::Cell, rc::Rc};
#[derive(Clone)]
pub struct ColorControl {
    pub root: gtk::Box,
    pub entry: gtk::Entry,
    pub picker: gtk::ColorDialogButton,
    pub source: gtk::DropDown,
    pub status: gtk::Label,
    pub inherit: gtk::Button,
    // Some(true): explicit paint; Some(false): restore text-style inheritance.
    pub intent: Rc<Cell<Option<bool>>>,
    pub inherited: Rc<Cell<bool>>,
}
impl ColorControl {
    pub fn new(label: &str) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let title = gtk::Label::new(Some(label)); title.set_xalign(0.0); root.append(&title);
        let names = ["Paper", "Ink", "Muted", "Accent", "Divider", "Surface", "Surface border", "Code surface", "Code border", "Task border", "Task fill", "Task mark"];
        let mut options = vec!["Custom · fixed color".to_string()];
        options.extend(names.iter().map(|name|format!("Theme · {name}")));
        let source = gtk::DropDown::from_strings(&options.iter().map(String::as_str).collect::<Vec<_>>());
        source.set_tooltip_text(Some("Theme colors follow the selected presentation theme. Custom colors stay fixed."));
        root.append(&source);
        let dialog = gtk::ColorDialog::new(); dialog.set_with_alpha(false);
        let picker = gtk::ColorDialogButton::new(Some(dialog));
        picker.set_tooltip_text(Some("Choose a custom fixed color"));
        let entry = gtk::Entry::builder().hexpand(true).placeholder_text("#rrggbb or role:ink").build();
        entry.set_tooltip_text(Some("#rrggbb stays fixed; role:ink follows the theme"));
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6); row.append(&picker); row.append(&entry); root.append(&row);
        let status = gtk::Label::new(None); status.set_wrap(true); status.set_xalign(0.0); status.add_css_class("dim-label"); root.append(&status);
        let inherit = gtk::Button::with_label("Use text style color"); inherit.set_visible(false); root.append(&inherit);
        Self {root, entry, picker, source, status, inherit, intent:Rc::new(Cell::new(None)), inherited:Rc::new(Cell::new(false))}
    }
    pub fn connect(&self, syncing: Rc<Cell<bool>>, notify: Rc<dyn Fn()>, commit: Rc<dyn Fn()>) {
        let entry=self.entry.downgrade(); let picker=self.picker.downgrade(); let intent=self.intent.clone();
        let sync=syncing.clone(); let changed=notify.clone(); let apply=commit.clone();
        self.source.connect_selected_notify(move |source| {
            if sync.get() {return;}
            let (Some(entry),Some(picker))=(entry.upgrade(),picker.upgrade()) else {return;};
            let index=source.selected() as usize;
            if index==13 {intent.set(Some(false)); changed(); apply(); return;}
            intent.set(Some(true));
            if let Some(role)=index.checked_sub(1).and_then(|i|lectern::customization::ROLES.get(i)) {
                entry.set_text(&format!("role:{role}"));
            } else {entry.set_text(&hex(&picker.rgba()));}
            changed(); apply();
        });
        let entry=self.entry.downgrade(); let intent=self.intent.clone(); let sync=syncing.clone(); let apply=commit.clone();
        self.picker.connect_rgba_notify(move |picker| {
            if sync.get() {return;}
            if let Some(entry)=entry.upgrade(){intent.set(Some(true)); entry.set_text(&hex(&picker.rgba())); apply();}
        });
        let intent=self.intent.clone(); let sync=syncing.clone(); let changed=notify.clone(); let picker=self.picker.downgrade();
        self.entry.connect_changed(move |entry| {
            if sync.get() {return;}
            intent.set(Some(true)); changed();
            if !lectern::model::valid_color(&entry.text()){return;}
            if let (Some(picker),Ok(rgba))=(picker.upgrade(),gtk::gdk::RGBA::parse(entry.text())) {
                let old=sync.replace(true);picker.set_rgba(&rgba);sync.set(old);
            }
        });
        let intent=self.intent.clone(); let sync=syncing.clone(); let changed=notify.clone(); let apply=commit.clone();
        self.inherit.connect_clicked(move |_| {if !sync.get(){intent.set(Some(false)); changed(); apply();}});
        // Follow the established Enter/focus-loss commit rules for typed paint.
        let focus = gtk::EventControllerFocus::new(); let apply = commit.clone(); focus.connect_leave(move |_|apply()); self.entry.add_controller(focus);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, _| {
            if [gtk::gdk::Key::Return, gtk::gdk::Key::KP_Enter].contains(&key) {commit(); return adw::glib::Propagation::Stop;}
            adw::glib::Propagation::Proceed
        }); self.entry.add_controller(keys);
    }
    /// Keep role/fixed-color chrome current in an unapplied native design draft.
    pub fn connect_draft(&self,syncing:Rc<Cell<bool>>,deck:&lectern::model::Deck){
        let (entry,source,picker,status)=(self.entry.downgrade(),self.source.downgrade(),self.picker.downgrade(),self.status.downgrade());
        let base=deck.clone();let lock=syncing.clone();
        let notify=Rc::new(move||{if lock.get(){return;}let(Some(entry),Some(source),Some(picker),Some(status))=(entry.upgrade(),source.upgrade(),picker.upgrade(),status.upgrade())else{return;};
            let value=entry.text();let role=value.strip_prefix("role:");lock.set(true);
            source.set_selected(role.and_then(|r|lectern::customization::ROLES.iter().position(|v|*v==r)).map_or(0,|i|i as u32+1));
            if let Ok(rgba)=gtk::gdk::RGBA::parse(lectern::customization::paint(&base,&value)){picker.set_rgba(&rgba);}
            status.set_text(&role.map_or_else(||"Fixed custom color".to_string(),|r|format!("Follows theme · {}",r.replace('_'," "))));lock.set(false);
        });self.connect(syncing,notify,Rc::new(||{}));
    }
    pub fn sync(&self, deck: &lectern::model::Deck, inherited: bool, has_preset: bool) {
        self.inherited.set(inherited);
        let value = self.entry.text();
        let role = value.strip_prefix("role:");
        let model=self.source.model().unwrap().downcast::<gtk::StringList>().unwrap();
        if has_preset && model.n_items()==13 {model.append("Text style · inherited");}
        if !has_preset && model.n_items()==14 {model.remove(13);}
        self.source.set_selected(if inherited {13} else {role.and_then(|r|lectern::customization::ROLES.iter().position(|v|*v==r)).map_or(0,|i|i as u32+1)});
        let resolved = role.map_or(value.as_str(), |r|lectern::customization::color(deck,r));
        if let Ok(rgba) = gtk::gdk::RGBA::parse(resolved) {self.picker.set_rgba(&rgba);}
        self.status.set_text(&if inherited {"Inherited from theme text style".into()} else if let Some(role)=role {format!("Follows theme · {} ({resolved})",role.replace('_'," "))} else {"Fixed custom color".into()});
        self.inherit.set_visible(has_preset); self.inherit.set_sensitive(!inherited);
        self.intent.set(None);
    }
}
fn hex(rgba: &gtk::gdk::RGBA) -> String {
    format!("#{:02x}{:02x}{:02x}",(rgba.red()*255.0).round() as u8,(rgba.green()*255.0).round() as u8,(rgba.blue()*255.0).round() as u8)
}
