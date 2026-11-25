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
            assert_eq!(t.placements.as_ref().unwrap().len(), if d.template.id=="academic" || d.template.id=="lectern-top-roadmap" {8}else{7});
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
        "Presentation title",
        "Date",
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

#[test]
fn reviewed_custom_edits_update_one_identity_and_leave_other_decks_independent() {
    let root = dir();
    let path = root.join("designs.json");
    let mut a = Deck::blank();
    let p = author::theme(&a);
    a.designs.import(Imported::Palette(p.clone())).unwrap();
    a.theme_id = p.id.clone();
    let b = a.clone();
    library::remember(&path, vec![Imported::Palette(p.clone())]).unwrap();
    let mut updated = p.clone();
    updated.colors.insert("ink".into(), "#123456".into());
    let change = DesignChange {
        expected: Some(Imported::Palette(p.clone())),
        value: Imported::Palette(updated.clone()),
    };
    let mut designs = a.designs.clone();
    change.apply(&mut designs).unwrap();
    assert_eq!(designs.palettes.len(), 1);
    let mut history = History::default();
    let template_id = a.template.id.clone();
    history
        .apply(
            &mut a,
            Operation::SetDesigns {
                designs,
                theme_id: p.id.clone(),
                template_id,
            },
        )
        .unwrap();
    assert_eq!(a.theme_id, b.theme_id);
    assert_eq!(a.slides, b.slides);
    assert_ne!(color(&a, "ink"), color(&b, "ink"));
    let after = a.clone();
    assert!(history.undo(&mut a));
    assert_eq!(a, b);
    assert!(history.redo(&mut a));
    assert_eq!(a, after);
    library::remember_changes(&path, vec![change.clone()]).unwrap();
    let saved = library::load(&path).unwrap();
    assert_eq!(saved.palettes, vec![updated.clone()]);
    library::remember_changes(&path, vec![change]).unwrap();
    assert_eq!(library::load(&path).unwrap(), saved);
    let mut renamed = updated;
    renamed.id = format!("theme-{}", new_id());
    renamed.name = "Renamed design".into();
    library::remember(&path, vec![Imported::Palette(renamed)]).unwrap();
    assert_eq!(library::load(&path).unwrap().palettes.len(), 2);
}
#[test]
fn guarded_library_replacements_are_atomic_stale_safe_and_template_aware() {
    let root = dir();
    let path = root.join("designs.json");
    let p = author::theme(&Deck::blank());
    let t = author::template(&Deck::blank());
    library::remember(
        &path,
        vec![Imported::Palette(p.clone()), Imported::Template(t.clone())],
    )
    .unwrap();
    let mut changed = t.clone();
    changed.placements = Some(vec![author::component(ComponentKind::Department)]);
    let edit = DesignChange {
        expected: Some(Imported::Template(t.clone())),
        value: Imported::Template(changed.clone()),
    };
    library::remember_changes(&path, vec![edit]).unwrap();
    assert_eq!(
        library::load(&path).unwrap().templates,
        vec![changed.clone()]
    );
    let bytes = std::fs::read(&path).unwrap();
    let mut stale = t.clone();
    stale.content_area.x += 0.001;
    let mut good = p.clone();
    good.description = "Would be lost on a partial save".into();
    assert!(
        library::remember_changes(
            &path,
            vec![
                DesignChange {
                    expected: Some(Imported::Palette(p.clone())),
                    value: Imported::Palette(good)
                },
                DesignChange {
                    expected: Some(Imported::Template(t)),
                    value: Imported::Template(stale)
                }
            ]
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let mut next = changed.clone();
    next.description = "Second edit".into();
    let mut last = next.clone();
    last.description = "Third edit".into();
    library::remember_changes(
        &path,
        vec![
            DesignChange {
                expected: Some(Imported::Template(changed)),
                value: Imported::Template(next.clone()),
            },
            DesignChange {
                expected: Some(Imported::Template(next)),
                value: Imported::Template(last.clone()),
            },
        ],
    )
    .unwrap();
    assert_eq!(library::load(&path).unwrap().templates, vec![last]);
    let builtin = bundled_designs().palettes[0].clone();
    let mut different = builtin.clone();
    different.colors.insert("ink".into(), "#123456".into());
    let mut data = Designs::default();
    data.import(Imported::Palette(builtin.clone())).unwrap();
    let before = data.clone();
    assert!(
        DesignChange {
            expected: Some(Imported::Palette(builtin)),
            value: Imported::Palette(different)
        }
        .apply(&mut data)
        .is_err()
    );
    assert_eq!(data, before);
}

#[test]
fn title_and_fixed_date_are_optional_derived_safe_and_portable() {
    let mut d = Deck::blank();
    d.title = "Research <2027>".into();
    d.template.date = "March 2027".into();
    let mut t = author::template(&d);
    t.placements = Some(vec![
        author::component(ComponentKind::Title),
        author::component(ComponentKind::Date),
    ]);
    t.validate().unwrap();
    d.template.id = t.id.clone();
    d.designs.templates.push(t);
    let html = render::document(&d, 0).unwrap();
    assert!(html.contains("data-component=\"Presentation title\""));
    assert!(html.contains("Research &lt;2027&gt;"));
    assert!(html.contains("March 2027"));
    assert_eq!(ComponentKind::ALL.len(), 9);
    assert_eq!(
        project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),
        d
    );
    let old = d.clone();
    d.template.date = "April 2027".into();
    assert_ne!(render::document(&old, 0), render::document(&d, 0));
    assert_eq!(d.slides, old.slides);
    d.designs.templates[0].placements = Some(vec![]);
    assert!(!render::document(&d, 0).unwrap().contains("data-component="));
    d.template.date = "x".repeat(513);
    assert!(d.validate().is_err());
}
#[test]
fn component_snapping_matches_main_anchor_targets_and_has_exact_bypasses() {
    for reference in 0..9 {
        let fx = (reference % 3) as f64 / 2.0;
        let fy = (reference / 3) as f64 / 2.0;
        let r = Rect {
            x: 0.5 - 0.1 * fx + 0.003,
            y: 0.5 - 0.08 * fy - 0.004,
            width: 0.1,
            height: 0.08,
        };
        let (s, g) = author::snap(r, &[], reference, [0.006, 0.006]);
        assert!((s.x - (0.5 - 0.1 * fx)).abs() < 1e-9);
        assert!((s.y - (0.5 - 0.08 * fy)).abs() < 1e-9);
        assert_eq!(g.len(), 2);
        let (bypass, lines) = author::drag_snapped(
            r,
            0.0,
            0.0,
            false,
            &[],
            reference,
            [0.006, 0.006],
            true,
            true,
        );
        assert_eq!(bypass, r);
        assert!(lines.is_empty());
        let (off, _) = author::drag_snapped(
            r,
            0.0,
            0.0,
            false,
            &[],
            reference,
            [0.006, 0.006],
            false,
            false,
        );
        assert_eq!(off, r);
    }
    let r = Rect {
        x: 0.2,
        y: 0.2,
        width: 0.2,
        height: 0.1,
    };
    let (other, _) = author::drag_snapped(
        r,
        0.199,
        0.249,
        false,
        &[Rect {
            x: 0.5,
            y: 0.5,
            width: 0.2,
            height: 0.2,
        }],
        4,
        [0.006, 0.006],
        true,
        false,
    );
    assert!((other.x - 0.4).abs() < 1e-9);
    assert!((other.y - 0.45).abs() < 1e-9);
}

#[test]
fn component_arrow_nudges_match_one_slide_unit_and_preserve_size() {
    use lectern::editor::NudgeDirection::*;
    for dimensions in [
        Dimensions {
            width: 1280,
            height: 720,
        },
        Dimensions {
            width: 800,
            height: 600,
        },
    ] {
        let rect = Rect {
            x: 0.2,
            y: 0.3,
            width: 0.1,
            height: 0.2,
        };
        for (direction, dx, dy) in [
            (Left, -1.0, 0.0),
            (Right, 1.0, 0.0),
            (Up, 0.0, -1.0),
            (Down, 0.0, 1.0),
        ] {
            let next = author::nudge(rect, dimensions, direction);
            assert!(((next.x - rect.x) * f64::from(dimensions.width) - dx).abs() < 1e-9);
            assert!(((next.y - rect.y) * f64::from(dimensions.height) - dy).abs() < 1e-9);
            assert_eq!((next.width, next.height), (rect.width, rect.height));
        }
        let corner = Rect {
            x: 0.0,
            y: 0.0,
            ..rect
        };
        assert_eq!(author::nudge(corner, dimensions, Left), corner);
        assert_eq!(author::nudge(corner, dimensions, Up), corner);
        let corner = Rect {
            x: 1.0 - rect.width,
            y: 1.0 - rect.height,
            ..rect
        };
        assert_eq!(author::nudge(corner, dimensions, Right), corner);
        assert_eq!(author::nudge(corner, dimensions, Down), corner);
    }
}
