use lectern::{model::*,editor::History,project,render,object_clipboard::ObjectCopy};
#[test]
fn mixed_blocks_escape_code_and_share_math_roles_and_fonts() {
    let source="**Methods** $x$\n```rust\nif x < 4 {\n\tprintln!(\"$not_math$\");\n}\n```\n$$\nx &= 1\ny &= 2\n$$\n- Parent\n  - [x] Child\n    - Grandchild\nAfter";
    let html=render::markdown(source);
    assert!(html.contains("<pre class=\"rich-code\"><code>if x &lt; 4"));
    assert!(html.contains("data-equation=\"x &amp;= 1\ny &amp;= 2\""));
    assert_eq!(html.matches("data-equation=").count(),2);
    assert!(html.contains("<li>Parent<ul class=\"text-list\">"));
    assert!(html.contains("aria-checked=\"true\""));
    assert!(!html.contains("<script>"));
    assert_eq!(render::markdown("```\n<script>"),"```\n&lt;script&gt;");
}
#[test]
fn rich_style_and_display_macros_roundtrip_with_exact_history_and_clipboard() {
    let mut deck=Deck::blank();deck.math_macros.insert("\\myRichVector".into(),"\\mathbf{#1}".into());deck.math_macros.insert("\\unusedCodeMacro".into(),"z".into());
    let element=Element{id:new_id(),rect:Rect{x:80.0,y:80.0,width:1000.0,height:550.0},content:Content::Text{text:"Prose\n$$\n\\myRichVector{x} &= 1\ny &= 2\n$$\n```\n\\unusedCodeMacro\n```".into(),style:TextStyle{panel:true,code_font_family:"DejaVu Sans Mono".into(),color:"role:accent".into(),..Default::default()}}};
    let original=deck.clone();let mut history=History::default();
    let slide_id=deck.slides[0].id.clone();
    history.apply(&mut deck,Operation::Add{slide_id,element:element.clone()}).unwrap();
    let added=deck.clone();history.undo(&mut deck);assert_eq!(deck,original);history.redo(&mut deck);assert_eq!(deck,added);
    assert_eq!(project::decode(&serde_json::to_vec(&deck).unwrap()).unwrap(),deck);
    let copy=ObjectCopy::capture(&deck,&element,None).unwrap();let mut other=Deck::blank();
    let(op,_)=copy.prepare(&other,&other.slides[0].id,None,1).unwrap();other.apply(op).unwrap();
    assert_eq!(other.math_macros.len(),1);assert!(other.math_macros.contains_key("\\myRichVector"));
    assert!(matches!(&other.slides[0].elements[0].content,Content::Text{style,..} if style.panel&&style.code_font_family=="DejaVu Sans Mono"&&style.background_role.starts_with('#')));
    let html=render::document(&deck,0).unwrap();assert!(html.contains("--code-font:&quot;DejaVu Sans Mono&quot;"));assert!(html.contains("border-radius:14px"));
    let mut bad=element.clone();if let Content::Text{style,..}=&mut bad.content{style.code_font_family="bad;url(x)".into();}
    let before=deck.clone();assert!(deck.apply(Operation::Replace{slide_id:deck.slides[0].id.clone(),element:bad}).is_err());assert_eq!(deck,before);
}
