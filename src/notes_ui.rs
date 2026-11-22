//! Plain private notes are document metadata, never rendered slide content.
use adw::{gtk,prelude::*};
use lectern::model::{Deck,Operation};
pub async fn edit(window:&adw::ApplicationWindow,deck:&Deck,index:usize)->Option<Operation>{
    let slide=deck.slides.get(index)?;
    let dialog=adw::AlertDialog::new(Some(&format!("Presenter notes · Slide {}",index+1)),Some("Private notes for this slide. Apply updates the presentation; Save keeps them on disk. Notes never appear in HTML or PDF exports."));
    let fields=gtk::Box::new(gtk::Orientation::Vertical,8);let source=gtk::TextView::new();source.set_wrap_mode(gtk::WrapMode::WordChar);source.buffer().set_text(&slide.notes);source.set_left_margin(12);source.set_right_margin(12);source.set_top_margin(12);source.set_bottom_margin(12);
    let scroll=gtk::ScrolledWindow::builder().min_content_width(520).min_content_height(300).max_content_height(480).has_frame(true).child(&source).build();fields.append(&scroll);
    let hint=gtk::Label::new(Some("Plain text · up to 32 KiB per slide · one undo step on Apply"));hint.set_wrap(true);fields.append(&hint);let error=gtk::Label::new(None);error.set_wrap(true);error.add_css_class("error");fields.append(&error);
    dialog.set_extra_child(Some(&fields));dialog.add_responses(&[("cancel","Cancel"),("apply","Apply")]);dialog.set_default_response(Some("cancel"));dialog.set_close_response("cancel");
    let other:usize=deck.slides.iter().map(|s|s.notes.len()).sum::<usize>()-slide.notes.len();
    let weak=dialog.downgrade();let message=error.clone();source.buffer().connect_changed(move |b|{
        let text=b.text(&b.start_iter(),&b.end_iter(),true);let error=if text.len()>lectern::model::MAX_SLIDE_NOTES_BYTES{Some("Presenter notes exceed 32 KiB for this slide.")}else if text.len()+other>lectern::model::MAX_NOTES_BYTES{Some("Presenter notes exceed 1 MiB across this presentation.")}else if text.contains('\0'){Some("Notes cannot contain null characters.")}else{None};
        message.set_label(error.unwrap_or(""));if let Some(dialog)=weak.upgrade(){dialog.set_response_enabled("apply",error.is_none());}
    });
    if dialog.choose_future(Some(window)).await!="apply"{return None;}
    let b=source.buffer();let notes=b.text(&b.start_iter(),&b.end_iter(),true).to_string();Some(Operation::SetSlideNotes{slide_id:slide.id.clone(),notes})
}
