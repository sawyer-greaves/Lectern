//! A little more chooser height, retaining GTK's normal width and controls.
use adw::{glib, gtk, prelude::*};
use std::{cell::RefCell, rc::Rc};
#[allow(deprecated)]
fn fit_editor(chooser: &gtk::ColorChooserDialog) {
    chooser.set_resizable(true);
    let height = chooser
        .surface()
        .and_then(|s| gtk::prelude::WidgetExt::display(chooser).monitor_at_surface(&s))
        .map_or(460, |m| 460.min((m.geometry().height() - 80).max(320)));
    chooser.set_size_request(-1, height);
    chooser.set_default_size(
        if chooser.width() > 0 {
            chooser.width()
        } else {
            -1
        },
        height,
    );
}
#[allow(deprecated)]
pub fn install(app: &adw::Application) {
    let windows = gtk::Window::toplevels();
    let application = app.downgrade();
    let handled = Rc::new(RefCell::new(Vec::<glib::WeakRef<gtk::Window>>::new()));
    windows.connect_items_changed(move |model, _, _, _| {
        let (model, application, handled) = (model.clone(), application.clone(), handled.clone());
        glib::idle_add_local_once(move || {
            let Some(_app) = application.upgrade() else {
                return;
            };
            handled.borrow_mut().retain(|w| w.upgrade().is_some());
            for i in 0..model.n_items() {
                let Some(window) = model.item(i).and_then(|w| w.downcast::<gtk::Window>().ok())
                else {
                    continue;
                };
                let Ok(chooser) = window.clone().downcast::<gtk::ColorChooserDialog>() else {
                    continue;
                };
                // This model is process-local; GTK sometimes omits the transient parent.
                if handled
                    .borrow()
                    .iter()
                    .any(|w| w.upgrade().as_ref() == Some(&window))
                {
                    continue;
                }
                handled.borrow_mut().push(window.downgrade());
                fit_editor(&chooser);
                let weak = chooser.downgrade();
                glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
                    if let Some(c) = weak.upgrade() {
                        fit_editor(&c);
                    }
                });
                chooser.connect_show_editor_notify(|c| {
                    let weak = c.downgrade();
                    glib::idle_add_local_once(move || {
                        if let Some(c) = weak.upgrade() {
                            fit_editor(&c);
                        }
                    });
                });
            }
        });
    });
}
