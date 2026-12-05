//! HTML is a derived view of validated Rust data; it is never the document.
use std::fmt::Write;
use crate::model::{Alignment, Content, Deck};

fn alignment(value: Alignment) -> &'static str { match value { Alignment::Left => "left", Alignment::Center => "center", Alignment::Right => "right" } }

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&#39;")
}

/// Deliberately small syntax: **bold**, *italic*, `code`, $math$, and newlines.
/// Raw HTML and links stay literal. Unmatched delimiters stay literal too.
pub(crate) fn inline_citations(source:&str,citations:Option<&crate::citations::Context>)->String{inline_at_depth(source,0,citations)}
pub(crate) fn math_end(source: &str) -> Option<usize> {
    source.char_indices().find(|(i, ch)| *ch == '$'
        && source[..*i].bytes().rev().take_while(|ch| *ch == b'\\').count() % 2 == 0)
        .map(|(i, _)| i).filter(|end| *end > 0 && !source[..*end].contains('\n') && !source[*end..].starts_with("$$"))
}
fn closing_marker(source: &str, marker: &str) -> Option<usize> {
    if marker == "`" { return source.find(marker); }
    let mut offset = 0;
    while offset < source.len() {
        let rest = &source[offset..];
        if rest.starts_with(marker) { return Some(offset); }
        let skip = if rest.starts_with("\\$") || rest.starts_with("$$") { Some(2) }
            else if let Some(after) = rest.strip_prefix('$') { math_end(after).map(|end| end+2) }
            else if let Some(after) = rest.strip_prefix('`') { after.find('`').map(|end| end+2) }
            else { None };
        offset += skip.unwrap_or_else(|| rest.chars().next().unwrap().len_utf8());
    }
    None
}
fn inline_at_depth(source: &str, depth: usize,citations:Option<&crate::citations::Context>) -> String {
    if depth > 8 { return escape(source); }
    let mut result = String::new();
    let mut rest = source;
    while !rest.is_empty() {
        if rest.starts_with("\\\\") {result.push_str("\\\\");rest=&rest[2..];continue;}
        if let (Some(context),Some((n,keys)))=(citations,crate::citations::token(rest)) {
            let missing=keys.iter().any(|k|context.missing.contains(k));
            result.push_str(&format!("<span class=\"citation{}\" title=\"{}\">{}</span>",if missing{" citation-missing"}else{""},escape(&keys.join(", ")),escape(&context.label(&keys))));rest=&rest[n..];continue;
        }

        if rest.starts_with("\\$") {
            result.push('$'); rest = &rest[2..]; continue;
        }
        if rest.starts_with("$$") {
            result.push_str("$$"); rest = &rest[2..]; continue;
        }
        if let Some(after) = rest.strip_prefix('$') {
            if let Some(end) = math_end(after) {
                result.push_str(&format!("<span class=\"inline-math\" data-equation=\"{}\" data-display=\"false\"></span>", escape(&after[..end])));
                rest = &after[end+1..]; continue;
            }
        }
        let marker = ["***", "**", "*", "`"].into_iter().find(|marker| rest.starts_with(marker));
        if let Some(marker) = marker {
            if let Some(end) = closing_marker(&rest[marker.len()..], marker).filter(|end| *end > 0) {
                let content = &rest[marker.len()..marker.len() + end];
                let tag = match marker { "**" | "***" => "strong", "*" => "em", _ => "code" };
                let content = if marker == "`" { escape(content) } else { inline_at_depth(content, depth+1,citations) };
                if marker == "***" { result.push_str(&format!("<strong><em>{content}</em></strong>")); }
                else { result.push_str(&format!("<{tag}>{content}</{tag}>")); }
                rest = &rest[marker.len() * 2 + end..];
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        result.push_str(&escape(&ch.to_string()));
        rest = &rest[ch.len_utf8()..];
    }
    result
}

/// Flat unordered lists and non-interactive task lists; all content is escaped.
pub fn markdown(source: &str) -> String { crate::rich_text::render(source) }

pub(crate) fn markdown_flat_citations(source:&str,citations:Option<&crate::citations::Context>)->String {
    if !source.lines().any(|line| line.starts_with("- ") || line.starts_with("* ")) {
        return inline_citations(source,citations);
    }
    let mut output = String::new();
    let mut list = false;
    for line in source.split('\n') {
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if !list { output.push_str("<ul class=\"text-list\">"); list = true; }
            let task = item.strip_prefix("[ ] ").map(|text| (false, text))
                .or_else(|| item.strip_prefix("[x] ").or_else(|| item.strip_prefix("[X] ")).map(|text| (true, text)));
            if let Some((checked, text)) = task {
                output.push_str(&format!("<li class=\"task-item\"><span class=\"task-check\" role=\"checkbox\" aria-checked=\"{checked}\" aria-disabled=\"true\">{}</span><span>{}</span></li>",
                    if checked { "☑" } else { "☐" }, inline_citations(text,citations)));
            } else { output.push_str(&format!("<li>{}</li>", inline_citations(item,citations))); }
        } else {
            if list { output.push_str("</ul>"); list = false; }
            output.push_str(&format!("<div class=\"text-line\">{}</div>", inline_citations(line,citations)));
        }
    }
    if list { output.push_str("</ul>"); }
    output
}

pub fn document(deck: &Deck, index: usize) -> Option<String> {
    document_with_figures(deck,index,&crate::figures::Views::new())
}

pub fn document_with_figures(deck: &Deck, index: usize, figures: &crate::figures::Views) -> Option<String> {
    let body=slide_body(deck,index,figures)?;
    Some(include_str!("../assets/stage/index.html").replace("{{content}}", &body))
}

/// Shared content renderer for the editor and frozen exports.
pub fn slide_body(deck: &Deck, index: usize, figures: &crate::figures::Views) -> Option<String> {
    deck.validate().ok()?;
    let slide = deck.slides.get(index)?;
    let citations=crate::citations::Context::new(deck,crate::citations::resolved(deck,figures));
    let reveal_steps=slide.appearances.len();
    let macros = escape(&serde_json::to_string(&deck.math_macros).ok()?);
    let mut body = format!("<article class=\"slide\" data-reveal-steps=\"{reveal_steps}\" aria-label=\"{}\" data-macros=\"{macros}\" data-width=\"{}\" data-height=\"{}\" style=\"width:{}px;height:{}px;font-family:&quot;{}&quot;,sans-serif\">",
        escape(&slide.title), deck.dimensions.width, deck.dimensions.height, deck.dimensions.width, deck.dimensions.height, escape(&deck.default_font));
    // Values enter CSS only after model validation (fixed role names and hex colors).
    let mut vars=crate::customization::ROLES.iter().map(|r|format!("--{}:{};",r.replace('_',"-"),crate::customization::color(deck,r))).collect::<String>();
    if deck.theme_id!="lectern-default" {vars.push_str("--footer-color:var(--muted);--caption-color:var(--muted);--past-line:var(--accent);--current-surface:var(--surface);--grid-color:var(--divider);--axis-color:var(--muted);--area-color:var(--accent);--task-empty:var(--paper);");}
    if crate::customization::layout(deck).is_some(){vars.push_str("--stripe-width:0px;");}
    body=body.replace("style=\"width:",&format!("style=\"{vars}width:"));
    if let Some(id)=&deck.template.background_asset_id {
        if let Some(image)=figures.get(id).and_then(|v|v.image.as_ref()) {
            body.push_str(&format!("<img class=\"slide-background\" style=\"position:absolute;inset:0;width:100%;height:100%;object-fit:cover;pointer-events:none\" src=\"lectern://app/figures/asset-{}/{}.png\" alt=\"\">",escape(id),escape(&image.revision)));
        } else if figures.get(id).is_some_and(|v|!v.message.is_empty()) {
            body.push_str("<div class=\"figure-placeholder\" style=\"position:absolute;inset:0;pointer-events:none\">Background unavailable. Choose / relink background in Template.</div>");
        }
    }
    let labels=serde_json::to_string(&crate::citations::labels_for(deck,&citations)).ok()?;
    body=body.replacen("data-reveal-steps=",&format!("data-citation-labels=\"{}\" data-reveal-steps=",escape(&labels)),1);
    let layout=crate::customization::layout(deck);
    let component_style=|r:crate::model::Rect,size:f64,role:&str|format!("left:{}%;top:{}%;width:{}%;height:{}%;right:auto;bottom:auto;font-size:{size}px;color:{};",r.x*100.0,r.y*100.0,r.width*100.0,r.height*100.0,crate::customization::color(deck,role));
    if let Some(parts)=layout.and_then(|t|t.placements.as_ref()) {
        body.push_str(&visual_components(deck,index,figures,parts));
    } else if deck.template.id == "academic" || layout.is_some() {
        let section = deck.sections.iter().find(|section| Some(&section.id) == slide.section_id.as_ref())
            .map(|section| section.title.as_str()).unwrap_or("");
        let brand = if deck.template.institution.is_empty() { "LECTERN" } else { &deck.template.institution };
        let logo = deck.template.logo_asset_id.as_ref().map(|id| {
            if let Some(image) = figures.get(id).and_then(|view| view.image.as_ref()) {
                format!("<img class=\"template-logo\" src=\"lectern://app/figures/asset-{}/{}.png\" alt=\"Institution logo\">", escape(id), escape(&image.revision))
            } else {
                let message = figures.get(id).map(|view| view.message.as_str()).unwrap_or("Loading logo…");
                format!("<span class=\"logo-placeholder\" title=\"{}\">Logo unavailable</span>", escape(message))
            }
        }).unwrap_or_else(|| format!("<span style=\"display:block;flex:none;width:var(--logo-width,48px);height:var(--logo-height,40px)\">{}</span>",default_logo()));
        let header_style=layout.map(|t|{let h=&t.shared_components.header;let header_color=crate::customization::color(deck,&h.color_role);format!("{}padding-bottom:0;border-color:{};--header-font:{}px;--header-color:{header_color};--logo-width:{}px;--logo-height:{}px;{}",component_style(h.rect,h.font_size,&h.color_role),crate::customization::color(deck,&h.divider_role),h.font_size,h.logo_size.width*deck.dimensions.width as f64,h.logo_size.height*deck.dimensions.height as f64,if h.visible {""}else{"display:none;"})}).unwrap_or_default();
        let footer_style=layout.map(|t|{let f=&t.shared_components.footer;format!("{}{}",component_style(f.rect,f.font_size,&f.color_role),if f.visible {""}else{"display:none;"})}).unwrap_or_default();
        write!(body, "<header style=\"{header_style}\" class=\"slide-header\"><span class=\"wordmark\">{logo}<span>{}</span></span><span class=\"section\">{}</span></header>", escape(brand), escape(section)).ok()?;
        write!(body, "<footer style=\"{footer_style}\" class=\"slide-footer\"><span class=\"department\">{}</span><span>{:02} / {:02}</span></footer>",
            escape(&deck.template.department), index + 1, deck.slides.len()).ok()?;
        if !deck.sections.is_empty() {
            let roadmap_style=layout.map(|t|{let r=&t.shared_components.roadmap;let past=crate::customization::color(deck,&r.past_color_role);format!("{}--past:{past};--past-line:{past};--future-line:var(--future);--current:{};--future:{};--roadmap-font:{}px;{}",component_style(r.rect,r.font_size,&r.future_color_role),crate::customization::color(deck,&r.current_color_role),crate::customization::color(deck,&r.future_color_role),r.font_size,if r.visible {""}else{"display:none;"})}).unwrap_or_default();
            write!(body,"<nav style=\"{roadmap_style}\" class=\"roadmap\" aria-label=\"Section roadmap\">").ok()?;
            let current = deck.sections.iter().position(|section| Some(&section.id) == slide.section_id.as_ref());
            for (position, section) in deck.sections.iter().enumerate() {
                let state = match current { Some(index) if position < index => "past", Some(index) if position == index => "current", _ => "future" };
                write!(body, "<span class=\"roadmap-section {state}\"{}>{}</span>",
                    if state == "current" { " aria-current=\"step\"" } else { "" }, escape(&section.title)).ok()?;
            }
            body.push_str("</nav>");
        }
    }
    if deck.bibliography.as_ref().and_then(|b|b.references_slide.as_ref())==Some(&slide.id) {
        let area=layout.map(|t|t.content_area).unwrap_or(crate::model::Rect{x:0.08,y:0.18,width:0.84,height:0.68});
        write!(body,"<section class=\"references-slide\" style=\"left:{}%;top:{}%;width:{}%;height:{}%\"><h1>References</h1><div class=\"reference-list\">",area.x*100.0,area.y*100.0,area.width*100.0,area.height*100.0).ok()?;
        let refs=citations.references();if refs.is_empty(){body.push_str("<p>No cited references yet.</p>");}
        for (label,reference) in refs {write!(body,"<p class=\"reference-entry\"><span class=\"reference-number\">{}</span><span>{reference}</span></p>",escape(&label)).ok()?;}
        body.push_str("</div></section>");
    }
    let appearances:std::collections::BTreeMap<_,_>=slide.appearances.iter().enumerate().flat_map(|(n,step)|step.objects.iter().map(move |r|(&r.object_id,(n+1,r.play,r.interact)))).collect();
    for element in &slide.elements {
        let r = element.rect;
        let appearance=appearances.get(&element.id).map(|(n,play,interact)|format!(" data-appearance=\"{n}\" data-reveal-play=\"{play}\" data-reveal-interact=\"{interact}\"")).unwrap_or_default();
        write!(body, "<div class=\"element\"{appearance} data-id=\"{}\" data-rect=\"{},{},{},{}\" style=\"left:{}px;top:{}px;width:{}px;height:{}px\">",
            escape(&element.id), r.x, r.y, r.width, r.height, r.x, r.y, r.width, r.height).ok()?;
        match &element.content {
            Content::Text { text, style } => {
                let style=crate::customization::resolved_text_style(deck,style);
                let align = alignment(style.align);
                write!(body, "<div class=\"text-element rich-text\" data-source=\"{}\" style=\"--code-font:&quot;{}&quot;,monospace;{}font-family:&quot;{}&quot;,sans-serif;font-size:{}px;font-weight:{};color:{};line-height:{};letter-spacing:{}px;text-align:{align};font-style:{}\">{}</div>",
                    escape(text), escape(style.code_font_family.as_deref().unwrap_or(&deck.default_code_font)), if style.panel {format!("padding:16px;border:1px solid var(--surface-border);border-radius:14px;background:{};",if crate::model::valid_color(&style.background_role){&style.background_role}else{crate::customization::color(deck,&style.background_role)})}else{String::new()}, escape(style.font_family.as_deref().unwrap_or(&deck.default_font)), style.font_size, style.weight, crate::customization::paint(deck,&style.color), style.line_height, style.letter_spacing,
                    if style.italic { "italic" } else { "normal" }, crate::rich_text::render_citations(text,Some(&citations))).ok()?;
            }
            Content::Math { latex, caption, style } => {
                write!(body, "<section class=\"math-element {}\" style=\"color:{};text-align:{};background-color:{}\"><div data-equation=\"{}\" style=\"font-size:{}px\"></div><p>{}</p></section>",
                    if style.panel { "equation-panel" } else { "" }, crate::customization::paint(deck,&style.color), alignment(style.align), if style.panel {if crate::model::valid_color(&style.background_role) {&style.background_role}else{crate::customization::color(deck,&style.background_role)}}else{"transparent"}, escape(latex), style.font_size, escape(caption)).ok()?;
            }
            Content::Diagram { caption, .. } => {
                // Only this trusted, bundled illustration is supported in schema 1.
                let svg = include_str!("../assets/stage/gaussian.svg").replace("id=\"area\"", &format!("id=\"area-{}\"", element.id))
                    .replace("url(#area)", &format!("url(#area-{})", element.id))
                    .replace("curve-title", &format!("curve-title-{}", element.id));
                write!(body, "<figure class=\"illustration\">{svg}<figcaption>{}</figcaption></figure>", escape(caption)).ok()?;
            }
            Content::Video {asset_id,playback} => {
                if let Some(image)=figures.get(asset_id).and_then(|view|view.image.as_ref()) {
                    let media=deck.assets.iter().find(|asset|&asset.id==asset_id)?.media_type;
                    write!(body,"<section class=\"video-element\" data-media=\"lectern://app/media/asset-{}/{}.{}\" data-kind=\"{}\" data-placement=\"{}\" data-loop=\"{}\" data-muted=\"{}\"><img class=\"linked-figure video-poster\" data-asset=\"{}\" src=\"lectern://app/figures/asset-{}/{}.png\" alt=\"Video poster\" draggable=\"false\"><button class=\"preview-video\" type=\"button\">Preview {}</button></section>",escape(asset_id),escape(&image.revision),media.extension(),media.extension(),playback.placement.key(),playback.looping,playback.muted,escape(asset_id),escape(asset_id),escape(&image.revision),if media==crate::model::MediaType::Gif{"GIF"}else{"video"}).ok()?;
                } else {
                    let message=figures.get(asset_id).map(|view|view.message.as_str()).filter(|value|!value.is_empty()).unwrap_or("Loading video…");
                    write!(body,"<div class=\"figure-placeholder\" data-asset=\"{}\">{}<br>Use Relink in the inspector.</div>",escape(asset_id),escape(message)).ok()?;
                }
            }
            Content::InteractiveHtml{asset_id,poster_asset_id}=>{
                write!(body,"<section class=\"interactive-element\" data-html-id=\"{}\">",escape(asset_id)).ok()?;
                if let Some(image)=figures.get(poster_asset_id).and_then(|v|v.image.as_ref()){
                    write!(body,"<img class=\"linked-figure\" data-asset=\"{}\" src=\"lectern://app/figures/asset-{}/{}.png\" alt=\"Interactive figure static companion\" draggable=\"false\">",escape(poster_asset_id),escape(poster_asset_id),escape(&image.revision)).ok()?;
                }else{body.push_str("<div class=\"figure-placeholder\">Static companion unavailable. Relink HTML + preview.</div>");}
                write!(body,"<button class=\"interact-html\" data-object-id=\"{}\" type=\"button\">Interact</button></section>",escape(&element.id)).ok()?;
            }
            Content::Figure { asset_id } => {
                if let Some(image) = figures.get(asset_id).and_then(|view| view.image.as_ref()) {
                    write!(body,"<img class=\"linked-figure\" data-asset=\"{}\" src=\"lectern://app/figures/asset-{}/{}.png\" alt=\"Linked figure\" draggable=\"false\">",
                        escape(asset_id),escape(asset_id),escape(&image.revision)).ok()?;
                } else {
                    let message = figures.get(asset_id).map(|view| view.message.as_str()).filter(|message| !message.is_empty()).unwrap_or("Loading figure…");
                    write!(body,"<div class=\"figure-placeholder\" data-asset=\"{}\">{}<br>Use Relink in the inspector.</div>",escape(asset_id),escape(message)).ok()?;
                }
            }
        }
        body.push_str("</div>");
    }
    body.push_str("</article>");
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_geometry_and_untrusted_text_drive_the_document() {
        let mut deck = crate::samples::deck();
        deck.slides[0].elements[0].rect.x = 64.125;
        deck.slides[0].elements[0].content = Content::Text { text: "<script>bad()</script>\"&".into(), style: Default::default() };
        let html = document(&deck, 0).unwrap();
        assert!(html.contains("left:64.125px"));
        assert!(html.contains("&lt;script&gt;bad()&lt;/script&gt;&quot;&amp;"));
        assert!(!html.contains("<script>bad"));
        assert!(document(&deck, deck.slides.len()).is_none());
        assert!(document(&Deck::blank(), 0).unwrap().contains("class=\"slide\""));
        deck.slides[0].elements[0].rect.x = f64::NAN;
        assert!(document(&deck, 0).is_none());
    }
}

/// This exact bundled artwork is the default; custom logos still take precedence.
pub const DEFAULT_LOGO_URI:&str="lectern://app/icons/candidates/podium-contrasting-edge.svg";
pub(crate) fn default_logo_export_uri()->String {
    format!("data:image/svg+xml;base64,{}",adw::glib::base64_encode(include_bytes!("../assets/icons/candidates/podium-contrasting-edge.svg")))
}
fn default_logo()->String {
    format!("<img class=\"template-logo default-app-logo\" style=\"width:100%;height:100%;object-fit:contain\" src=\"{DEFAULT_LOGO_URI}\" alt=\"Lectern\">")
}

fn visual_components(deck:&Deck,index:usize,figures:&crate::figures::Views,parts:&[crate::customization::PlacedComponent])->String {
    use crate::customization::{ComponentKind as K,color,VerticalAlign};
    let mut out=String::new();let section=deck.sections.iter().find(|s|Some(&s.id)==deck.slides[index].section_id.as_ref());
    if crate::customization::layout(deck).is_some_and(|t|t.academic_edge)&&!parts.is_empty(){out.push_str("<span class=\"academic-edge\" aria-hidden=\"true\"></span>");}
    for p in parts {
        let r=p.rect;let align=alignment(p.align);let vertical=match p.vertical_align{VerticalAlign::Top=>"flex-start",VerticalAlign::Center=>"center",VerticalAlign::Bottom=>"flex-end"};
        let mut style=format!("position:absolute;box-sizing:border-box;overflow:hidden;left:{}%;top:{}%;width:{}%;height:{}%;right:auto;bottom:auto;font-size:{}px;color:{};font-weight:{};letter-spacing:{}px;text-align:{align};",r.x*100.0,r.y*100.0,r.width*100.0,r.height*100.0,p.font_size,crate::customization::component_color(deck,&p.color_role),p.font_weight,p.letter_spacing);
        if let Some(bg)=&p.background{write!(style,"background:{};",crate::customization::paint(deck,bg)).ok();}
        if p.kind==K::Logo&&deck.template.logo_asset_id.is_none(){style.push_str("overflow:visible;");}
        let content=match p.kind {
            K::Title=>escape(&deck.title),K::Date=>escape(&deck.template.date),
            K::Institution=>escape(if deck.template.institution.is_empty(){"LECTERN"}else{&deck.template.institution}),
            K::Department=>escape(&deck.template.department),K::Section=>escape(section.map(|s|s.title.as_str()).unwrap_or("")),
            K::SlideNumber=>format!("{:02} / {:02}",index+1,deck.slides.len()),
            K::Divider=>"<span style=\"display:block;width:100%;border-top:1px solid currentColor\"></span>".into(),
            K::Logo=>deck.template.logo_asset_id.as_ref().map(|id|figures.get(id).and_then(|v|v.image.as_ref()).map(|image|format!("<img class=\"template-logo\" style=\"width:100%;height:100%;object-fit:contain\" src=\"lectern://app/figures/asset-{}/{}.png\" alt=\"Institution logo\">",escape(id),escape(&image.revision))).unwrap_or_else(||"<span>Logo unavailable</span>".into())).unwrap_or_else(||default_logo()),
            K::Roadmap=>{
                let t=crate::customization::layout(deck).unwrap();let r=&t.shared_components.roadmap;
                let past=color(deck,&r.past_color_role);let current=color(deck,&r.current_color_role);let future=crate::customization::component_color(deck,&p.color_role);
                let past_line=if t.academic_edge{if deck.theme_id=="lectern-default"{"#92afa4"}else{color(deck,"accent")}}else{past};let future_line=if t.academic_edge{color(deck,"divider")}else{future};
                write!(style,"--past:{past};--past-line:{past_line};--current:{current};--future:{future};--future-line:{future_line};--roadmap-font:{}px;align-items:stretch;",p.font_size).ok();
                let selected=deck.sections.iter().position(|s|Some(&s.id)==deck.slides[index].section_id.as_ref());let mut items=String::new();
                for(i,s)in deck.sections.iter().enumerate(){let state=match selected{Some(n)if i<n=>"past",Some(n)if i==n=>"current",_=>"future"};write!(items,"<span class=\"roadmap-section {state}\" style=\"display:flex;flex-direction:column;justify-content:{vertical};\"{}>{}</span>",if state=="current"{" aria-current=\"step\""}else{""},escape(&s.title)).ok();}items
            }
        };
        let (class,content)=if p.kind==K::Roadmap{("template-component roadmap",content)}else{
            write!(style,"display:flex;flex-direction:column;justify-content:{vertical};").ok();
            let height=if p.kind==K::Logo{"height:100%;"}else{""};let overflow=if p.kind==K::Logo{"visible"}else{"hidden"};("template-component",format!("<span style=\"display:block;min-height:0;width:100%;{height}white-space:nowrap;overflow:{overflow};text-overflow:ellipsis\">{content}</span>"))
        };
        write!(out,"<div class=\"{class}\" data-component=\"{}\" style=\"{style}\">{content}</div>",p.kind.label()).ok();
    }out
}
