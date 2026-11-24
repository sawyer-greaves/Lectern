//! A starter deck expressed in the same versioned model as user projects.
use crate::model::*;

pub struct SampleSlide {
    pub label: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub equation: &'static str,
    pub note: &'static str,
}

pub const SLIDES: [SampleSlide; 3] = [
    SampleSlide {
        label: "The Gaussian integral",
        title: "A familiar integral.\nA useful starting point.",
        description: "Simple mathematical ideas connect probability, continuous models, and the geometry of uncertainty.",
        equation: r"\int_{-\infty}^{\infty} e^{-x^2}\,\mathrm{d}x = \sqrt{\pi}",
        note: "The area beneath the curve has an exact and surprisingly elegant form.",
    },
    SampleSlide {
        label: "From area to insight",
        title: "From area\nto insight.",
        description: "A continuous quantity becomes something we can estimate, compare, and reason about.",
        equation: r"\int_a^b f(x)\,\mathrm{d}x \approx \sum_{i=1}^{n} f(x_i)\,\Delta x",
        note: "Refining the partition connects a finite sum to a continuous model.",
    },
    SampleSlide {
        label: "One idea, many connections",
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
        Slide { appearances:Vec::new(), notes:String::new(),id: prefix.clone(), title: sample.label.into(), section_id: Some(format!("section-{index}")), elements: vec![
            text("kicker", "RESEARCH, CLEARLY PRESENTED", Rect { x: 64.0, y: 128.0, width: 640.0, height: 24.0 },
                TextStyle { font_size: 11.0, weight: 750, color: "role:accent".into(), letter_spacing: 2.0, ..TextStyle::default() }),
            text("title", sample.title, Rect { x: 64.0, y: 178.0, width: 660.0, height: 116.0 },
                TextStyle { color:"role:ink".into(),font_size: 48.0, weight: 650, line_height: 1.12, letter_spacing: -1.7, ..TextStyle::default() }),
            text("description", sample.description, Rect { x: 64.0, y: 310.0, width: 590.0, height: 94.0 },
                TextStyle { font_size: 19.0, color: "role:muted".into(), line_height: 1.55, ..TextStyle::default() }),
            Element { id: format!("{prefix}-diagram"), rect: Rect { x: 752.0, y: 154.0, width: 430.0, height: 278.0 },
                content: Content::Diagram { diagram: Diagram::Gaussian, caption: "CONTINUOUS IDEAS. CLEAR CONNECTIONS.".into() } },
            Element { id: format!("{prefix}-equation"), rect: Rect { x: 64.0, y: 445.0, width: 1152.0, height: 142.0 },
                content: Content::Text { text:format!("$$\n{}\n$$\n{}",sample.equation,sample.note),
                    style: TextStyle {font_size:20.0,color:"role:ink".into(),panel:true,align:Alignment::Center,..Default::default()} } },
        ] }
    }).collect();
    deck
}
