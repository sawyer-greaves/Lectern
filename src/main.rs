use adw::prelude::*;
use adw::{gio, gtk};
use std::{cell::{Cell, RefCell}, rc::Rc};

mod stage;
mod startup_ui;
mod polish_verification;
mod notes_ui;
mod appearances_ui;
mod about_ui;
mod interactive_ui;
mod interactive_verification;
mod presenter_ui;
mod presenter_verification;
mod help_ui;
mod help_verification;
mod export_ui;
mod pptx_ui;
mod export_verification;
mod inspector;
mod color_control;
mod color_dialogs;
mod citations_ui;
mod v11_verification;
mod v12_verification;
mod v13_verification;
mod v14_verification;
mod v15_verification;
mod v15_refinements_verification;
mod v16_verification;
mod v17_verification;
mod v18_verification;
mod bundles_verification;
mod v17_polish_verification;
mod template_ui;
mod design_editor_ui;
mod design_manager_ui;
mod design_choices;
mod project_ui;
mod workspace;
mod slide_controls;
mod verification;
mod video_verification;
mod navigation;
mod thumbnails;
mod figure_links;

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
    // The verified native WebKit/GStreamer combination advances playback but
    // paints transparent frames through its GL video sink. Use the normal
    // video sink while retaining stage acceleration and explicit user overrides.
    // SAFETY: startup is still single-threaded, before GTK/WebKit initialization.
    if std::env::var_os("WEBKIT_GST_DISABLE_GL_SINK").is_none() {
        unsafe { std::env::set_var("WEBKIT_GST_DISABLE_GL_SINK", "1"); }
    }
    gio::resources_register_include!("lectern.gresource").expect("Register bundled UI and mathematics resources");
    let verify = std::env::var_os("LECTERN_VERIFY_RENDER").is_some();
    let failed = Rc::new(Cell::new(verify));
    let app = adw::Application::builder().application_id(APP_ID)
        .flags(if verify { gio::ApplicationFlags::NON_UNIQUE | gio::ApplicationFlags::HANDLES_OPEN } else { gio::ApplicationFlags::HANDLES_OPEN })
        .build();
    app.connect_startup(move |app| {
        color_dialogs::install(app);
        if verify {
            match std::env::var("LECTERN_VERIFY_APPEARANCE").as_deref() {
                Ok("dark") => adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark),
                Ok("light") => adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceLight),
                _ => (),
            }
        }
        let css = gtk::CssProvider::new();
        css.load_from_resource("/org/lectern/app/ui.css");
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
    });
    let active: Rc<RefCell<Option<Rc<project_ui::ProjectWindow>>>> = Rc::new(RefCell::new(None));
    let session = active.clone();
    let check_result = failed.clone();
    let opening_file=Rc::new(Cell::new(false));let opening_activate=opening_file.clone();
    app.connect_activate(move |app| {
        if let Some(controller) = session.borrow().as_ref() { controller.window.present(); return; }
        let initial = std::env::var_os("LECTERN_VERIFY_PROJECT").map(|path|
            lectern::project::load(std::path::Path::new(&path)).expect("Load verification project")).or_else(||std::env::var_os("LECTERN_VERIFY_1_8").map(|_|v18_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_BUNDLES").map(|_|bundles_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_1_7").map(|_|v17_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_1_5_REFINEMENTS").map(|_|v15_refinements_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_1_5").map(|_|v15_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_1_4").map(|_|v14_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_PRESENTER").map(|_|presenter_verification::fixture())).or_else(||std::env::var_os("LECTERN_VERIFY_CUSTOMIZATION").map(|_|template_ui::customization_fixture()));
        let controller = project_ui::ProjectWindow::new(app, initial);
        if !verify||std::env::var_os("LECTERN_VERIFY_FIRST_LAUNCH").is_some(){
            let root=if verify{std::path::PathBuf::from(std::env::var_os("LECTERN_VERIFY_STARTUP_ROOT").expect("Use an isolated first-launch test profile"))}else{lectern::design_library::path().parent().unwrap().to_path_buf()};
            controller.initialize_startup(root,opening_activate.get());
        }
        if verify {
            if std::env::var_os("LECTERN_VERIFY_1_8").is_some(){v18_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_BUNDLES").is_some(){bundles_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_7").is_some(){v17_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_6").is_some(){v16_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_FIRST_LAUNCH").is_some(){v15_refinements_verification::first_launch(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_5_REFINEMENTS").is_some(){v15_refinements_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_5").is_some(){v15_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_4").is_some(){v14_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_3").is_some(){v13_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_2").is_some(){v12_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_1_1").is_some(){v11_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_STARTUP").is_some(){verification::run_startup(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_FINAL_POLISH").is_some(){polish_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_HTML").is_some(){interactive_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_PRESENTER").is_some(){presenter_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_HELP").is_some(){help_verification::run(&controller,check_result.clone());}
            else if std::env::var_os("LECTERN_VERIFY_EXPORT").is_some() { export_verification::run(&controller,check_result.clone()); }
            else if std::env::var_os("LECTERN_VERIFY_VIDEO").is_some() { video_verification::run(&controller,check_result.clone()); }
            else if std::env::var_os("LECTERN_VERIFY_TEMPLATES").is_some() || std::env::var_os("LECTERN_VERIFY_CUSTOMIZATION").is_some() {
                template_ui::verify(&controller, check_result.clone());
            } else if std::env::var_os("LECTERN_VERIFY_FIGURES").is_some() || std::env::var_os("LECTERN_VERIFY_FIGURES_REOPEN").is_some() {
                verification::run_figures(&controller, check_result.clone());
            } else if std::env::var_os("LECTERN_VERIFY_MANY").is_some() {
                verification::run_many(&controller, check_result.clone());
            } else if std::env::var_os("LECTERN_VERIFY_EDITOR").is_some() {
                verification::run_editor(&controller, check_result.clone());
            } else if std::env::var_os("LECTERN_VERIFY_SWITCHES").is_some() {
                verification::run_switches(&controller, check_result.clone());
            } else {
                verification::run(&controller.window, controller.workspace.borrow().clone(), check_result.clone());
            }
        }
        *session.borrow_mut() = Some(controller);
    });
    let session = active.clone();
    app.connect_open(move |app, files, _| {
        opening_file.set(true);app.activate();opening_file.set(false);
        if let Some(controller) = session.borrow().as_ref() {
            if let Some(path) = files.first().and_then(|file| file.path()) { controller.open_path(path); }
        }
    });
    let result = app.run();
    active.borrow_mut().take();
    if failed.get() { adw::glib::ExitCode::FAILURE } else { result }
}
