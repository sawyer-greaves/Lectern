use lectern::{editor::{History, Request, parse_message}, model::*, project, render};

fn object() -> Element {
    Element { id: new_id(), rect: Rect { x: 80.25, y: 120.125, width: 500.5, height: 200.75 },
        content: Content::Text { text: "Original".into(), style: Default::default() } }
}

#[test]
fn create_edit_move_resize_undo_redo_save_reopen() {
    let mut deck = Deck::blank();
    let initial = deck.clone();
    let slide_id = deck.slides[0].id.clone();
    let element = object();
    let element_id = element.id.clone();
    let mut history = History::default();
    history.apply(&mut deck, Operation::Add { slide_id: slide_id.clone(), element }).unwrap();
    history.apply(&mut deck, Operation::SetText { slide_id: slide_id.clone(), element_id: element_id.clone(), text: "**Research**\n*results* and `code` <script>".into() }).unwrap();
    let edited = deck.clone();
    history.apply(&mut deck, Operation::SetRect { slide_id: slide_id.clone(), element_id: element_id.clone(), rect: Rect { x: 123.456, y: 210.125, width: 600.375, height: 250.25 } }).unwrap();
    let moved = deck.clone();
    assert!(history.undo(&mut deck)); assert_eq!(deck, edited);
    assert!(history.redo(&mut deck)); assert_eq!(deck, moved);
    history.apply(&mut deck, Operation::Remove { slide_id, element_id }).unwrap();
    assert!(deck.slides[0].elements.is_empty());
    history.undo(&mut deck); assert_eq!(deck, moved);
    let html = render::document(&deck, 0).unwrap();
    assert!(html.contains("<strong>Research</strong>\n<em>results</em> and <code>code</code> &lt;script&gt;"));
    assert!(!html.contains("<script>"));
    let parent = std::env::temp_dir().join(format!("lectern-editor-{}", new_id()));
    std::fs::create_dir(&parent).unwrap();
    let saved = project::create_named(&parent, &deck).unwrap();
    let reopened = project::load(&saved.location.directory).unwrap();
    assert_eq!(reopened.deck, deck);
    let checked = std::process::Command::new(env!("CARGO_BIN_EXE_lectern")).arg("--check-project").arg(&saved.location.directory).output().unwrap();
    assert!(checked.status.success());
    while history.undo(&mut deck) {}
    assert_eq!(deck, initial);
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn rejected_and_noop_edits_preserve_history_and_redo() {
    let mut deck = Deck::blank(); let slide_id = deck.slides[0].id.clone(); let element = object();
    let mut history = History::default();
    history.apply(&mut deck, Operation::Add { slide_id: slide_id.clone(), element: element.clone() }).unwrap();
    let before = deck.clone();
    for operation in [
        Operation::Add { slide_id: slide_id.clone(), element: element.clone() },
        Operation::SetRect { slide_id: slide_id.clone(), element_id: element.id.clone(), rect: Rect { x: f64::NAN, ..element.rect } },
        Operation::SetText { slide_id: slide_id.clone(), element_id: "missing".into(), text: "x".into() },
    ] { assert!(history.apply(&mut deck, operation).is_err()); assert_eq!(deck, before); }
    assert!(!history.apply(&mut deck, Operation::Replace { slide_id: slide_id.clone(), element: element.clone() }).unwrap());
    history.undo(&mut deck); assert!(history.can_redo());
    assert!(history.apply(&mut deck, Operation::Remove { slide_id: slide_id.clone(), element_id: element.id.clone() }).is_err());
    assert!(history.can_redo());
    history.apply(&mut deck, Operation::Add { slide_id, element: object() }).unwrap();
    assert!(!history.can_redo());
}

#[test]
fn bridge_rejects_unknown_fields_commands_and_oversized_text() {
    let message = parse_message(r#"{"session":"token","kind":"rect","id":"object","rect":{"x":1.5,"y":2,"width":30,"height":40}}"#).unwrap();
    assert_eq!(message.session, "token"); assert!(matches!(message.request, Request::Rect { .. }));
    assert!(parse_message(r#"{"session":"token","kind":"select","id":null}"#).is_ok());
    for message in [r#"{"session":"t","kind":"eval","code":"bad()"}"#,
        r#"{"session":"t","kind":"undo","url":"file:///etc/passwd"}"#,
        r#"{"kind":"undo"}"#, r#"{"session":"t","kind":"rect","id":"x","rect":{"x":null,"y":0,"width":1,"height":1}}"#] {
        assert!(parse_message(message).is_err(), "{message}");
    }
    assert!(parse_message(&" ".repeat(650_001)).is_err());
}

#[test]
fn markdown_is_small_literal_and_unicode_safe() {
    assert_eq!(render::markdown("**bold** *italics* `a < b`"), "<strong>bold</strong> <em>italics</em> <code>a &lt; b</code>");
    assert_eq!(render::markdown("café 数学 <img onerror='x'> **unclosed"), "café 数学 &lt;img onerror=&#39;x&#39;&gt; **unclosed");
}

#[test]
fn history_is_bounded_and_new_slide_is_reversible() {
    let mut deck = Deck::blank(); let mut history = History::default();
    for index in 0..60 {
        history.apply(&mut deck, Operation::AddSlide { slide: Slide { id: new_id(), title: index.to_string(), section_id: None, elements: Vec::new() } }).unwrap();
    }
    let mut undos = 0;
    while history.undo(&mut deck) { undos += 1; }
    assert_eq!(undos, 50); assert_eq!(deck.slides.len(), 11);
}
