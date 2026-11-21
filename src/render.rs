//! HTML is a derived view of validated Rust data; it is never the document.
use std::fmt::Write;
use crate::model::{Alignment, Content, Deck};

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&#39;")
}

/// Deliberately small syntax: **bold**, *italic*, `code`, and newlines.
/// Raw HTML and links stay literal. Unmatched delimiters stay literal too.
pub fn markdown(source: &str) -> String {
    let mut result = String::new();
    let mut rest = source;
    while !rest.is_empty() {
        let marker = ["**", "*", "`"].into_iter().find(|marker| rest.starts_with(marker));
        if let Some(marker) = marker {
            if let Some(end) = rest[marker.len()..].find(marker).filter(|end| *end > 0) {
                let content = &rest[marker.len()..marker.len() + end];
                let tag = match marker { "**" => "strong", "*" => "em", _ => "code" };
                result.push_str(&format!("<{tag}>{}</{tag}>", escape(content)));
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

pub fn document(deck: &Deck, index: usize) -> Option<String> {
    deck.validate().ok()?;
    let slide = deck.slides.get(index)?;
    let macros = escape(&serde_json::to_string(&deck.math_macros).ok()?);
    let mut body = format!("<article class=\"slide\" aria-label=\"{}\" data-macros=\"{macros}\" data-width=\"{}\" data-height=\"{}\" style=\"width:{}px;height:{}px\">",
        escape(&slide.title), deck.dimensions.width, deck.dimensions.height, deck.dimensions.width, deck.dimensions.height);
    if deck.template.id == "academic" {
        let section = deck.sections.iter().find(|section| Some(&section.id) == slide.section_id.as_ref())
            .map(|section| section.title.as_str()).unwrap_or("");
        let brand = if deck.template.institution.is_empty() { "LECTERN" } else { &deck.template.institution };
        write!(body, "<header class=\"slide-header\"><span class=\"wordmark\"><span class=\"brand-mark\" aria-hidden=\"true\"></span>{}</span><span class=\"section\">{}</span></header>", escape(brand), escape(section)).ok()?;
        write!(body, "<footer class=\"slide-footer\"><span>{}</span><span>{:02} / {:02}</span></footer>",
            escape(if deck.template.department.is_empty() { "A space for your next idea" } else { &deck.template.department }), index + 1, deck.slides.len()).ok()?;
    }
    for element in &slide.elements {
        let r = element.rect;
        write!(body, "<div class=\"element\" data-id=\"{}\" data-rect=\"{},{},{},{}\" style=\"left:{}px;top:{}px;width:{}px;height:{}px\">",
            escape(&element.id), r.x, r.y, r.width, r.height, r.x, r.y, r.width, r.height).ok()?;
        match &element.content {
            Content::Text { text, style } => {
                let align = match style.align { Alignment::Left => "left", Alignment::Center => "center", Alignment::Right => "right" };
                write!(body, "<div class=\"text-element\" data-source=\"{}\" style=\"font-size:{}px;font-weight:{};color:{};line-height:{};letter-spacing:{}px;text-align:{align};font-style:{}\">{}</div>",
                    escape(text), style.font_size, style.weight, style.color, style.line_height, style.letter_spacing,
                    if style.italic { "italic" } else { "normal" }, markdown(text)).ok()?;
            }
            Content::Math { latex, caption, style } => {
                write!(body, "<section class=\"math-element {}\" style=\"color:{}\"><div data-equation=\"{}\" style=\"font-size:{}px\"></div><p>{}</p></section>",
                    if style.panel { "equation-panel" } else { "" }, style.color, escape(latex), style.font_size, escape(caption)).ok()?;
            }
            Content::Diagram { caption, .. } => {
                // Only this trusted, bundled illustration is supported in schema 1.
                let svg = include_str!("../assets/stage/gaussian.svg").replace("id=\"area\"", &format!("id=\"area-{}\"", element.id))
                    .replace("url(#area)", &format!("url(#area-{})", element.id))
                    .replace("curve-title", &format!("curve-title-{}", element.id));
                write!(body, "<figure class=\"illustration\">{svg}<figcaption>{}</figcaption></figure>", escape(caption)).ok()?;
            }
            Content::Figure { .. } => body.push_str("<div class=\"figure-placeholder\">Linked figure preview unavailable</div>"),
        }
        body.push_str("</div>");
    }
    body.push_str("</article>");
    Some(include_str!("../assets/stage/index.html").replace("{{content}}", &body))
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
