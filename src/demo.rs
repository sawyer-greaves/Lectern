//! An editable offline tutorial, built from the same structured model as user decks.
use std::{fs::{self,OpenOptions},io::Write,path::{Path,PathBuf}};
use crate::model::*;
pub const MEDIA:[(&str,&[u8]);6]=[
    ("logo.svg",include_bytes!("../assets/demo/logo.svg")),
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
    let mut d=Deck::blank();d.title="Welcome to Lectern".into();d.template.id="academic".into();d.template.institution="LECTERN · LEARN BY DOING".into();d.template.department="Editable demo · Help opens a fresh copy".into();
    d.sections=["Getting started","Design","Media","Sharing"].iter().enumerate().map(|(i,name)|Section{id:format!("demo-section-{i}"),title:name.to_string()}).collect();
    for(name,_)in MEDIA{d.assets.push(LinkedAsset{id:format!("demo-{}",name.replace('.',"-")),media_type:if name.ends_with("svg"){MediaType::Svg}else if name.ends_with("pdf"){MediaType::Pdf}else if name.ends_with("gif"){MediaType::Gif}else if name.ends_with("mp4"){MediaType::Mp4}else{MediaType::Webm},source:AssetSource::External{path:root.join(name).to_string_lossy().into_owned()}});}
    d.template.logo_asset_id=Some("demo-logo-svg".into());d.math_macros.insert("\\lecternDemoVector".into(),"\\mathbf{#1}".into());
    let pages=[
        ("Welcome to Lectern",0,"Build a presentation. Keep it yours.\n\n- Edit this demo directly; Undo is always nearby.\n- New starts a blank presentation.\n- Save creates your own named project folder.\n- Help can reopen a fresh copy of this tour.\n- F5 opens presenter mode; Escape returns to editing."),
        ("Text you can work with",0,"Double-click this text and try **bold**, *italic* or `code`.\n\n- A normal bullet\n- [ ] Edit this task marker\n- [x] A completed task\n\nInline math works too: $x^2 + y^2 = 1$."),
        ("Position, resize, arrange",0,"- Drag an object; use its corner to resize.\n- Hold Shift to preserve a text box's proportions.\n- Plain arrows nudge selected objects one slide unit.\n- Inspector X/Y describe the fractional center.\n- Arrange changes stacking; Undo restores it.\n\nSelect the curve to try moving or resizing."),
        ("Mathematics, offline",0,"Use single-dollar math in text: $\\lecternDemoVector{x} \\in \\R^n$.\n\nThis presentation defines the unique macro \\lecternDemoVector.\nOpen Defaults → Math macros to inspect or change it."),
        ("Themes and text styles",1,"Try Defaults → Theme → Lectern Dark, then return to Light.\n\n- Select this object and choose a Theme text style.\n- Title / Heading / Body / Caption set color, font and size.\n- Manual changes override individual properties.\n- Reset style overrides reconnects all three.\n- Custom keeps the current appearance and detaches."),
        ("Shared design, one source",1,"- Template & branding changes shared layout and logo.\n- Blank hides decorations; Academic brings them back.\n- Sections names and orders the roadmap above the footer.\n- Slide section chooses which step is highlighted.\n- Duplicate/reorder slides: numbering stays derived.\n\nExisting object boxes stay in place when designs change."),
        ("Figures that stay linked",2,"SVG and single-page PDF examples below are real linked figures.\nSource changes refresh the image without moving its box.\nTry independent Width/Height, then Fit box to image.\nRelink repairs a missing source; PNG and JPEG work too."),
        ("Media, when you choose",2,"Select a poster, then Preview. These tiny color-test clips start muted.\nClose or Escape stops preview and returns to editing.\nMP4/WebM offer playback controls; GIF uses its own timing."),
        ("Save, reopen, export",3,"- Save stores editable data in a named project folder.\n- Make project copy keeps media with your project.\n- Project ZIP shares an editable copy, including private notes.\n- HTML export embeds fonts, math and playable media.\n- PDF export freezes still pages with media posters.\n- HTML/PDF exclude your private presenter notes.\n\nUse the presentation menu to export this demo."),
        ("Make the next deck your own",3,"- Help → Help & authoring guide offers a saveable authoring kit.\n- Edit copies yourself, or send all three files to an AI.\n- Import themes/templates, then Apply to remember them.\n- They remain available in new presentations after restart.\n- Save embeds the current project's definitions as well.\n\nTry your own content next. You can always reopen this tour."),
    ];
    let cues=[
        "Welcome the audience. This is an editable offline demo. The next-slide preview and these notes stay in the private console.",
        "Demonstrate direct editing before presenting. Explain that task boxes are changed by editing their Markdown markers.",
        "Point out rulers, fractional centers and the selected object's bounds. Shift preserves text-box proportions.",
        "Use the unique lecternDemoVector macro to explain deck-specific definitions. Equation sources remain editable offline.",
        "Explain explicit theme text styles and per-property overrides. A template change does not move existing slide objects.",
        "Show how section assignments determine the current roadmap highlight. Shared branding and numbering are derived.",
        "Explain linked source refresh and Relink. The SVG is self-contained; the PDF has one page.",
        "These short media examples are muted. Use playback controls to demonstrate; Escape ends the entire app presentation.",
        "Presenter notes are stored with the project and omitted from both HTML and PDF. Export formats otherwise stay unchanged.",
        "Invite questions. Remind the audience about the offline authoring kit. End presentation with Escape or the visible End button.",
    ];
    d.slides=pages.iter().enumerate().map(|(i,(title,section,body))|{
        let prefix=format!("demo-slide-{i}");let mut objects=vec![text(&format!("{prefix}-title"),title,Rect{x:64.0,y:126.0,width:1152.0,height:80.0},TextKind::Title)];
        let r=match i{2=>Rect{x:64.0,y:226.0,width:650.0,height:370.0},3=>Rect{x:64.0,y:226.0,width:1152.0,height:145.0},6|7=>Rect{x:64.0,y:226.0,width:1152.0,height:170.0},_=>Rect{x:64.0,y:226.0,width:1152.0,height:380.0}};
        objects.push(text(&format!("{prefix}-body"),body,r,TextKind::Body));
        if i==2{objects.push(Element{id:format!("{prefix}-figure"),rect:Rect{x:760.0,y:270.0,width:420.0,height:270.0},content:Content::Figure{asset_id:"demo-curve-svg".into()}});}
        if i==3{objects.push(Element{id:format!("{prefix}-equation"),rect:Rect{x:64.0,y:396.0,width:1152.0,height:190.0},content:Content::Text{text:format!("$$\n{}\n$$\nDouble-click to edit this equation on the slide.",r"\int_{-\infty}^{\infty} e^{-x^2}\,\mathrm{d}x = \sqrt{\pi}"),style:TextStyle{font_size:24.0,color:"role:ink".into(),panel:true,align:Alignment::Center,..Default::default()}}});}
        if i==6{for(j,name)in["demo-curve-svg","demo-figure-pdf"].iter().enumerate(){objects.push(Element{id:format!("{prefix}-figure-{j}"),rect:Rect{x:80.0+j as f64*580.0,y:404.0,width:520.0,height:188.0},content:Content::Figure{asset_id:name.to_string()}});}}
        if i==7{for(j,name)in["gif","mp4","webm"].iter().enumerate(){objects.push(text(&format!("{prefix}-label-{j}"),&name.to_uppercase(),Rect{x:64.0+j as f64*392.0,y:382.0,width:368.0,height:28.0},TextKind::Caption));objects.push(Element{id:format!("{prefix}-video-{j}"),rect:Rect{x:64.0+j as f64*392.0,y:416.0,width:368.0,height:174.0},content:Content::Video{asset_id:format!("demo-video-{name}"),playback:Default::default()}});}}
        Slide{appearances:Vec::new(),notes:cues[i].into(),id:prefix,title:title.to_string(),section_id:Some(format!("demo-section-{section}")),elements:objects}
    }).collect();d
}
