//! A starter deck expressed in the same versioned model as user projects.
use crate::model::*;

pub struct SampleSlide {
    pub label: &'static str,
    pub section: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub equation: &'static str,
    pub note: &'static str,
}

pub const SLIDES: [SampleSlide; 3] = [
    SampleSlide {
        label: "The Gaussian integral", section: "A starting point",
        title: "A familiar integral.\nA useful starting point.",
        description: "Simple mathematical ideas connect probability, continuous models, and the geometry of uncertainty.",
        equation: r"\int_{-\infty}^{\infty} e^{-x^2}\,\mathrm{d}x = \sqrt{\pi}",
        note: "The area beneath the curve has an exact and surprisingly elegant form.",
    },
    SampleSlide {
        label: "From area to insight", section: "Building a model",
        title: "From area\nto insight.",
        description: "A continuous quantity becomes something we can estimate, compare, and reason about.",
        equation: r"\int_a^b f(x)\,\mathrm{d}x \approx \sum_{i=1}^{n} f(x_i)\,\Delta x",
        note: "Refining the partition connects a finite sum to a continuous model.",
    },
    SampleSlide {
        label: "One idea, many connections", section: "Drawing connections",
        title: "One idea.\nMany connections.",
        description: "Weight each possible outcome by its density, then add the contributions across the whole distribution.",
        equation: r"\mathbb{E}[X] = \int_{-\infty}^{\infty} x\,p(x)\,\mathrm{d}x",
        note: "Integration offers a common language for area, accumulation, and expectation.",
    },
];

pub fn deck() -> Deck {
    let mut deck = Deck::blank();
    deck.title = "Sample presentation".into();
    deck.template.id = "academic".into();
    deck.sections = ["Introduction", "Methods", "Discussion"].into_iter().enumerate()
        .map(|(index, title)| Section { id: format!("section-{index}"), title: title.into() }).collect();
    deck.slides = SLIDES.iter().enumerate().map(|(index, sample)| {
        let prefix = format!("slide-{index}");
        let text = |name: &str, value: &str, rect: Rect, style: TextStyle| Element {
            id: format!("{prefix}-{name}"), rect, content: Content::Text { text: value.into(), style },
        };
        Slide { id: prefix.clone(), title: sample.label.into(), section_id: Some(format!("section-{index}")), elements: vec![
            text("kicker", "RESEARCH, CLEARLY PRESENTED", Rect { x: 64.0, y: 128.0, width: 640.0, height: 24.0 },
                TextStyle { font_size: 11.0, weight: 750, color: "#3f796b".into(), letter_spacing: 2.0, ..TextStyle::default() }),
            text("title", sample.title, Rect { x: 64.0, y: 178.0, width: 660.0, height: 116.0 },
                TextStyle { font_size: 48.0, weight: 650, line_height: 1.12, letter_spacing: -1.7, ..TextStyle::default() }),
            text("description", sample.description, Rect { x: 64.0, y: 310.0, width: 590.0, height: 94.0 },
                TextStyle { font_size: 19.0, color: "#63706c".into(), line_height: 1.55, ..TextStyle::default() }),
            Element { id: format!("{prefix}-diagram"), rect: Rect { x: 752.0, y: 154.0, width: 430.0, height: 278.0 },
                content: Content::Diagram { diagram: Diagram::Gaussian, caption: "CONTINUOUS IDEAS. CLEAR CONNECTIONS.".into() } },
            Element { id: format!("{prefix}-equation"), rect: Rect { x: 64.0, y: 445.0, width: 1152.0, height: 142.0 },
                content: Content::Math { latex: sample.equation.into(), caption: sample.note.into(),
                    style: MathStyle { font_size: 27.0, color: "#223a3c".into(), panel: true } } },
        ] }
    }).collect();
    deck
}

pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&#39;")
}

pub fn document(index: usize) -> Option<String> {
    let slide = SLIDES.get(index)?;
    let html = include_str!("../assets/stage/index.html")
        .replace("{{section}}", &escape_html(slide.section))
        .replace("{{title}}", &escape_html(slide.title))
        .replace("{{description}}", &escape_html(slide.description))
        .replace("{{equation}}", &escape_html(slide.equation))
        .replace("{{note}}", &escape_html(slide.note))
        .replace("{{number}}", &format!("{:02}", index + 1));
    Some(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_is_escaped_for_text_and_attributes() {
        assert_eq!(escape_html("<img src=\"x\" onerror='x'>&"),
            "&lt;img src=&quot;x&quot; onerror=&#39;x&#39;&gt;&amp;");
    }

    #[test]
    fn sample_documents_have_no_unresolved_fields_and_invalid_indices_fail() {
        for index in 0..SLIDES.len() {
            let html = document(index).unwrap();
            assert!(!html.contains("{{"));
            assert!(html.contains(&escape_html(SLIDES[index].equation)));
        }
        assert!(document(SLIDES.len()).is_none());
    }
}
