use adw::{gio,gtk,prelude::*};
pub async fn show(window:&adw::ApplicationWindow)->bool{
    let dialog=adw::AlertDialog::new(Some("Help & examples"),Some("Read the offline guide, save starter files for yourself or an AI, or explore an editable demo."));
    let content=gtk::Box::new(gtk::Orientation::Vertical,10);
    let guide=gtk::TextView::new();guide.set_editable(false);guide.set_cursor_visible(false);guide.set_wrap_mode(gtk::WrapMode::WordChar);let (display,headings)=lectern::help::display_guide();guide.buffer().set_text(&display);
    let tag=gtk::TextTag::builder().name("heading").weight(700).size_points(15.0).build();guide.buffer().tag_table().add(&tag);
    for(start,end)in headings{guide.buffer().apply_tag(&tag,&guide.buffer().iter_at_offset(start),&guide.buffer().iter_at_offset(end));}guide.set_left_margin(12);guide.set_right_margin(12);guide.set_top_margin(12);guide.set_bottom_margin(12);
    let scroll=gtk::ScrolledWindow::builder().min_content_width(560).min_content_height(350).max_content_height(500).has_frame(true).child(&guide).build();content.append(&scroll);
    let save=gtk::Button::with_label("Save authoring kit…");save.set_tooltip_text(Some("Save the guide, theme starter and template starter into a new folder"));content.append(&save);
    let status=gtk::Label::new(None);status.set_wrap(true);status.set_selectable(true);status.set_max_width_chars(65);content.append(&status);
    let parent=window.clone();save.connect_clicked(move |button|{
        let(window,status,button)=(parent.clone(),status.clone(),button.clone());button.set_sensitive(false);
        adw::glib::spawn_future_local(async move{
            let picker=gtk::FileDialog::builder().title("Choose where to save the authoring kit").accept_label("Save Kit Here").modal(true).build();
            match picker.select_folder_future(Some(&window)).await{
                Ok(file)=>{let result=match file.path(){Some(path)=>gio::spawn_blocking(move||lectern::help::save_kit(&path)).await.unwrap_or_else(|_|Err("Saving stopped.".into())),None=>Err("Choose a local folder.".into())};match result{Ok(path)=>status.set_label(&format!("Authoring kit saved to {}",path.display())),Err(e)=>status.set_label(&e)}},
                Err(e) if e.matches(gtk::DialogError::Dismissed)||e.matches(gtk::DialogError::Cancelled)=>(),Err(e)=>status.set_label(&e.to_string())
            }button.set_sensitive(true);
        });
    });
    dialog.set_extra_child(Some(&content));dialog.add_responses(&[("close","Close"),("demo","Open demo presentation")]);dialog.set_close_response("close");dialog.set_default_response(Some("close"));dialog.choose_future(Some(window)).await=="demo"
}
