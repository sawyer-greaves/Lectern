//! An editable offline tutorial, built from the same structured model as user decks.
use std::{fs::{self,OpenOptions},io::Write,path::{Path,PathBuf}};
use crate::model::*;
pub const MEDIA:[(&str,&[u8]);8]=[
    ("logo.svg",include_bytes!("../assets/icons/candidates/podium-contrasting-edge.svg")),
    ("references.bib",include_bytes!("../assets/demo/references.bib")),
    ("interactive.html",include_bytes!("../examples/interactive/curve.html")),
    ("curve.svg",include_bytes!("../assets/demo/curve.svg")),
    ("figure.pdf",include_bytes!("../tests/fixtures/figure.pdf")),
    ("video.gif",include_bytes!("../tests/fixtures/video.gif")),
    ("video.mp4",include_bytes!("../tests/fixtures/video.mp4")),
    ("video.webm",include_bytes!("../tests/fixtures/video.webm")),
];
pub fn prepare(root:&Path)->Result<Deck,String>{
    fs::create_dir_all(root).map_err(|e|format!("Cannot prepare demo sources: {e}"))?;
    for(name,bytes)in MEDIA{let path=root.join(name);match OpenOptions::new().write(true).create_new(true).open(&path){
        Ok(mut f)=>{f.write_all(bytes).and_then(|_|f.sync_all()).map_err(|e|format!("Cannot save demo source: {e}"))?;},
        Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{if crate::export::read_regular(&path,1024*1024)?!=bytes{return Err(format!("Demo source {} was changed. Move that demo-source folder aside to recreate the original; your file was retained.",path.display()));}},
        Err(e)=>return Err(format!("Cannot prepare demo: {e}")),
    }}let deck=deck(root);deck.validate()?;Ok(deck)
}
pub fn source_directory()->PathBuf{source_directory_at(crate::design_library::path().parent().unwrap())}
pub fn source_directory_at(root:&Path)->PathBuf{
    let bytes:Vec<u8>=MEDIA.iter().flat_map(|(name,bytes)|name.as_bytes().iter().chain(bytes.iter()).copied()).collect();
    let hash=adw::glib::compute_checksum_for_data(adw::glib::ChecksumType::Sha256,&bytes).unwrap();
    root.join(format!("demo-{}",&hash[..16]))
}
fn text(id:&str,source:&str,r:Rect,kind:TextKind)->Element{
    Element{id:id.into(),rect:r,content:Content::Text{text:source.into(),style:TextStyle{preset:Some(kind),font_size:match kind{TextKind::Title=>48.0,TextKind::Heading=>32.0,TextKind::Body=>24.0,TextKind::Caption=>16.0},color:if kind==TextKind::Caption{"role:muted"}else{"role:ink"}.into(),weight:if matches!(kind,TextKind::Title|TextKind::Heading){650}else{400},..Default::default()}}}
}
pub fn deck(root:&Path)->Deck{
    let mut d=Deck::blank();d.title="Welcome to Lectern".into();d.template.id="academic".into();d.template.institution="LECTERN · LEARN BY DOING".into();d.template.department="Editable offline demo".into();d.template.date="November 2026".into();
    d.sections=["Getting started","Design","Media","Sharing"].iter().enumerate().map(|(i,name)|Section{id:format!("demo-section-{i}"),title:name.to_string()}).collect();
    for(name,_)in MEDIA{d.assets.push(LinkedAsset{id:format!("demo-{}",name.replace('.',"-")),media_type:if name.ends_with("svg"){MediaType::Svg}else if name.ends_with("pdf"){MediaType::Pdf}else if name.ends_with("gif"){MediaType::Gif}else if name.ends_with("mp4"){MediaType::Mp4}else if name.ends_with("bib"){MediaType::Bibtex}else if name.ends_with("html"){MediaType::Html}else{MediaType::Webm},source:AssetSource::External{path:root.join(name).to_string_lossy().into_owned()}});}
    d.template.logo_asset_id=Some("demo-logo-svg".into());d.math_macros.insert("\\lecternDemoVector".into(),"\\mathbf{#1}".into());
    let pages=[
        ("Welcome to Lectern",0,"Build a presentation. Keep it yours.\n\n- Edit this demo directly; Undo is always nearby.\n- New starts an empty deck with the Lectern template.\n- Save creates your own named project folder.\n- Help can reopen a fresh copy of this tour.\n- F5 opens presenter mode; Escape returns to editing."),
        ("Text you can work with",0,"Double-click this text and try **bold**, *italic* or `code`.\n\n- A normal bullet\n- [ ] Edit this task marker\n- [x] A completed task\n\nInline math works too: $x^2 + y^2 = 1$."),
        ("Position, resize, arrange",0,"- Drag an object; use its corner to resize.\n- Hold Shift to preserve a text box's proportions.\n- Plain arrows nudge selected objects one slide unit.\n- Choose a reference point for fractional X/Y.\n- Snapping starts on; Alt-drag bypasses it.\n\nSelect the curve to try moving or resizing."),
        ("Mathematics, offline",0,"Use single-dollar math in text: $\\lecternDemoVector{x} \\in \\R^n$.\n\nThis presentation defines the unique macro \\lecternDemoVector.\nOpen Create → Math macros to inspect or change it."),
        ("Themes and text styles",1,"Try Defaults → Theme: Light, Dark, Plum or Sand.\n\n- Select this object and choose a Theme text style.\n- Title / Heading / Body / Caption set color, font and size.\n- Manual changes override individual properties.\n- Reset style overrides reconnects all three.\n- Custom keeps the current appearance and detaches."),
        ("Shared design, one source",1,"- Template & branding changes shared layout and logo.\n- Lectern adds branding; Blank hides decorations.\n- Top roadmap is a second bundled Lectern layout.\n- Create → Sections sets the roadmap and active section.\n- Set the fixed Date in Template & branding.\n\nExisting object boxes stay in place when designs change."),
        ("Figures that stay linked",2,"SVG and single-page PDF examples below are real linked figures.\nSource changes refresh the image without moving its box.\nTry independent Width/Height, then Fit box to image.\nRelink repairs a missing source; PNG and JPEG work too."),
        ("Media, when you choose",2,"Select a video and choose Playback size: Full screen or On slide.\nLectern presentation mode and HTML use the same choice.\nHere MP4 plays on slide; GIF/WebM fill the screen. All start muted.\nHover a poster to play; reveal steps can start playback too."),
        ("Save, reopen, export",3,"- Save stores editable data in a named project folder.\n- Make project copy keeps media with your project.\n- Project ZIP shares an editable copy, including private notes.\n- HTML export embeds fonts, math and playable media.\n- PDF export freezes still pages with media posters.\n- PowerPoint keeps reveals and embedded video; HTML becomes stills.\n- HTML/PDF/PowerPoint exclude private presenter notes.\n\nUse the presentation menu to export this demo."),
        ("Build reusable designs",1,"- Defaults → Theme or Template → New / Edit opens a live preview.\n- Create, import, export and delete custom designs.\n- Drag template components; arrows nudge and Alt bypasses snapping.\n- Undo/Redo stays local until you Save and Apply.\n- Add a presentation background in Template & branding.\n- Bundled designs remain protected; edit a custom copy."),
        ("Reveal at your pace",3,"Assign reveal order groups whole objects into steps.\nAdvance once to reveal both cards below together.\nAdvance again for the final card. No motion or timed effects.\nVideo steps can reveal-and-play; HTML steps can reveal-and-interact."),
        ("HTML figures, offline",2,"This is a self-contained interactive HTML figure with a static poster.\nHover and choose Interact to explore; Escape ends interaction.\nHTML export keeps interaction; PDF uses the companion poster."),
        ("Cite from a local bibliography",3,"A fictional source is cited here \\cite{lecternDemo}.\n\n- Create → Citations searches keys, titles and authors.\n- Link a .bib file for automatic refresh, or keep a project copy.\n- Choose IEEE numbered or APA author–year formatting.\n- Insert citation adds an editable prose command.\n- Generate References lists only cited entries on the final slide."),
        ("Present and share",3,"- F5 opens the audience stage and private presenter console.\n- Notes, next-slide preview and timer stay with the presenter.\n- Space / Right advances through reveal steps, then slides.\n- Pause the timer without ending the presentation.\n- Escape ends presentation mode.\n\nSave your project; export ZIP to edit elsewhere, HTML to interact, PDF for stills, or PowerPoint to share reveals and video."),
    ];
    let cues=[
        "Welcome the audience. This is an editable offline demo. The next-slide preview and these notes stay in the private console.",
        "Demonstrate direct editing before presenting. Explain that task boxes are changed by editing their Markdown markers.",
        "Point out rulers, the nine-point position reference and the selected object's bounds. Shift preserves text-box proportions.",
        "Use the unique lecternDemoVector macro to explain deck-specific definitions. Equation sources remain editable offline.",
        "Explain explicit theme text styles and per-property overrides. A template change does not move existing slide objects.",
        "Show how section assignments determine the current roadmap highlight. Shared branding and numbering are derived.",
        "Explain linked source refresh and Relink. The SVG is self-contained; the PDF has one page.",
        "These short clips are muted. MP4 demonstrates On slide, WebM/GIF Full screen; show Playback size in the inspector. Escape ends the whole native presentation.",
        "Presenter notes stay private in HTML, PDF and PowerPoint. PowerPoint freezes appearance, preserves reveal steps and embeds original videos.",
        "Open a custom design draft to try local Undo/Redo. Saving the draft and applying settings are separate steps.",
        "Advance once for two cards, then again for the third. Whole objects appear together; there are no fades or timed effects.",
        "Choose Interact on hover; keyboard focus also exposes the action. Escape leaves the isolated figure.",
        "The reference is fictional. Switch IEEE to APA in Create → Citations and inspect the derived last slide.",
        "Invite questions. The timer and notes are private; Escape ends the whole presentation.",
    ];
    d.slides=pages.iter().enumerate().map(|(i,(title,section,body))|{
        let prefix=format!("demo-slide-{i}");let mut objects=vec![text(&format!("{prefix}-title"),title,Rect{x:64.0,y:126.0,width:1152.0,height:80.0},TextKind::Title)];
        let r=match i{2=>Rect{x:64.0,y:226.0,width:650.0,height:370.0},3=>Rect{x:64.0,y:226.0,width:1152.0,height:145.0},6|7|10|11=>Rect{x:64.0,y:226.0,width:1152.0,height:170.0},_=>Rect{x:64.0,y:226.0,width:1152.0,height:380.0}};
        objects.push(text(&format!("{prefix}-body"),body,r,TextKind::Body));
        if i==2{objects.push(Element{id:format!("{prefix}-figure"),rect:Rect{x:760.0,y:270.0,width:420.0,height:270.0},content:Content::Figure{asset_id:"demo-curve-svg".into()}});}
        if i==3{objects.push(Element{id:format!("{prefix}-equation"),rect:Rect{x:64.0,y:396.0,width:1152.0,height:190.0},content:Content::Text{text:format!("$$\n{}\n$$\nDouble-click to edit this equation on the slide.",r"\int_{-\infty}^{\infty} e^{-x^2}\,\mathrm{d}x = \sqrt{\pi}"),style:TextStyle{font_size:24.0,color:"role:ink".into(),panel:true,align:Alignment::Center,..Default::default()}}});}
        if i==6{for(j,name)in["demo-curve-svg","demo-figure-pdf"].iter().enumerate(){objects.push(Element{id:format!("{prefix}-figure-{j}"),rect:Rect{x:80.0+j as f64*580.0,y:404.0,width:520.0,height:188.0},content:Content::Figure{asset_id:name.to_string()}});}}
        if i==7{for(j,name)in["gif","mp4","webm"].iter().enumerate(){objects.push(text(&format!("{prefix}-label-{j}"),&name.to_uppercase(),Rect{x:64.0+j as f64*392.0,y:382.0,width:368.0,height:28.0},TextKind::Caption));objects.push(Element{id:format!("{prefix}-video-{j}"),rect:Rect{x:64.0+j as f64*392.0,y:416.0,width:368.0,height:174.0},content:Content::Video{asset_id:format!("demo-video-{name}"),playback:VideoPlayback{placement:if *name=="mp4"{VideoPlacement::Slide}else{VideoPlacement::Fullscreen},..Default::default()}}});}}
        if i==10 {for(j,caption)in["One step","Two objects","Next step"].iter().enumerate(){let mut e=text(&format!("{prefix}-card-{j}"),caption,Rect{x:64.0+j as f64*392.0,y:444.0,width:368.0,height:96.0},TextKind::Heading);if let Content::Text{style,..}=&mut e.content{style.panel=true;style.align=Alignment::Center;}objects.push(e);}}
        if i==11 {objects.push(Element{id:format!("{prefix}-html"),rect:Rect{x:240.0,y:370.0,width:800.0,height:235.0},content:Content::InteractiveHtml{asset_id:"demo-interactive-html".into(),poster_asset_id:"demo-curve-svg".into()}});}
        let appearances=if i==10{vec![RevealStep{objects:(0..2).map(|j|RevealObject{object_id:format!("{prefix}-card-{j}"),play:false,interact:false}).collect()},RevealStep{objects:vec![RevealObject{object_id:format!("{prefix}-card-2"),play:false,interact:false}]}]}else{Vec::new()};
        Slide{appearances,notes:cues[i].into(),id:prefix,title:title.to_string(),section_id:Some(format!("demo-section-{section}")),elements:objects}
    }).collect();
    let mut pages=d.slides.into_iter().map(Some).collect::<Vec<_>>();
    d.slides=[0,1,2,3,4,5,9,6,7,11,10,12,8,13].into_iter().map(|i|pages[i].take().unwrap()).collect();
    d.slides.push(Slide{id:"demo-references".into(),title:"References".into(),notes:"Only the fictional tutorial source is cited; unused records would be excluded.".into(),section_id:Some("demo-section-3".into()),elements:vec![],appearances:vec![]});
    d.bibliography=Some(crate::citations::Bibliography{asset_id:"demo-references-bib".into(),style:Default::default(),entries:crate::citations::parse(include_bytes!("../assets/demo/references.bib")).expect("Valid demo bibliography"),references_slide:Some("demo-references".into())});d
}
