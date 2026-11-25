use lectern::{
    citations::{self, Bibliography, Context, Style},
    editor::History,
    export::Snapshot,
    figures,
    model::*,
    portable, project, render,
};
use std::{fs, path::PathBuf};
const INPUT: &[u8] = include_bytes!("fixtures/citations.bib");
fn temp() -> PathBuf {
    let p = std::env::temp_dir().join(format!("lectern-bib-{}", new_id()));
    fs::create_dir(&p).unwrap();
    p
}
fn fixture() -> (Deck, PathBuf) {
    let root = temp();
    let source = root.join("original.bib");
    fs::write(&source, INPUT).unwrap();
    let a = citations::asset_for_path(&source, None).unwrap();
    let mut d = Deck::blank();
    d.default_font = "DejaVu Sans".into();
    d.apply(Operation::SetBibliography {
        bibliography: Some(Bibliography {
            asset_id: a.id.clone(),
            style: Style::Ieee,
            entries: citations::parse(INPUT).unwrap(),
            references_slide: None,
        }),
        asset: Some(a),
        references: true,
    })
    .unwrap();
    let mut e = lectern::customization::new_element(&d, false);
    if let Content::Text { text, .. } = &mut e.content {
        *text = r"Findings \cite{smith2024,council2020}, then \cite{smith2024}.".into();
    }
    d.apply(Operation::Add {
        slide_id: d.slides[0].id.clone(),
        element: e,
    })
    .unwrap();
    (d, root)
}
#[test]
fn bibtex_parsing_handles_nested_fields_strings_crossrefs_unicode_and_escapes() {
    let entries = citations::parse(INPUT).unwrap();
    assert_eq!(entries.len(), 5);
    assert_eq!(entries[0].fields["journal"], "Journal of Testing");
    assert_eq!(entries[3].fields["year"], "2023");
    assert_eq!(entries[3].fields["publisher"], "Example Society");
    let e=citations::parse(r#"@article(μ2024, title={A {nested} \{literal\} quote \" value}, author={García, Ana},year=2024,)"#.as_bytes()).unwrap();
    assert_eq!(e[0].key, "μ2024");
    assert!(e[0].fields["title"].contains("{nested}"));
    assert!(citations::parse(br#"@preamble{"\\write18{never execute}"} @comment{ignore {nested}} @misc{x,title="quoted {braces}",month=jan}"#).is_ok());
}
#[test]
fn malformed_duplicate_oversized_and_expanding_data_fail_without_executing_anything() {
    for bytes in [
        b"@article{x,title={broken}".as_slice(),
        b"@misc{x} @misc{x}",
        b"@misc{x,title={a},title={b}}",
        b"@misc{x,title=undefined}",
        b"@misc{x,crossref={y}} @misc{y,crossref={x}}",
        b"@misc{x,title={a\x00b}}",
        b"\xff\xfe",
    ] {
        assert!(
            citations::parse(bytes).is_err(),
            "accepted malformed input: {bytes:?}"
        );
    }
    assert!(citations::parse(&vec![b' '; citations::MAX_BYTES + 1]).is_err());
    let big = "x".repeat(16_384);
    let mut source = format!("@string{{huge={{{big}}}}}");
    for i in 0..300 {
        source.push_str(&format!("@misc{{k{i},title=huge}}"));
    }
    assert!(source.len() < citations::MAX_BYTES);
    assert!(
        citations::parse(source.as_bytes())
            .unwrap_err()
            .contains("4 MiB")
    );
    let source = format!("@misc{{x,title={{{}}}}}", "{".repeat(65));
    assert!(citations::parse(source.as_bytes()).is_err());
}
#[test]
fn citations_are_prose_only_numbered_by_first_use_and_reordered_consistently() {
    let (mut d, _) = fixture();
    let c = Context::new(&d, None);
    assert_eq!(c.cited, ["smith2024", "council2020"]);
    assert_eq!(
        c.label(&["smith2024".into(), "council2020".into()]),
        "[1], [2]"
    );
    assert_eq!(c.references().len(), 2);
    assert_eq!(
        citations::keys(
            "\\$5 \\cite{yes} and $\\cite{math}$ `\\cite{code}`\n```\n\\cite{fence}\n```\n$$\n\\cite{display}\n$$\n\\\\cite{escaped}"
        ),
        vec!["yes"]
    );
    let html = render::document(&d, 0).unwrap();
    assert!(html.contains("class=\"citation\""));
    assert!(html.contains("[1], [2]"));
    assert!(html.contains("data-source=\"Findings \\cite"));
    let refs = render::document(&d, 1).unwrap();
    assert!(refs.contains("Journal of Testing"));
    assert!(!refs.contains("UNCITED_BIBLIOGRAPHY_SENTINEL"));
    assert!(!refs.contains("UNUSED_PRIVATE_BIB_METADATA"));
    let first = d.slides[0].id.clone();
    let mut e = lectern::customization::new_element(&d, false);
    if let Content::Text { text, .. } = &mut e.content {
        *text = "Earlier \\cite{brown2023}".into();
    }
    d.apply(Operation::AddSlide {
        slide: Slide {
            id: new_id(),
            title: "Earlier".into(),
            section_id: None,
            elements: vec![e],
            notes: String::new(),
            appearances: vec![],
        },
    })
    .unwrap();
    let id = d.slides.last().unwrap().id.clone();
    d.apply(Operation::ReorderSlide {
        slide_id: id,
        index: 0,
    })
    .unwrap();
    let c = Context::new(&d, None);
    assert_eq!(c.label(&["smith2024".into()]), "[2]");
    assert!(d.slides.iter().any(|s| s.id == first));
}
#[test]
fn ieee_and_apa_common_entries_have_distinct_labels_reference_order_and_typography() {
    let (mut d, _) = fixture();
    let entries = d.bibliography.as_ref().unwrap().entries.clone();
    let ieee = citations::reference(&entries[0], Style::Ieee, "");
    assert!(ieee.contains("J. A. Smith and J. Doe"));
    assert!(ieee.contains("“Robust GNOME measurements,”"));
    assert!(ieee.contains("<em>Journal of Testing</em>, vol. 12, no. 2, pp. 10–20, 2024."));
    let apa = citations::reference(&entries[0], Style::Apa, "");
    assert!(apa.contains("Smith, J. A., &amp; Doe, J."));
    assert!(apa.contains("(2024). Robust GNOME measurements."));
    assert!(apa.contains("<em>Journal of Testing</em>, <em>12</em>(2), 10–20."));
    assert!(apa.ends_with("https://doi.org/10.5555/lectern.example"));
    let apa = citations::reference(&entries[1], Style::Apa, "");
    assert_eq!(
        apa,
        "Research Council. (2020). <em>A practical handbook</em>. Example Press."
    );
    d.bibliography.as_mut().unwrap().style = Style::Apa;
    let c = Context::new(&d, None);
    assert_eq!(c.label(&["smith2024".into()]), "(Smith & Doe, 2024)");
    assert!(c.references()[0].1.starts_with("Research Council."));
    let extra=citations::parse(b"@article{another,author={Smith, Jane Alice and Doe, John},title={Another result},year=2024}").unwrap().remove(0);
    d.bibliography.as_mut().unwrap().entries.push(extra);
    if let Content::Text { text, .. } = &mut d.slides[0].elements[0].content {
        text.push_str(" \\cite{another}");
    }
    let c = Context::new(&d, None);
    assert_eq!(c.label(&["another".into()]), "(Smith & Doe, 2024a)");
    assert_eq!(c.label(&["smith2024".into()]), "(Smith & Doe, 2024b)");
}
#[test]
fn configuration_generation_removal_and_history_are_atomic_and_preserve_authored_content() {
    let (mut d, _) = fixture();
    let before = d.clone();
    let refs = d
        .bibliography
        .as_ref()
        .unwrap()
        .references_slide
        .clone()
        .unwrap();
    let mut history = History::default();
    let mut b = d.bibliography.clone().unwrap();
    b.style = Style::Apa;
    history
        .apply(
            &mut d,
            Operation::SetBibliography {
                bibliography: Some(b),
                asset: None,
                references: true,
            },
        )
        .unwrap();
    assert_eq!(d.slides, before.slides);
    assert_eq!(
        d.bibliography.as_ref().unwrap().references_slide.as_ref(),
        Some(&refs)
    );
    assert!(history.undo(&mut d));
    assert_eq!(d, before);
    assert!(history.redo(&mut d));
    let mut invalid = d.bibliography.clone().unwrap();
    invalid.asset_id = "missing".into();
    let saved = d.clone();
    assert!(
        d.apply(Operation::SetBibliography {
            bibliography: Some(invalid),
            asset: None,
            references: true
        })
        .is_err()
    );
    assert_eq!(d, saved);
    let mut annotation = lectern::customization::new_element(&d, false);
    if let Content::Text { text, .. } = &mut annotation.content {
        *text = "Keep authored annotation".into();
    }
    d.apply(Operation::Add {
        slide_id: refs.clone(),
        element: annotation,
    })
    .unwrap();
    d.apply(Operation::SetBibliography {
        bibliography: None,
        asset: None,
        references: false,
    })
    .unwrap();
    assert!(
        d.slides
            .iter()
            .any(|s| s.id == refs && !s.elements.is_empty())
    );
    assert!(d.bibliography.is_none());
}
#[test]
fn exports_refresh_and_freeze_only_cited_data_unknown_or_missing_sources_fail_cleanly() {
    let (mut d, root) = fixture();
    d.slides[0].notes = "PRIVATE_NOTES_CITATIONS".into();
    let snapshot = Snapshot::freeze(&d, None).unwrap();
    let html = snapshot.html(false).unwrap();
    assert!(html.contains("Journal of Testing"));
    assert!(!html.contains("UNCITED_BIBLIOGRAPHY_SENTINEL"));
    assert!(!html.contains("UNUSED_PRIVATE_BIB_METADATA"));
    assert!(!html.contains("PRIVATE_NOTES_CITATIONS"));
    assert!(!html.contains(root.to_str().unwrap()));
    fs::write(
        root.join("original.bib"),
        String::from_utf8(INPUT.to_vec())
            .unwrap()
            .replace("Journal of ", "Updated Journal of "),
    )
    .unwrap();
    let changed = Snapshot::freeze(&d, None).unwrap().html(true).unwrap();
    assert!(changed.contains("Updated Journal of Testing"));
    assert_eq!(snapshot.html(false).unwrap(), html);
    if let Content::Text { text, .. } = &mut d.slides[0].elements[0].content {
        text.push_str(" \\cite{unknown}");
    }
    assert!(
        render::document(&d, 0)
            .unwrap()
            .contains("citation-missing")
    );
    assert!(
        Snapshot::freeze(&d, None)
            .err()
            .unwrap()
            .contains("unknown")
    );
    fs::rename(
        root.join("original.bib"),
        root.join("original-unavailable.bib"),
    )
    .unwrap();
    assert!(Snapshot::freeze(&d, None).is_err());
    assert!(render::document(&d, 0).unwrap().contains("[1]"));
}
#[test]
fn copies_are_byte_exact_detached_undoable_and_survive_save_as_and_zip() {
    let (mut d, root) = fixture();
    let before = d.clone();
    let id = d.bibliography.as_ref().unwrap().asset_id.clone();
    assert!(portable::used_ids(&d).contains(&id));
    let plan = portable::copies(&d, &root, &portable::used_ids(&d)).unwrap();
    plan.write_to(&root).unwrap();
    let mut h = History::default();
    h.apply(&mut d, plan.operation).unwrap();
    let owned = figures::resolve(&d.assets[0], Some(&root)).unwrap();
    assert_eq!(fs::read(&owned).unwrap(), INPUT);
    fs::write(root.join("original.bib"), b"bad source now").unwrap();
    assert!(Snapshot::freeze(&d, Some(&root)).is_ok());
    assert!(h.undo(&mut d));
    assert_eq!(d, before);
    assert!(h.redo(&mut d));
    project::save(&root, &d, None).unwrap();
    assert_eq!(project::load(&root).unwrap().deck, d);
    let new = temp();
    let files = portable::Files::owned(&d, &h.owned_assets(), Some(&root)).unwrap();
    files.write_to(&new).unwrap();
    project::save(&new, &d, None).unwrap();
    assert_eq!(
        fs::read(figures::resolve(&d.assets[0], Some(&new)).unwrap()).unwrap(),
        INPUT
    );
    assert!(
        portable::archive(&d, Some(&new))
            .unwrap()
            .starts_with(b"PK\x03\x04")
    );
}
#[test]
fn source_views_refresh_labels_without_mutating_document_or_geometry() {
    let (d, _) = fixture();
    let original = d.clone();
    let mut entries = d.bibliography.as_ref().unwrap().entries.clone();
    entries[0].fields.insert("year".into(), "2029".into());
    let mut views = figures::Views::new();
    views.insert(
        d.bibliography.as_ref().unwrap().asset_id.clone(),
        figures::View {
            image: None,
            message: String::new(),
            bibliography: Some(entries),
        },
    );
    let mut apa = d.clone();
    apa.bibliography.as_mut().unwrap().style = Style::Apa;
    assert!(
        render::document_with_figures(&apa, 0, &views)
            .unwrap()
            .contains("2029")
    );
    assert_eq!(d, original);
    let mut saved = apa.clone();
    citations::sync_snapshot(&mut saved, &views);
    assert_eq!(saved.slides, apa.slides);
    assert_eq!(
        saved.bibliography.unwrap().entries[0].fields["year"],
        "2029"
    );
}

#[test]
fn names_editions_theses_and_untrusted_fields_use_data_only_common_style_rules() {
    let entries=citations::parse(br#"@book{book,author={van Example, Marie-Claire},title={A handbook},year=2020,edition={2nd},publisher={Test Press}}
      @phdthesis{thesis,author={Alice Brown},title={A thesis},school={Example University},year=2021}
      @misc{unsafe,author={{Example & Co}},title={<script>never execute</script>},url={javascript:never},year=2024}"#).unwrap();
    let apa = citations::reference(&entries[0], Style::Apa, "");
    assert_eq!(
        apa,
        "van Example, M.-C. (2020). <em>A handbook</em> (2nd ed.). Test Press."
    );
    assert!(
        citations::reference(&entries[1], Style::Apa, "")
            .contains("[Doctoral dissertation, Example University]")
    );
    assert!(
        citations::reference(&entries[1], Style::Ieee, "")
            .contains("Ph.D. dissertation, Example University")
    );
    for style in [Style::Ieee, Style::Apa] {
        let text = citations::reference(&entries[2], style, "");
        assert!(text.contains("Example &amp; Co"));
        assert!(text.contains("&lt;script&gt;"));
        assert!(!text.contains("<script>"));
        assert!(!text.contains("href="));
    }
}

#[test]
fn representative_design_preview_remains_valid_with_a_generated_references_slide() {
    let (d, _) = fixture();
    let preview = lectern::design_authoring::representative(&d);
    preview.validate().unwrap();
    assert!(preview.bibliography.unwrap().references_slide.is_none());
}

#[test]
fn inserting_citations_preserves_completed_fences_and_rejects_unfinished_blocks() {
    assert_eq!(
        citations::append_source("A result", "smith2024").unwrap(),
        "A result \\cite{smith2024}"
    );
    for (source, key) in [("```rust\nlet x=1;\n```", "code"), ("$$\nx=1\n$$", "math")] {
        let appended = citations::append_source(source, key).unwrap();
        assert!(appended.starts_with(&format!("{source}\n")));
        assert_eq!(citations::keys(&appended), vec![key]);
    }
    assert!(citations::append_source("```\nunclosed", "x").is_err());
    assert!(citations::append_source("$$\nunclosed", "x").is_err());
    assert!(citations::append_source("text", "bad key").is_err());
}
