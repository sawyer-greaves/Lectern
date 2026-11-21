//! Temporary, read-only fixtures. The versioned deck model belongs to Milestone 2.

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
