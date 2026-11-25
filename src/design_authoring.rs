//! Validated authoring drafts are independent of documents and library originals.
use crate::{
    customization::*,
    model::{Deck, Rect, TextKind, new_id},
};
pub fn theme(deck: &Deck) -> Palette {
    let mut p = Palette {
        format: "lectern-design".into(),
        version: 2,
        kind: "palette".into(),
        id: format!("theme-{}", new_id()),
        name: "Custom theme".into(),
        description: String::new(),
        colors: ROLES
            .iter()
            .map(|r| (r.to_string(), color(deck, r).to_string()))
            .collect(),
        text_styles: [
            TextKind::Title,
            TextKind::Heading,
            TextKind::Body,
            TextKind::Caption,
        ]
        .into_iter()
        .map(|k| (k.key().to_string(), text_preset(deck, k)))
        .collect(),
    };
    p.name = format!(
        "{} copy",
        deck.designs
            .palettes
            .iter()
            .find(|p| p.id == deck.theme_id)
            .map(|p| p.name.as_str())
            .unwrap_or(if deck.theme_id == "lectern-dark" {
                "Lectern Dark"
            } else {
                "Lectern Light"
            })
    );
    p
}
pub fn component(kind: ComponentKind) -> PlacedComponent {
    let (x, y, w, h) = match kind {
        ComponentKind::Title => (0.08, 0.18, 0.84, 0.1),
        ComponentKind::Date => (0.65, 0.94, 0.15, 0.03),
        ComponentKind::Logo => (0.05, 0.05, 0.05, 0.08),
        ComponentKind::Institution => (0.12, 0.06, 0.5, 0.05),
        ComponentKind::Section => (0.65, 0.06, 0.3, 0.05),
        ComponentKind::Divider => (0.05, 0.15, 0.9, 0.01),
        ComponentKind::Roadmap => (0.05, 0.87, 0.9, 0.05),
        ComponentKind::Department => (0.05, 0.94, 0.65, 0.03),
        ComponentKind::SlideNumber => (0.82, 0.94, 0.13, 0.03),
    };
    PlacedComponent {
        kind,
        rect: Rect {
            x,
            y,
            width: w,
            height: h,
        },
        align: if matches!(kind, ComponentKind::Section | ComponentKind::SlideNumber) {
            crate::model::Alignment::Right
        } else {
            crate::model::Alignment::Left
        },
        vertical_align: if kind == ComponentKind::Roadmap {
            VerticalAlign::Top
        } else {
            VerticalAlign::Center
        },
        background: None,
        font_weight: if matches!(kind, ComponentKind::Institution | ComponentKind::Title) {
            750
        } else {
            400
        },
        letter_spacing: if kind == ComponentKind::Institution {
            1.0
        } else {
            0.0
        },
        font_size: if kind == ComponentKind::Title {
            28.0
        } else if kind == ComponentKind::Institution {
            18.0
        } else {
            14.0
        },
        color_role: if kind == ComponentKind::Divider {
            "divider"
        } else {
            "muted"
        }
        .into(),
    }
}
pub fn template(deck: &Deck) -> Layout {
    let mut t = layout(deck).cloned().unwrap_or_else(|| {
        match decode(include_bytes!(
            "../examples/customization/template.starter.json"
        ))
        .unwrap()
        {
            Imported::Template(t) => t,
            _ => unreachable!(),
        }
    });
    if t.placements.is_none() {
        let c = &t.shared_components;
        let mut parts = vec![];
        if deck.template.id != "blank" {
            if c.header.visible {
                let h = &c.header;
                for (kind, r) in [
                    (
                        ComponentKind::Logo,
                        Rect {
                            x: h.rect.x,
                            y: h.rect.y,
                            width: h.logo_size.width,
                            height: h.logo_size.height,
                        },
                    ),
                    (
                        ComponentKind::Institution,
                        Rect {
                            x: h.rect.x + h.logo_size.width + 0.015,
                            y: h.rect.y,
                            width: h.rect.width * 0.5,
                            height: h.rect.height,
                        },
                    ),
                    (
                        ComponentKind::Section,
                        Rect {
                            x: h.rect.x + h.rect.width * 0.65,
                            y: h.rect.y,
                            width: h.rect.width * 0.35,
                            height: h.rect.height,
                        },
                    ),
                    (
                        ComponentKind::Divider,
                        Rect {
                            x: h.rect.x,
                            y: h.rect.y + h.rect.height,
                            width: h.rect.width,
                            height: 0.01,
                        },
                    ),
                ] {
                    let mut p = component(kind);
                    p.rect = r;
                    p.font_size = h.font_size;
                    p.color_role = if kind == ComponentKind::Divider {
                        h.divider_role.clone()
                    } else {
                        h.color_role.clone()
                    };
                    if deck.template.id == "academic" && kind == ComponentKind::Section {
                        p.color_role = "muted".into();
                    }
                    parts.push(p);
                }
            }
            if c.footer.visible {
                for (kind, x, w) in [
                    (
                        ComponentKind::Department,
                        c.footer.rect.x,
                        c.footer.rect.width * 0.75,
                    ),
                    (
                        ComponentKind::SlideNumber,
                        c.footer.rect.x + c.footer.rect.width * 0.8,
                        c.footer.rect.width * 0.2,
                    ),
                ] {
                    let mut p = component(kind);
                    p.rect = Rect {
                        x,
                        y: c.footer.rect.y,
                        width: w,
                        height: c.footer.rect.height,
                    };
                    p.font_size = c.footer.font_size;
                    p.color_role = c.footer.color_role.clone();
                    parts.push(p);
                }
            }
            if c.roadmap.visible {
                let mut p = component(ComponentKind::Roadmap);
                p.rect = c.roadmap.rect;
                p.font_size = c.roadmap.font_size;
                p.color_role = c.roadmap.future_color_role.clone();
                parts.push(p);
            }
        }
        t.placements = Some(parts);
    }
    if layout(deck).is_none() {
        t.description.clear();
    }
    t.academic_edge |= deck.template.id == "academic";
    t.version = 2;
    t.id = format!("template-{}", new_id());
    t.name = format!(
        "{} copy",
        if deck.template.id == "blank" {
            "Blank"
        } else if deck.template.id == "academic" {
            "Academic"
        } else {
            &t.name
        }
    );
    t
}
/// A representative slide uses the current template and current theme, never user content.
pub fn representative(deck: &Deck) -> Deck {
    use crate::model::*;
    let mut d = deck.clone();
    d.slides.truncate(1);
    if let Some(b)=&mut d.bibliography{b.references_slide=None;}
    d.slides[0].elements.clear();
    d.slides[0].appearances.clear();
    d.slides[0].notes.clear();
    if d.sections.is_empty() {
        d.sections = ["Introduction", "Methods", "Results"]
            .into_iter()
            .map(|title| Section {
                id: new_id(),
                title: title.into(),
            })
            .collect();
    }
    d.slides[0].section_id = Some(d.sections[1.min(d.sections.len() - 1)].id.clone());
    if d.template.institution.is_empty() {
        d.template.institution = "Institution".into();
    }
    if d.template.department.is_empty() {
        d.template.department = "Department".into();
    }
    if d.template.date.is_empty() {
        d.template.date = "Presentation date".into();
    }
    let area = layout(&d).map(|t| t.content_area).unwrap_or(Rect {
        x: 0.08,
        y: 0.2,
        width: 0.84,
        height: 0.62,
    });
    for (i,(kind,text)) in [(TextKind::Title,"Title · Theme preview"),(TextKind::Heading,"Heading · Named text defaults"),(TextKind::Body,"Body · **Bold**, *italic*, `code` and $E=mc^2$\n- [x] A completed task\n- [ ] An open task"),(TextKind::Caption,"Caption · Inherited font, size and color")].into_iter().enumerate(){let mut e=new_element(&d,false);e.rect=Rect{x:area.x*1280.0,y:(area.y+area.height*[0.0,0.22,0.4,0.84][i])*720.0,width:area.width*1280.0,height:area.height*[0.22,0.18,0.44,0.16][i]*720.0};if let Content::Text{text:source,style}=&mut e.content{*source=text.into();style.preset=Some(kind);}d.slides[0].elements.push(e);}
    d
}
/// Move/resize in fractional slide coordinates. Invalid pointer input never enters a draft.
pub fn drag(rect: Rect, dx: f64, dy: f64, resize: bool) -> Rect {
    if !dx.is_finite() || !dy.is_finite() {
        return rect;
    }
    if resize {
        Rect {
            width: (rect.width + dx).clamp(0.01, 1.0 - rect.x),
            height: (rect.height + dy).clamp(0.01, 1.0 - rect.y),
            ..rect
        }
    } else {
        Rect {
            x: (rect.x + dx).clamp(0.0, 1.0 - rect.width),
            y: (rect.y + dy).clamp(0.0, 1.0 - rect.height),
            ..rect
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuredComponent {
    pub color: String,
    pub kind: ComponentKind,
    pub rect: Rect,
    pub font_size: f64,
    pub font_weight: u16,
    pub letter_spacing: f64,
}
/// Only the trusted offline renderer supplies measurements; validate the resulting model anyway.
pub fn measured_template(
    deck: &Deck,
    t: &mut Layout,
    measurements: Vec<MeasuredComponent>,
) -> Result<(), String> {
    let mut next = t.clone();
    let parts = next.placements.as_mut().ok_or("Missing component draft")?;
    for p in parts {
        if let Some(m) = measurements.iter().find(|m| m.kind == p.kind) {
            if !m
                .color
                .eq_ignore_ascii_case(component_color(deck, &p.color_role))
            {
                p.color_role = m.color.clone();
            }
            p.rect = m.rect;
            p.font_size = m.font_size;
            p.font_weight = m.font_weight;
            p.letter_spacing = m.letter_spacing;
        }
    }
    next.validate()?;
    *t = next;
    Ok(())
}

/// Same chosen-anchor targets/tolerance as stage/geometry.js; fractions stay on-slide.
pub fn snap(
    mut rect: Rect,
    others: &[Rect],
    reference: usize,
    threshold: [f64; 2],
) -> (Rect, Vec<(bool, f64)>) {
    let mut guides = vec![];
    if reference > 8 {
        return (rect, guides);
    }
    let factors = [(reference % 3) as f64 / 2.0, (reference / 3) as f64 / 2.0];
    for axis in 0..2 {
        let (position, size) = if axis == 0 {
            (rect.x, rect.width)
        } else {
            (rect.y, rect.height)
        };
        let anchor = position + size * factors[axis];
        let mut targets = vec![0.0, 0.5, 1.0];
        for r in others {
            let (p, s) = if axis == 0 {
                (r.x, r.width)
            } else {
                (r.y, r.height)
            };
            targets.extend([p, p + s / 2.0, p + s]);
        }
        let mut best = None;
        let mut distance = threshold[axis];
        for target in targets {
            let delta = (target - anchor).abs();
            let next = target - size * factors[axis];
            if next < 0.0 || next + size > 1.0 {
                continue;
            }
            if delta <= threshold[axis] && (best.is_none() || delta < distance) {
                best = Some(target);
                distance = delta;
            }
        }
        if let Some(target) = best {
            let p = target - size * factors[axis];
            if axis == 0 {
                rect.x = p;
            } else {
                rect.y = p;
            }
            guides.push((axis == 1, target));
        }
    }
    (rect, guides)
}

pub fn drag_snapped(
    rect: Rect,
    dx: f64,
    dy: f64,
    resize: bool,
    others: &[Rect],
    reference: usize,
    threshold: [f64; 2],
    enabled: bool,
    bypass: bool,
) -> (Rect, Vec<(bool, f64)>) {
    let next = drag(rect, dx, dy, resize);
    if enabled && !bypass && !resize {
        snap(next, others, reference, threshold)
    } else {
        (next, vec![])
    }
}

/// Unmodified arrow movement matches the main editor's one slide-unit step.
/// Template components remain inside the paper; nudging bypasses snapping.
pub fn nudge(
    rect: Rect,
    dimensions: crate::model::Dimensions,
    direction: crate::editor::NudgeDirection,
) -> Rect {
    use crate::editor::NudgeDirection::*;
    let (dx, dy) = match direction {
        Left => (-1.0, 0.0),
        Right => (1.0, 0.0),
        Up => (0.0, -1.0),
        Down => (0.0, 1.0),
    };
    drag(
        rect,
        dx / f64::from(dimensions.width),
        dy / f64::from(dimensions.height),
        false,
    )
}
