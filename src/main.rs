use adw::prelude::*;
use adw::{gio, gtk};
use std::{cell::Cell, rc::Rc};

use lectern::samples;
mod stage;
mod workspace;
mod verification;
mod navigation;
mod thumbnails;

// Development ID; choose the distribution ID before Flatpak packaging.
const APP_ID: &str = "org.example.Lectern.Devel";

fn main() -> adw::glib::ExitCode {
    let arguments: Vec<_> = std::env::args_os().collect();
    if arguments.get(1).is_some_and(|argument| argument == "--check-project") {
        if arguments.len() != 3 {
            eprintln!("Usage: lectern --check-project <project-folder-or-deck.json>");
            return adw::glib::ExitCode::FAILURE;
        }
        return match lectern::project::load(std::path::Path::new(&arguments[2])) {
            Ok(project) => {
                println!("Valid project: schema {}; {} slides; {} elements", project.deck.schema_version,
                    project.deck.slides.len(), project.deck.slides.iter().map(|slide| slide.elements.len()).sum::<usize>());
                adw::glib::ExitCode::SUCCESS
            }
            Err(error) => { eprintln!("{error}"); adw::glib::ExitCode::FAILURE }
        };
    }
    gio::resources_register_include!("lectern.gresource").expect("Register bundled UI and mathematics resources");
    let verify = std::env::var_os("LECTERN_VERIFY_RENDER").is_some();
    let failed = Rc::new(Cell::new(verify));
    let app = adw::Application::builder().application_id(APP_ID)
        .flags(if verify { gio::ApplicationFlags::NON_UNIQUE } else { gio::ApplicationFlags::FLAGS_NONE })
        .build();
    app.connect_startup(|_| {
        let css = gtk::CssProvider::new();
        css.load_from_resource("/org/lectern/app/ui.css");
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
    });
    let check_result = failed.clone();
    app.connect_activate(move |app| build_window(app, verify, check_result.clone()));
    let result = app.run();
    if failed.get() { adw::glib::ExitCode::FAILURE } else { result }
}

fn build_window(app: &adw::Application, verify: bool, failed: Rc<Cell<bool>>) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }

    let workspace = workspace::Workspace::new();
    let title = adw::WindowTitle::new("Lectern", "Sample presentation");
    let header = adw::HeaderBar::builder().title_widget(&title).build();
    let content = adw::ToolbarView::new();
    content.add_top_bar(&header);
    content.set_content(Some(&workspace.root));

    // Libadwaita's default style manager follows the system appearance.
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Lectern")
        .default_width(1280)
        .default_height(800)
        .width_request(940)
        .height_request(540)
        .content(&content)
        .build();
    window.present();
    navigation::install(&window, &workspace.slides, workspace.prepared.clone(), samples::SLIDES.len());
    if verify { verification::run(&window, workspace, failed); }
}
