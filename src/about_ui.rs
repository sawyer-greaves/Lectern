//! Local app information; opening this dialog never contacts the repository.
use adw::prelude::*;
use adw::gtk;

pub const REPOSITORY:&str="https://github.com/sawyer-greaves/Lectern";
pub fn show(window:&adw::ApplicationWindow){
    let dialog=adw::AlertDialog::new(Some("About Lectern"),Some("An offline presentation editor for research and teaching, with visual slide editing, mathematics, linked media and private presenter notes.\n\nLectern’s application code and documentation are 100% AI-generated, with human direction and testing. It uses third-party open-source libraries."));
    let content=gtk::Box::new(gtk::Orientation::Vertical,8);
    let icon=gtk::Image::from_resource("/org/lectern/app/icons/candidates/podium-contrasting-edge.svg");icon.set_pixel_size(80);icon.set_halign(gtk::Align::Center);content.append(&icon);
    let version=gtk::Label::new(Some(&format!("Version {}",env!("CARGO_PKG_VERSION"))));version.add_css_class("dim-label");content.append(&version);
    content.append(&gtk::LinkButton::with_label(REPOSITORY,"GitHub repository"));
    dialog.set_extra_child(Some(&content));dialog.add_response("close","Close");dialog.set_default_response(Some("close"));dialog.set_close_response("close");
    dialog.present(Some(window));
}
