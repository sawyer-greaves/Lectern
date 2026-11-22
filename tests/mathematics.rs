use lectern::{editor::History, model::*, object_clipboard::ObjectCopy, project, render};

#[test]
fn macros_equations_and_inline_math_survive_history_clipboard_and_reopen() {
    let mut deck = Deck::blank(); let blank = deck.clone(); let mut history = History::default();
    let slide_id = deck.slides[0].id.clone();
    let macros = parse_math_macros("\\R = \\mathbb{R}\n\\vect = \\mathbf{#1}\n\\equal = x=y").unwrap();
    history.apply(&mut deck, Operation::SetMathMacros { macros }).unwrap();
    let mut equation = Element { id: new_id(), rect: Rect { x: 60.0, y: 100.0, width: 700.0, height: 180.0 },
        content: Content::Math { latex: r"\vect{x} \in \R^n".into(), caption: "Vector space".into(),
            style: MathStyle { font_size: 36.0, color: "#223a3c".into(), panel: true, align: lectern::model::Alignment::Center, background_role: "surface".into() } } };
    history.apply(&mut deck, Operation::Add { slide_id: slide_id.clone(), element: equation.clone() }).unwrap();
    if let Content::Math { latex, .. } = &mut equation.content { *latex = r"\vect{y} \in \R^m".into(); }
    history.apply(&mut deck, Operation::Replace { slide_id: slide_id.clone(), element: equation.clone() }).unwrap();
    let valid = deck.clone(); history.undo(&mut deck); assert_ne!(deck, valid); history.redo(&mut deck); assert_eq!(deck, valid);
    let text = Element { id: new_id(), rect: Rect { y: 320.0, ..equation.rect }, content: Content::Text {
        text: r"**Space** $\R^n$ and `literal $code$`".into(), style: Default::default() } };
    history.apply(&mut deck, Operation::Add { slide_id: slide_id.clone(), element: text.clone() }).unwrap();
    for element in [&equation, &text] {
        let copy = ObjectCopy::decode(&ObjectCopy::capture(&deck,element,None).unwrap().encode().unwrap()).unwrap();
        let mut target = Deck::blank(); let (operation, _) = copy.prepare(&target,&target.slides[0].id,None,1).unwrap();
        target.apply(operation).unwrap();
        assert_eq!(target.math_macros.get("\\R"),deck.math_macros.get("\\R"));
        assert!(!target.math_macros.contains_key("\\equal"));
        assert_eq!(target.math_macros.contains_key("\\vect"),matches!(element.content,Content::Math {..}));
    }
    let html = render::document(&deck,0).unwrap();
    assert!(html.contains("data-display=\"false\"")); assert!(html.contains("<code>literal $code$</code>"));
    let parent = std::env::temp_dir().join(format!("lectern-math-{}",new_id())); std::fs::create_dir(&parent).unwrap();
    let saved = project::create_named(&parent,&deck).unwrap(); assert_eq!(project::load(&saved.location.directory).unwrap().deck,deck);
    while history.undo(&mut deck) {} assert_eq!(deck,blank);
    std::fs::remove_dir_all(parent).unwrap();
}

#[test]
fn rejected_macros_leave_the_model_and_redo_unchanged_but_broken_latex_is_recoverable_source() {
    for bad in ["R = x", "\\R x", "\\R = x\n\\R = y", "\\x1 = y"] { assert!(parse_math_macros(bad).is_err(),"{bad}"); }
    assert!(parse_math_macros("\n  ").unwrap().is_empty());
    let mut deck = Deck::blank(); let mut history = History::default();
    history.apply(&mut deck, Operation::SetMathMacros { macros: parse_math_macros("\\R = x").unwrap() }).unwrap();
    history.undo(&mut deck); let original = deck.clone();
    for macros in [std::collections::BTreeMap::from([("bad".into(), "x".into())]),
        std::collections::BTreeMap::from([("\\R".into(), "x".repeat(8193))])] {
        assert!(history.apply(&mut deck,Operation::SetMathMacros {macros}).is_err()); assert_eq!(deck,original); assert!(history.can_redo());
    }
    // Syntax errors are source data, not structural corruption: retain them for correction.
    let element = Element { id: new_id(), rect: Rect {x:0.0,y:0.0,width:600.0,height:100.0}, content: Content::Math {
        latex: "\\frac{".into(), caption: String::new(), style: MathStyle {font_size:32.0,color:"#223a3c".into(),panel:false, align: lectern::model::Alignment::Center, background_role: "surface".into() } } };
    deck.apply(Operation::Add {slide_id:deck.slides[0].id.clone(),element}).unwrap();
    assert!(render::document(&deck,0).unwrap().contains("data-equation=\"\\frac{\""));
    assert_eq!(serde_json::from_str::<Deck>(&serde_json::to_string(&deck).unwrap()).unwrap(),deck);
}

#[test]
fn inline_math_respects_code_escapes_lists_unicode_and_literal_html() {
    let html=render::markdown(r"**Space $\R$** and $x_1*y$ and `cost $5$` and \$10; <img>");
    assert!(html.contains("<strong>Space <span class=\"inline-math\""));
    assert!(html.contains("data-equation=\"x_1*y\"")); assert!(html.contains("<code>cost $5$</code>"));
    assert!(html.contains("and $10; &lt;img&gt;"));
    for literal in ["$unclosed", "$$display$$", "$line\nbreak$", "$$"] { assert_eq!(render::markdown(literal),literal); }
    assert!(render::markdown("- 数学 $x$\n- [x] $y$").contains("data-equation=\"y\""));
    assert!(render::markdown("*Value $x*y$ here*").starts_with("<em>Value <span"));
    assert!(render::markdown("**Value $x**y$ here**").starts_with("<strong>Value <span"));
    let hostile=render::markdown(r#"$\text{<script> & \"}$"#); assert!(!hostile.contains("<script>"));
}
