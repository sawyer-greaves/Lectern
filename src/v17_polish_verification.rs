//! Generated-only navigation viewport and design chooser regressions.
use crate::{
    presenter_verification::{collect, js},
    project_ui::ProjectWindow,
    v15_verification::wait,
};
use adw::{glib, gtk, prelude::*};
use lectern::customization::{self, Imported};
use std::{rc::Rc, time::Duration};
async fn frame() {
    glib::timeout_future(Duration::from_millis(250)).await;
}
fn visible(c: &ProjectWindow) -> Result<(), String> {
    let list = c.workspace.borrow().slides.clone();
    let row = list.selected_row().ok_or("Selection missing")?;
    let viewport = list
        .ancestor(gtk::Viewport::static_type())
        .ok_or("Thumbnail viewport missing")?;
    let bounds = row
        .compute_bounds(&viewport)
        .ok_or("Thumbnail bounds missing")?;
    if bounds.y() < -1. || bounds.y() + bounds.height() > viewport.height() as f32 + 1. {
        return Err(format!(
            "Selected thumbnail {} is clipped at {}..{} / {}",
            row.index() + 1,
            bounds.y(),
            bounds.y() + bounds.height(),
            viewport.height()
        ));
    }
    Ok(())
}
fn find<T: IsA<gtk::Widget> + glib::object::ObjectType>(dialog: &adw::Dialog) -> Vec<T> {
    let mut v = vec![];
    collect(dialog.upcast_ref(), &mut v);
    v
}
pub async fn run(c: &Rc<ProjectWindow>) -> Result<(), String> {
    eprintln!("1.7 POLISH: waiting for fixture");
    wait(c).await?;
    eprintln!("1.7 POLISH: fixture ready");
    let original = c.deck_snapshot();
    let list = c.workspace.borrow().slides.clone();
    let controllers = c.window.observe_controllers();
    let keys = (0..controllers.n_items())
        .find_map(|i| {
            controllers
                .item(i)
                .and_then(|o| o.downcast::<gtk::EventControllerKey>().ok())
                .filter(|k| k.name().as_deref() == Some("lectern-editor-navigation"))
        })
        .ok_or("Navigation controller missing")?;
    if std::env::var_os("LECTERN_VERIFY_1_7_CHOOSERS_ONLY").is_none() {
        for (width, height, panel) in [(1050, 650, 205), (1280, 850, 300)] {
            c.window.set_default_size(width, height);
            c.workspace.borrow().root.set_position(panel);
            frame().await;
            let focus = c.workspace.borrow().inspector.palette.clone();
            focus.grab_focus();
            for key in [gtk::gdk::Key::Home]
                .into_iter()
                .chain(std::iter::repeat_n(
                    gtk::gdk::Key::Down,
                    original.slides.len() - 1,
                ))
                .chain(std::iter::repeat_n(
                    gtk::gdk::Key::Up,
                    original.slides.len() - 1,
                ))
                .chain([gtk::gdk::Key::End, gtk::gdk::Key::Home])
            {
                if !keys.emit_by_name::<bool>(
                    "key-pressed",
                    &[&key, &0u32, &gtk::gdk::ModifierType::empty()],
                ) {
                    return Err("Navigation key not handled".into());
                }
                wait(c).await?;
                visible(c)?;
                if gtk::prelude::RootExt::focus(&c.window).as_ref() != Some(focus.upcast_ref()) {
                    return Err("Navigation stole focus".into());
                }
            }
            // Exercise canvas key messages as well as the GTK capture handler.
            crate::navigation::select_index(&list, original.slides.len() - 2);
            wait(c).await?;
            let view = c.workspace.borrow().stage.view.clone();
            js(&view,"document.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true}));return true;").await?;
            wait(c).await?;
            if c.workspace.borrow().stage.index() != original.slides.len() - 1 {
                return Err("Canvas next key did not change slide".into());
            }
            visible(c)?;
        }
        eprintln!("1.7 THUMBNAIL KEYBOARD VIEWPORT / FOCUS PASSED");
    }
    for palette in [true, false] {
        let button = if palette {
            c.workspace.borrow().inspector.palette.clone()
        } else {
            c.workspace.borrow().inspector.template.clone()
        };
        button.emit_clicked();
        let heading = if palette {
            "Theme"
        } else {
            "Template & branding"
        };
        let mut found = None;
        for _ in 0..100 {
            if let Some(d) = c.window.visible_dialog().filter(|d| {
                d.downcast_ref::<adw::AlertDialog>()
                    .is_some_and(|a| a.heading().as_deref() == Some(heading))
            }) {
                found = Some(d);
                break;
            }
            frame().await;
        }
        let dialog = found.ok_or("Design settings missing")?;
        let choice = find::<gtk::DropDown>(&dialog)
            .into_iter()
            .next()
            .ok_or("Chooser missing")?;
        let model = choice.model().ok_or("Choices missing")?;
        let custom = if palette {
            "Custom theme"
        } else {
            "Custom template"
        };
        let boundary = if palette {
            customization::bundled_designs().palettes.len() + 2
        } else {
            customization::bundled_designs().templates.len() + 2
        };
        if model.n_items() as usize != boundary + 1 {
            return Err("A separator became a choice or a design disappeared".into());
        }
        for i in 0..model.n_items() {
            let name = model
                .item(i)
                .and_then(|v| v.downcast::<gtk::StringObject>().ok())
                .ok_or("Choice label missing")?
                .string();
            if (name == custom) != (i as usize == boundary) {
                return Err("Custom design is not after built-ins".into());
            }
            choice.set_selected(i);
            let delete = find::<gtk::Button>(&dialog)
                .into_iter()
                .find(|b| b.label().as_deref() == Some("Delete"))
                .ok_or("Delete missing")?;
            if delete.is_sensitive() != (i as usize == boundary) {
                return Err("Delete protection changed with ordering".into());
            }
        }
        let mut toggles = vec![];
        collect::<gtk::ToggleButton>(choice.upcast_ref(), &mut toggles);
        let toggle = toggles.first().ok_or("Drop-down toggle missing")?;
        toggle.set_active(true);
        frame().await;
        let mut lines = vec![];
        collect::<gtk::Separator>(choice.upcast_ref(), &mut lines);
        if lines
            .iter()
            .filter(|l| l.widget_name() == "design-group-divider" && l.is_mapped())
            .count()
            != 1
        {
            return Err("Missing or repeated popup divider".into());
        }
        let line = lines
            .iter()
            .find(|l| l.widget_name() == "design-group-divider" && l.is_mapped())
            .unwrap();
        let popup = line
            .ancestor(gtk::Popover::static_type())
            .and_then(|w| w.downcast::<gtk::Popover>().ok())
            .ok_or("Choice popup missing")?;
        eprintln!(
            "1.7 POLISH: {} popup assertions passed",
            if palette { "theme" } else { "template" }
        );
        let content = line
            .ancestor(gtk::ListView::static_type())
            .ok_or("Choice list missing")?;
        let paintable = gtk::WidgetPaintable::new(Some(&content));
        let snapshot = gtk::Snapshot::new();
        #[allow(deprecated)]
        let background = popup
            .style_context()
            .lookup_color("popover_bg_color")
            .or_else(|| popup.style_context().lookup_color("window_bg_color"))
            .ok_or("Native popup background missing")?;
        snapshot.append_color(
            &background,
            &gtk::graphene::Rect::new(0., 0., content.width() as f32, content.height() as f32),
        );
        paintable.snapshot(&snapshot, content.width() as f64, content.height() as f64);
        let node = snapshot.to_node().ok_or("Popup has no rendered content")?;
        c.window
            .renderer()
            .ok_or("Popup renderer missing")?
            .render_texture(&node, None)
            .save_to_png(format!(
                ".cache/screenshots/v17-chooser-{}-{}.png",
                if palette { "theme" } else { "template" },
                std::env::var("LECTERN_VERIFY_APPEARANCE").unwrap_or_default()
            ))
            .map_err(|e| e.to_string())?;
        eprintln!("1.7 POLISH: popup list captured");
        popup.popdown();
        toggle.set_active(false);
        frame().await;
        c.window.present();
        frame().await;
        let alert = dialog
            .downcast_ref::<adw::AlertDialog>()
            .ok_or("Settings type changed")?;
        alert.emit_by_name::<()>("response", &[&"apply"]);
        dialog.close();
        wait(c).await?;
        eprintln!("1.7 POLISH: custom design applied");
        let state = c.deck_snapshot();
        let expected = if palette {
            "polish-theme"
        } else {
            "polish-template"
        };
        if (if palette {
            state.theme_id.as_str()
        } else {
            state.template.id.as_str()
        }) != expected
            || state.slides != original.slides
        {
            return Err("Apply targeted the wrong reordered design".into());
        }
        c.window.lookup_action("undo").unwrap().activate(None);
        wait(c).await?;
        if c.deck_snapshot() != original {
            return Err("Design selection undo differs".into());
        }
    }
    // A saved variant sharing a bundle ID remains a custom definition.
    let mut variant = customization::bundled_designs();
    variant.palettes[0].name = "Saved variation".into();
    let (all, _) = lectern::design_library::selection_catalog(&variant, &Default::default());
    let data = Rc::new(std::cell::RefCell::new(all));
    let choice = gtk::DropDown::new(None::<gtk::StringList>, None::<gtk::Expression>);
    crate::design_choices::refill(&choice, &data, true, &variant.palettes[0].id);
    let selected = choice.selected() as usize - 2;
    if Imported::Palette(data.borrow().palettes[selected].clone()).is_bundled() {
        return Err("Saved variation was treated as built-in".into());
    }
    if data.borrow().palettes[selected].name != "Saved variation" {
        return Err("Saved variant was replaced".into());
    }
    eprintln!("1.7 GROUPED CHOOSERS / APPLY / UNDO / PROTECTION PASSED");
    if c.deck_snapshot() != original {
        return Err("Navigation changed document".into());
    }
    Ok(())
}
