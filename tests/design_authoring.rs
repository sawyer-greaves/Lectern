use lectern::{
    customization::*, design_authoring as author, design_library as library, editor::History,
    model::*, project, render,
};
fn dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("lectern-design-authoring-{}", new_id()));
    std::fs::create_dir(&d).unwrap();
    d
}
#[test]
fn every_builtin_can_be_edited_without_modifying_its_source() {
    let builtins = bundled_designs();
    let mut d = Deck::blank();
    d.designs = builtins.clone();
    for id in THEMES
        .iter()
        .map(|(id, _)| id.to_string())
        .chain(builtins.palettes.iter().map(|p| p.id.clone()))
    {
        d.theme_id = id;
        let copy = author::theme(&d);
        copy.validate().unwrap();
        assert_ne!(copy.id, d.theme_id);
        for role in ROLES {
            assert_eq!(copy.colors[role], color(&d, role));
        }
        for k in [
            TextKind::Title,
            TextKind::Heading,
            TextKind::Body,
            TextKind::Caption,
        ] {
            assert_eq!(copy.text_styles[k.key()], text_preset(&d, k));
        }
    }
    for id in ["blank".to_string(), "academic".into()]
        .into_iter()
        .chain(builtins.templates.iter().map(|t| t.id.clone()))
    {
        d.template.id = id;
        let t = author::template(&d);
        t.validate().unwrap();
        assert_ne!(t.id, d.template.id);
        if d.template.id == "blank" {
            assert!(t.placements.unwrap().is_empty());
        } else {
            assert_eq!(t.placements.unwrap().len(), 7);
        }
    }
    assert_eq!(d.designs, builtins);
}
#[test]
fn visual_layout_rejects_unknown_duplicate_and_invalid_components_atomically() {
    let mut d = Deck::blank();
    d.template.id = "academic".into();
    let t = author::template(&d);
    let bytes = serde_json::to_vec(&t).unwrap();
    assert_eq!(decode(&bytes).unwrap(), Imported::Template(t.clone()));
    let mut bad = t.clone();
    let first = bad.placements.as_ref().unwrap()[0].clone();
    bad.placements.as_mut().unwrap().push(first);
    assert!(bad.validate().is_err());
    for r in [
        Rect {
            x: f64::NAN,
            y: 0.0,
            width: 0.1,
            height: 0.1,
        },
        Rect {
            x: 0.95,
            y: 0.0,
            width: 0.1,
            height: 0.1,
        },
        Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.1,
        },
    ] {
        let mut bad = t.clone();
        bad.placements.as_mut().unwrap()[0].rect = r;
        assert!(bad.validate().is_err());
    }
    let mut v = serde_json::to_value(&t).unwrap();
    v["placements"][0]["kind"] = "custom_html".into();
    assert!(decode(&serde_json::to_vec(&v).unwrap()).is_err());
    v["placements"][0]["kind"] = "logo".into();
    v["placements"][0]["script"] = "evil()".into();
    assert!(decode(&serde_json::to_vec(&v).unwrap()).is_err());
    let mut bad = t.clone();
    bad.version = 1;
    assert!(bad.validate().is_err());
    bad = t;
    bad.new_object_defaults.text.width = 0.99;
    assert!(bad.validate().is_err());
}
#[test]
fn visual_rendering_is_derived_theme_aware_and_all_off_is_valid() {
    let mut d = Deck::blank();
    d.template.id = "academic".into();
    let t = author::template(&d);
    d.template.id = t.id.clone();
    d.template.institution = "A <university>".into();
    d.template.department = "Physics".into();
    d.designs.templates.push(t);
    d.sections = vec![Section {
        id: new_id(),
        title: "Introduction".into(),
    }];
    d.slides[0].section_id = Some(d.sections[0].id.clone());
    d.theme_id = "lectern-dark".into();
    let html = render::document(&d, 0).unwrap();
    for name in [
        "Institution",
        "Department",
        "Roadmap",
        "Section indicator",
        "Slide number",
        "Divider",
        "Logo",
    ] {
        assert!(html.contains(&format!("data-component=\"{name}\"")));
    }
    assert!(html.contains("A &lt;university&gt;"));
    assert!(html.contains("01 / 01"));
    assert!(html.contains("aria-current=\"step\""));
    assert!(html.contains(color(&d, "accent")));
    assert!(!html.contains("class=\"slide-header\""));
    d.sections[0].title = "Changed".into();
    assert!(render::document(&d, 0).unwrap().contains("Changed"));
    d.designs.templates[0].placements = Some(vec![]);
    d.validate().unwrap();
    let html = render::document(&d, 0).unwrap();
    assert!(!html.contains("data-component="));
    assert!(!html.contains("class=\"slide-header\""));
}
#[test]
fn apply_is_one_history_step_and_portable_export_retains_designs_without_moving_content() {
    let mut d = lectern::samples::deck();
    let before = d.clone();
    let p = author::theme(&d);
    let mut t = author::template(&d);
    t.placements = Some(vec![author::component(ComponentKind::Department)]);
    t.new_object_defaults.text.width = 0.4;
    let mut designs = d.designs.clone();
    designs.import(Imported::Palette(p.clone())).unwrap();
    designs.import(Imported::Template(t.clone())).unwrap();
    let mut history = History::default();
    history
        .apply(
            &mut d,
            Operation::SetDesigns {
                designs,
                theme_id: p.id.clone(),
                template_id: t.id.clone(),
            },
        )
        .unwrap();
    assert_eq!(d.slides, before.slides);
    assert_eq!(d.default_font, before.default_font);
    assert_eq!(new_element(&d, false).rect.width, 512.0);
    let after = d.clone();
    assert!(history.undo(&mut d));
    assert_eq!(d, before);
    assert!(history.redo(&mut d));
    assert_eq!(d, after);
    let root = dir();
    project::save(&root, &d, None).unwrap();
    assert_eq!(project::load(&root).unwrap().deck, d);
    // A source-free deck verifies both HTML/PDF rendering pipelines without linked media.
    let mut exported = Deck::blank();
    exported.default_font = "DejaVu Sans".into();
    exported.default_code_font = "DejaVu Sans Mono".into();
    exported.designs = d.designs.clone();
    exported.theme_id = p.id;
    exported.template.id = t.id;
    exported.template.department = "Derived department".into();
    exported.slides[0].notes = "PRIVATE DESIGN NOTES".into();
    let frozen = lectern::export::Snapshot::freeze(&exported, None).unwrap();
    for pdf in [false, true] {
        let html = frozen.html(pdf).unwrap();
        assert!(html.contains("Derived department"));
        assert!(!html.contains("PRIVATE DESIGN NOTES"));
        assert!(!html.contains("template-canvas"));
    }
}
#[test]
fn library_deletion_preserves_embedded_decks_and_refuses_stale_writers() {
    let root = dir();
    let path = root.join("designs.json");
    let d = Deck::blank();
    let p = author::theme(&d);
    let t = author::template(&d);
    library::remember(
        &path,
        vec![Imported::Palette(p.clone()), Imported::Template(t.clone())],
    )
    .unwrap();
    let mut embedded = d;
    embedded.designs = library::load(&path).unwrap();
    embedded.theme_id = p.id.clone();
    embedded.template.id = t.id.clone();
    let before = embedded.clone();
    let mut stale = p.clone();
    stale.name = "Stale name".into();
    let bytes = std::fs::read(&path).unwrap();
    assert!(library::forget(&path, Imported::Palette(stale)).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    library::forget(&path, Imported::Palette(p.clone())).unwrap();
    let remaining = library::load(&path).unwrap();
    assert!(remaining.palettes.is_empty());
    assert_eq!(remaining.templates, vec![t.clone()]);
    assert_eq!(embedded, before);
    embedded.validate().unwrap();
    assert_eq!(
        project::decode(&serde_json::to_vec(&embedded).unwrap()).unwrap(),
        embedded
    );
    library::forget(&path, Imported::Template(t)).unwrap();
    assert_eq!(library::load(&path).unwrap(), Designs::default());
    // Reapplying an embedded revision explicitly remembers it again.
    library::remember(&path, vec![Imported::Palette(p.clone())]).unwrap();
    assert_eq!(library::load(&path).unwrap().palettes, vec![p]);
}
#[test]
fn representative_slide_uses_current_template_styles_and_never_user_content() {
    let mut d = lectern::samples::deck();
    let original = d.clone();
    let p = author::theme(&d);
    let t = author::template(&d);
    d.designs.palettes.push(p.clone());
    d.designs.templates.push(t.clone());
    d.theme_id = p.id;
    d.template.id = t.id;
    let sample = author::representative(&d);
    sample.validate().unwrap();
    assert_eq!(sample.theme_id, d.theme_id);
    assert_eq!(sample.template.id, d.template.id);
    assert_eq!(sample.template.logo_asset_id, d.template.logo_asset_id);
    assert_eq!(sample.template.institution, "Institution");
    assert_eq!(sample.template.department, "Department");
    assert_eq!(sample.slides.len(), 1);
    assert!(sample.slides[0].notes.is_empty());
    assert_eq!(sample.slides[0].elements.len(), 4);
    assert_eq!(original.slides, d.slides);
    assert!(
        render::document(&sample, 0)
            .unwrap()
            .contains("Theme preview")
    );
}
#[test]
fn drag_clamps_moves_and_resize_without_changing_other_axes() {
    let r = Rect {
        x: 0.1,
        y: 0.2,
        width: 0.3,
        height: 0.4,
    };
    assert_eq!(
        author::drag(r, 0.2, 0.1, false),
        Rect {
            x: 0.1 + 0.2,
            y: 0.2 + 0.1,
            ..r
        }
    );
    let moved = author::drag(r, 9.0, -9.0, false);
    assert_eq!(moved.x, 0.7);
    assert_eq!(moved.y, 0.0);
    assert_eq!(moved.width, r.width);
    let sized = author::drag(r, 9.0, -9.0, true);
    assert_eq!(sized.width, 0.9);
    assert_eq!(sized.height, 0.01);
    assert_eq!(sized.x, r.x);
    assert_eq!(author::drag(r, f64::NAN, 0.0, false), r);
}

#[test]
fn friendly_names_and_component_surface_alignment_roundtrip() {
    let labels = display_names(vec![
        "Theme".into(),
        "Theme".into(),
        "Theme (2)".into(),
        "Theme".into(),
    ]);
    assert_eq!(
        labels,
        vec!["Theme", "Theme (2)", "Theme (2) (2)", "Theme (3)"]
    );
    let mut d = Deck::blank();
    let mut t = author::template(&d);
    let mut p = author::component(ComponentKind::Institution);
    p.align = Alignment::Right;
    p.vertical_align = VerticalAlign::Bottom;
    p.background = Some("role:surface".into());
    p.color_role = "#123456".into();
    t.placements = Some(vec![p]);
    t.validate().unwrap();
    d.template.id = t.id.clone();
    d.designs.templates.push(t.clone());
    let html = render::document(&d, 0).unwrap();
    assert!(html.contains("text-align:right"));
    assert!(html.contains("justify-content:flex-end"));
    assert!(html.contains("color:#123456"));
    assert!(html.contains(&format!("background:{}", color(&d, "surface"))));
    assert_eq!(
        decode(&serde_json::to_vec(&t).unwrap()).unwrap(),
        Imported::Template(t.clone())
    );
    t.placements.as_mut().unwrap()[0].background = Some("url(file:///etc/passwd)".into());
    assert!(t.validate().is_err());
    t.placements.as_mut().unwrap()[0].background = None;
    t.placements.as_mut().unwrap()[0].letter_spacing = f64::INFINITY;
    assert!(t.validate().is_err());
}
