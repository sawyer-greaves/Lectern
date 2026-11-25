use lectern::{customization::*,design_library,model::*,project,object_clipboard::ObjectCopy};
fn dir()->std::path::PathBuf{let p=std::env::temp_dir().join(format!("lectern-help-{}",new_id()));std::fs::create_dir(&p).unwrap();p}
fn theme()->Palette{let Imported::Palette(p)=decode(include_bytes!("../examples/customization/palette.starter.json")).unwrap()else{panic!()};p}
#[test]
fn theme_versions_fonts_sizes_and_fixed_role_keys_are_validated(){
 let source=include_str!("../examples/customization/palette.starter.json");assert!(decode(source.replacen(r#""title": {"#,r#""title":{"font_family":null,"font_size":99,"color_role":"ink"},"title": {"#,1).as_bytes()).is_err());
 let p=theme();assert_eq!(p.version,2);p.validate().unwrap();decode(include_bytes!("../examples/customization/copper-ink.palette.json")).unwrap();
 let mut invalid=p.clone();invalid.version=1;assert!(invalid.validate().is_err());invalid=p.clone();invalid.text_styles.get_mut("title").unwrap().font_family=Some("/tmp/a.ttf".into());assert!(invalid.validate().is_err());
 invalid=p.clone();invalid.text_styles.get_mut("body").unwrap().font_size=0.0;assert!(invalid.validate().is_err());invalid=p.clone();invalid.text_styles.remove("caption");assert!(invalid.validate().is_err());
 invalid=p;invalid.text_styles.get_mut("heading").unwrap().color_role="url(evil)".into();assert!(invalid.validate().is_err());
}
#[test]
fn text_defaults_inherit_explicitly_and_overrides_do_not_depend_on_equal_colors(){
 let mut d=Deck::blank();let mut p=theme();p.text_styles.get_mut("title").unwrap().font_family=Some("DejaVu Serif".into());d.theme_id=p.id.clone();d.designs.palettes.push(p);
 let original=TextStyle{color:"#223a3c".into(),font_size:21.0,..Default::default()};let mut bound=apply_text_preset(&d,&original,Some(TextKind::Title));assert_eq!(resolved_text_style(&d,&bound).font_size,48.0);assert_eq!(resolved_text_style(&d,&bound).font_family.as_deref(),Some("DejaVu Serif"));
 bound.font_size=48.0;bound.preset_overrides.font_size=true;bound.color="#223a3c".into();bound.preset_overrides.color=true;
 let p=d.designs.palettes.first_mut().unwrap();p.text_styles.get_mut("title").unwrap().font_size=64.0;p.text_styles.get_mut("title").unwrap().font_family=Some("DejaVu Sans".into());p.colors.insert("ink".into(),"#abcdef".into());
 let effective=resolved_text_style(&d,&bound);assert_eq!(effective.font_size,48.0);assert_eq!(effective.color,"#223a3c");assert_eq!(effective.font_family.as_deref(),Some("DejaVu Sans"));assert_eq!(resolved_text_style(&d,&original),original);
 let reset=apply_text_preset(&d,&bound,Some(TextKind::Title));assert_eq!(reset.font_size,64.0);assert_eq!(reset.color,"role:ink");assert_eq!(reset.preset_overrides,Default::default());let detached=apply_text_preset(&d,&reset,None);assert_eq!(detached.font_size,64.0);assert_eq!(detached.preset,None);
 d.slides[0].elements.push(Element{id:new_id(),rect:Rect{x:64.0,y:150.0,width:1000.0,height:140.0},content:Content::Text{text:"A styled title".into(),style:reset}});assert_eq!(project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),d);
}
#[test]
fn dark_roles_and_cross_project_copy_preserve_actual_appearance(){
 let mut d=Deck::blank();d.theme_id="lectern-dark".into();d.validate().unwrap();assert_eq!(color(&d,"paper"),"#182b2d");assert_eq!(color(&d,"ink"),"#edf3f0");assert!(DARK_COLORS.iter().all(|c|valid_color(c)));
 let mut e=new_element(&d,false);if let Content::Text{style,..}=&mut e.content{*style=apply_text_preset(&d,style,Some(TextKind::Heading));}d.slides[0].elements.push(e.clone());
 let copy=ObjectCopy::capture(&d,&e,None).unwrap();let mut dest=Deck::blank();let(op,_)=copy.prepare(&dest,&dest.slides[0].id,None,1).unwrap();dest.apply(op).unwrap();let Content::Text{style,..}=&dest.slides[0].elements[0].content else{panic!()};assert_eq!(style.color,"#edf3f0");assert_eq!(style.font_size,32.0);assert_eq!(style.preset,None);
 // Named fonts/sizes from the source theme are frozen when crossing projects.
 let mut p=theme();p.text_styles.get_mut("heading").unwrap().font_family=Some("DejaVu Serif".into());p.text_styles.get_mut("heading").unwrap().font_size=40.0;d.theme_id=p.id.clone();d.designs.palettes.push(p);
 let c=ObjectCopy::capture(&d,&e,None).unwrap();let(op,_)=c.prepare(&dest,&dest.slides[0].id,None,1).unwrap();dest.apply(op).unwrap();let Content::Text{style,..}=&dest.slides[0].elements[1].content else{panic!()};assert_eq!(style.font_family.as_deref(),Some("DejaVu Serif"));assert_eq!(style.font_size,40.0);
}
#[test]
fn personal_library_survives_reload_merges_and_preserves_files_on_errors(){
 let root=dir();let path=root.join("designs.json");let p=theme();assert_eq!(design_library::load(&path).unwrap(),Designs::default());design_library::remember(&path,vec![Imported::Palette(p.clone())]).unwrap();
 let first=std::fs::read(&path).unwrap();design_library::remember(&path,vec![Imported::Palette(p.clone())]).unwrap();assert_eq!(std::fs::read(&path).unwrap(),first);
 let mut t=p.clone();t.id="another-theme".into();design_library::remember(&path,vec![Imported::Palette(t)]).unwrap();assert_eq!(design_library::load(&path).unwrap().palettes.len(),2);
 let mut conflict=p;conflict.name="different".into();let previous=std::fs::read(&path).unwrap();assert!(design_library::remember(&path,vec![Imported::Palette(conflict)]).is_err());assert_eq!(std::fs::read(&path).unwrap(),previous);
 let link=root.join("linked.json");std::os::unix::fs::symlink(&path,&link).unwrap();assert!(design_library::load(&link).is_err());std::fs::write(&path,b"corrupt library").unwrap();assert!(design_library::remember(&path,vec![Imported::Palette(theme())]).is_err());assert_eq!(std::fs::read(&path).unwrap(),b"corrupt library");
}
#[test]
fn catalog_keeps_project_versions_and_kit_is_bundled_and_never_overwrites(){
 let mut local=Designs::default();local.import(Imported::Palette(theme())).unwrap();let mut global=local.clone();global.palettes[0].name="Other version".into();let (catalog,conflict)=design_library::catalog(&local,&global);assert!(conflict);assert_eq!(catalog,local);
 let root=dir();let first=lectern::help::save_kit(&root).unwrap();let second=lectern::help::save_kit(&root).unwrap();assert_ne!(first,second);for(name,bytes)in lectern::help::KIT{assert_eq!(std::fs::read(first.join(name)).unwrap(),bytes);}assert!(lectern::help::GUIDE.contains("text_styles"));decode(&std::fs::read(first.join("palette.starter.json")).unwrap()).unwrap();decode(&std::fs::read(first.join("template.starter.json")).unwrap()).unwrap();
}
#[test]
fn demo_sources_and_editable_model_are_offline_and_repeatable(){
 let root=dir();let d=lectern::demo::prepare(&root).unwrap();assert_eq!(d.slides.len(),15);d.validate().unwrap();for a in &d.assets{assert!(lectern::figures::resolve(a,None).unwrap().is_file());}let second=lectern::demo::prepare(&root).unwrap();assert_eq!(d.slides,second.slides);
 assert_eq!(project::decode(&serde_json::to_vec(&d).unwrap()).unwrap(),d);std::fs::write(root.join("logo.svg"),b"user content").unwrap();assert!(lectern::demo::prepare(&root).is_err());assert_eq!(std::fs::read(root.join("logo.svg")).unwrap(),b"user content");
}
#[test]
fn portable_exports_embed_resolved_named_style_fonts(){
 let mut d=Deck::blank();d.default_font="DejaVu Sans".into();let p=theme();d.theme_id=p.id.clone();d.designs.palettes.push(p);let mut e=new_element(&d,false);if let Content::Text{style,..}=&mut e.content{*style=apply_text_preset(&d,style,Some(TextKind::Title));}d.slides[0].elements.push(e);d.designs.palettes[0].text_styles.get_mut("title").unwrap().font_family=Some("DejaVu Serif".into());
 let snapshot=lectern::export::Snapshot::freeze(&d,None).unwrap();for pdf in [false,true]{let html=snapshot.html(pdf).unwrap();assert!(html.contains("font-family:&quot;DejaVu Serif&quot;"));assert!(html.contains("font-family:\"DejaVu Serif\""));}
}
#[test]
fn legacy_schema_three_typography_does_not_gain_a_text_style_binding(){
 let mut expected=Deck::blank();let mut e=new_element(&expected,false);if let Content::Text{style,..}=&mut e.content{style.color="#223a3c".into();style.font_family=Some("DejaVu Serif".into());style.font_size=21.0;}expected.slides[0].elements.push(e);
 let mut value=serde_json::to_value(&expected).unwrap();value["schema_version"]=3.into();let loaded=project::decode(&serde_json::to_vec(&value).unwrap()).unwrap();assert_eq!(loaded,expected);
 let(text,headings)=lectern::help::display_guide();assert!(!text.starts_with('#'));assert!(!headings.is_empty());assert!(text.contains("**bold**"));
}
#[test]
fn busy_library_refuses_a_write_and_keeps_the_previous_catalog(){
 let root=dir();let path=root.join("designs.json");design_library::remember(&path,vec![Imported::Palette(theme())]).unwrap();let old=std::fs::read(&path).unwrap();let lock=std::fs::OpenOptions::new().read(true).write(true).open(root.join(".designs.lock")).unwrap();lock.try_lock().unwrap();assert!(design_library::remember(&path,vec![Imported::Palette(theme())]).is_err());assert_eq!(std::fs::read(&path).unwrap(),old);lock.unlock().unwrap();
}

#[test]
fn bundled_designs_are_portable_and_saved_definitions_win_collisions(){
 let bundled=bundled_designs();bundled.validate().unwrap();assert_eq!(bundled.palettes.len(),6);assert_eq!(bundled.templates.len(),2);
 let (catalog,conflict)=design_library::selection_catalog(&Designs::default(),&Designs::default());assert!(!conflict);assert_eq!(catalog,bundled);
 for palette in &bundled.palettes {
  let mut d=Deck::blank();d.default_font="DejaVu Sans".into();let original=d.clone();d.designs.import(Imported::Palette(palette.clone())).unwrap();d.designs.import(Imported::Template(bundled.templates[0].clone())).unwrap();d.theme_id=palette.id.clone();d.template.id=bundled.templates[0].id.clone();
  let mut e=new_element(&d,false);assert_eq!(e.rect.width,1280.0*0.52);if let Content::Text{style,..}=&mut e.content{*style=apply_text_preset(&d,style,Some(TextKind::Heading));}d.slides[0].elements.push(e.clone());d.validate().unwrap();
  let loaded=project::decode(&serde_json::to_vec(&d).unwrap()).unwrap();assert_eq!(loaded,d);assert_eq!(color(&loaded,"paper"),palette.colors["paper"]);
  let snapshot=lectern::export::Snapshot::freeze(&loaded,None).unwrap();for pdf in [false,true]{let html=snapshot.html(pdf).unwrap();assert!(html.contains(&palette.colors["paper"]));assert!(html.contains(&palette.colors[&palette.text_styles["heading"].color_role]));}
  let copy=ObjectCopy::capture(&loaded,&e,None).unwrap();let mut dest=original;dest.id=new_id();let(op,_)=copy.prepare(&dest,&dest.slides[0].id,None,1).unwrap();dest.apply(op).unwrap();let Content::Text{style,..}=&dest.slides[0].elements[0].content else{panic!()};assert_eq!(style.color,palette.colors[&palette.text_styles["heading"].color_role]);
 }
 let mut saved=bundled.clone();saved.palettes[0].colors.insert("paper".into(),"#abcdef".into());saved.templates[0].name="My existing layout".into();
 let(all,conflict)=design_library::selection_catalog(&saved,&Designs::default());assert!(!conflict);assert_eq!(all,saved);
 let(all,conflict)=design_library::selection_catalog(&Designs::default(),&saved);assert!(!conflict);assert_eq!(all,saved);
 assert_eq!(Deck::blank().theme_id,"lectern-default");assert_eq!(Deck::blank().template.id,"academic");
}

#[test]
fn refreshed_default_and_top_roadmap_keep_branding_derived_and_portable(){
 use lectern::customization::ComponentKind as K;
 let mut d=Deck::blank();d.default_font="DejaVu Sans".into();assert_eq!(d.template.id,"academic");
 d.title="An editable talk".into();d.template.date="November 2026".into();
 let t=layout(&d).unwrap();assert_eq!(t.name,"Lectern");assert!(Imported::Template(t.clone()).is_bundled());
 let parts=t.placements.as_ref().unwrap();assert!(!parts.iter().any(|p|p.kind==K::Section));
 for kind in [K::Title,K::Date,K::Logo,K::Roadmap]{assert!(parts.iter().any(|p|p.kind==kind));}
 let html=lectern::render::document(&d,0).unwrap();assert!(html.contains("An editable talk"));assert!(html.contains("November 2026"));assert!(html.contains(lectern::render::DEFAULT_LOGO_URI));
 assert!(d.assets.is_empty()); // Default artwork requires no user source or absolute path.
 let top=bundled_designs().templates.into_iter().find(|t|t.id=="lectern-top-roadmap").unwrap();
 let p=top.placements.as_ref().unwrap();let roadmap=p.iter().find(|p|p.kind==K::Roadmap).unwrap();
 for kind in [K::Logo,K::Institution,K::Date]{let header=p.iter().find(|p|p.kind==kind).unwrap();assert!(roadmap.rect.y+roadmap.rect.height<=header.rect.y);}
 d.template.id=top.id.clone();d.designs.templates.push(top);
 let stored=project::decode(&serde_json::to_vec(&d).unwrap()).unwrap();assert_eq!(stored,d);
 let export=lectern::export::Snapshot::freeze(&stored,None).unwrap().html(false).unwrap();assert!(export.contains("default-app-logo"));assert!(export.contains("data:image/svg+xml;base64,"));assert!(!export.contains(lectern::render::DEFAULT_LOGO_URI));
}

#[test]
fn demo_demonstrates_real_reveals_html_and_cited_only_references(){
 let root=dir();let mut d=lectern::demo::prepare(&root).unwrap();d.default_font="DejaVu Sans".into();
 assert_eq!(std::fs::read(root.join("logo.svg")).unwrap(),include_bytes!("../assets/icons/candidates/podium-contrasting-edge.svg"));
 assert!(d.slides.iter().any(|s|s.appearances.iter().any(|step|step.objects.len()==2)));
 assert!(d.slides.iter().flat_map(|s|&s.elements).any(|e|matches!(e.content,Content::InteractiveHtml{..})));
 let context=lectern::citations::Context::new(&d,None);context.strict().unwrap();assert_eq!(context.references().len(),1);
 assert_eq!(d.bibliography.as_ref().unwrap().references_slide.as_ref(),Some(&d.slides.last().unwrap().id));
 let html=lectern::export::Snapshot::freeze(&d,None).unwrap().html(false).unwrap();assert!(html.contains("A Local First Presentation Workflow"));assert!(!html.contains("Only the fictional tutorial source is cited"));
}
