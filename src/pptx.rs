//! Bounded OOXML packaging: raster appearance layers, embedded original media,
//! and click-driven whole-object entrances. No Office/runtime dependency.
use crate::model::{Content, Deck, Element, MediaType, Rect};
use serde::Serialize;
use std::collections::BTreeMap;
const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const CX: i64 = 12_192_000;
const CY: i64 = 6_858_000;
pub const MAX_LAYERS: usize = 2048;
#[derive(Clone, Debug, Serialize)]
pub struct Layer {
    pub slide: usize,
    pub objects: Vec<String>,
    pub background: bool,
}
#[derive(Clone, Debug)]
enum Part {
    Image {
        layer: usize,
        step: Option<usize>,
    },
    Video {
        element: Element,
        step: Option<usize>,
        play: bool,
    },
}
impl Part {
    fn step(&self) -> Option<usize> {
        match self {
            Self::Image { step, .. } | Self::Video { step, .. } => *step,
        }
    }
}
pub struct Plan {
    deck: Deck,
    layers: Vec<Layer>,
    parts: Vec<Vec<Part>>,
}
pub struct Media {
    pub kind: MediaType,
    pub bytes: Vec<u8>,
    pub poster: Vec<u8>,
    pub width: u32,
    pub height: u32,
}
impl Plan {
    pub fn new(deck: &Deck) -> Result<Self, String> {
        deck.validate()?;
        let mut layers = Vec::new();
        let mut parts = Vec::new();
        for (i, slide) in deck.slides.iter().enumerate() {
            let reveal: BTreeMap<_, _> = slide
                .appearances
                .iter()
                .enumerate()
                .flat_map(|(n, s)| {
                    s.objects
                        .iter()
                        .map(move |r| (r.object_id.as_str(), (n + 1, r.play)))
                })
                .collect();
            let base = layers.len();
            layers.push(Layer {
                slide: i,
                objects: vec![],
                background: true,
            });
            let mut row = vec![Part::Image {
                layer: base,
                step: None,
            }];
            for object in &slide.elements {
                let (step, play) = reveal
                    .get(object.id.as_str())
                    .map_or((None, false), |(s, p)| (Some(*s), *p));
                if matches!(object.content, Content::Video { .. }) {
                    row.push(Part::Video {
                        element: object.clone(),
                        step,
                        play,
                    });
                    continue;
                }
                if let Some(Part::Image {
                    layer,
                    step: previous,
                }) = row.last()
                {
                    if *previous == step {
                        layers[*layer].objects.push(object.id.clone());
                        continue;
                    }
                }
                let index = layers.len();
                layers.push(Layer {
                    slide: i,
                    objects: vec![object.id.clone()],
                    background: false,
                });
                row.push(Part::Image { layer: index, step });
            }
            parts.push(row);
        }
        if layers.len()
            + parts
                .iter()
                .flatten()
                .filter(|p| matches!(p, Part::Video { .. }))
                .count()
            > MAX_LAYERS
        {
            return Err("PowerPoint export exceeds 2048 image/media layers. Split the presentation or reduce reveal objects.".into());
        }
        Ok(Self {
            deck: deck.clone(),
            layers,
            parts,
        })
    }
    pub fn dimensions(&self) -> (u32, u32) {
        (self.deck.dimensions.width, self.deck.dimensions.height)
    }
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }
    pub fn raster_size(&self) -> (u32, u32) {
        let w = (self.deck.dimensions.width * 2).min(2560);
        (w, w * 9 / 16)
    }
    pub fn media_ids(&self) -> Vec<String> {
        let mut ids = std::collections::BTreeSet::new();
        for part in self.parts.iter().flatten() {
            if let Part::Video {
                element:
                    Element {
                        content: Content::Video { asset_id, .. },
                        ..
                    },
                ..
            } = part
            {
                ids.insert(asset_id.clone());
            }
        }
        ids.into_iter().collect()
    }
    pub fn package(
        &self,
        images: Vec<Vec<u8>>,
        media: BTreeMap<String, Media>,
    ) -> Result<Vec<u8>, String> {
        if images.len() != self.layers.len() {
            return Err("PowerPoint image layer count differs.".into());
        }
        let (w, h) = self.raster_size();
        for image in &images {
            if image.len() < 24
                || &image[..8] != b"\x89PNG\r\n\x1a\n"
                || u32::from_be_bytes(image[16..20].try_into().unwrap()) != w
                || u32::from_be_bytes(image[20..24].try_into().unwrap()) != h
            {
                return Err("Invalid PowerPoint image layer dimensions.".into());
            }
        }
        let mut out = Package::default();
        let mut types = String::from(
            "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/>",
        );
        for (i, image) in images.into_iter().enumerate() {
            out.add(format!("ppt/media/image{i}.png"), image)?;
        }
        let ids = self.media_ids();
        if media.len() != ids.len() {
            return Err("PowerPoint media count differs.".into());
        }
        for (n, id) in ids.iter().enumerate() {
            let m = media.get(id).ok_or("PowerPoint media is missing.")?;
            if !m.kind.is_video() || m.width == 0 || m.height == 0 || m.bytes.is_empty() {
                return Err("Invalid PowerPoint media.".into());
            }
            let ext = m.kind.extension();
            if !types.contains(&format!("Extension=\"{ext}\"")) {
                types += &format!(
                    "<Default Extension=\"{ext}\" ContentType=\"{}\"/>",
                    m.kind.mime()
                );
            }
            out.add(format!("ppt/media/video{n}.{ext}"), m.bytes.clone())?;
            if m.kind != MediaType::Gif {
                if !m.poster.starts_with(b"\x89PNG\r\n\x1a\n") {
                    return Err("PowerPoint video poster is missing.".into());
                }
                out.add(format!("ppt/media/poster{n}.png"), m.poster.clone())?;
            }
        }
        let mut presentation_rels = vec![relationship(
            "rId1",
            "slideMaster",
            "slideMasters/slideMaster1.xml",
        )];
        let mut slide_ids = String::new();
        for (i, row) in self.parts.iter().enumerate() {
            slide_ids += &format!("<p:sldId id=\"{}\" r:id=\"rId{}\"/>", 256 + i, i + 2);
            presentation_rels.push(relationship(
                &format!("rId{}", i + 2),
                "slide",
                &format!("slides/slide{}.xml", i + 1),
            ));
            let mut rels = vec![relationship(
                "rId1",
                "slideLayout",
                "../slideLayouts/slideLayout1.xml",
            )];
            let mut shapes = String::new();
            for (n, part) in row.iter().enumerate() {
                let shape = (n + 2) as u32;
                match part {
                    Part::Image { layer, .. } => {
                        let rid = format!("rId{}", rels.len() + 1);
                        rels.push(relationship(
                            &rid,
                            "image",
                            &format!("../media/image{layer}.png"),
                        ));
                        shapes += &picture(shape, &rid, (0, 0, CX, CY), None);
                    }
                    Part::Video { element, .. } => {
                        let Content::Video { asset_id, .. } = &element.content else {
                            unreachable!()
                        };
                        let m = media.get(asset_id).ok_or("Missing frozen video.")?;
                        let index = ids.iter().position(|id| id == asset_id).unwrap();
                        let image = format!("rId{}", rels.len() + 1);
                        let image_path = if m.kind == MediaType::Gif {
                            format!("../media/video{index}.gif")
                        } else {
                            format!("../media/poster{index}.png")
                        };
                        rels.push(relationship(&image, "image", &image_path));
                        let refs = if m.kind == MediaType::Gif {
                            None
                        } else {
                            let video = format!("rId{}", rels.len() + 1);
                            rels.push(relationship(
                                &video,
                                "video",
                                &format!("../media/video{index}.{}", m.kind.extension()),
                            ));
                            let embed = format!("rId{}", rels.len() + 1);
                            rels.push(format!("<Relationship Id=\"{embed}\" Type=\"http://schemas.microsoft.com/office/2007/relationships/media\" Target=\"../media/video{index}.{}\"/>",m.kind.extension()));
                            Some((video, embed))
                        };
                        shapes += &picture(
                            shape,
                            &image,
                            self.fitted(element.rect, m.width, m.height),
                            refs,
                        );
                    }
                }
            }
            let timing = self.timing(i, &media);
            let body = format!(
                "<p:sld xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:cSld name=\"{}\"><p:spTree>{}{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{timing}</p:sld>",
                xml(&self.deck.slides[i].title),
                group()
            );
            let name = format!("ppt/slides/slide{}.xml", i + 1);
            out.xml(name.clone(), body)?;
            out.xml(
                format!("ppt/slides/_rels/slide{}.xml.rels", i + 1),
                relationships(rels),
            )?;
            types += &override_type(&name, "slide");
        }
        out.xml("ppt/presentation.xml",format!("<p:presentation xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst><p:sldIdLst>{slide_ids}</p:sldIdLst><p:sldSz cx=\"{CX}\" cy=\"{CY}\" type=\"screen16x9\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>"))?;
        out.xml(
            "ppt/_rels/presentation.xml.rels",
            relationships(presentation_rels),
        )?;
        out.xml("ppt/slideMasters/slideMaster1.xml",format!("<p:sldMaster xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:cSld><p:spTree>{}</p:spTree></p:cSld><p:clrMap accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" bg1=\"lt1\" bg2=\"lt2\" folHlink=\"folHlink\" hlink=\"hlink\" tx1=\"dk1\" tx2=\"dk2\"/><p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles></p:sldMaster>",group()))?;
        out.xml(
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            relationships(vec![
                relationship("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml"),
                relationship("rId2", "theme", "../theme/theme1.xml"),
            ]),
        )?;
        out.xml("ppt/slideLayouts/slideLayout1.xml",format!("<p:sldLayout xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\" type=\"blank\" preserve=\"1\"><p:cSld name=\"Blank\"><p:spTree>{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>",group()))?;
        out.xml(
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            relationships(vec![relationship(
                "rId1",
                "slideMaster",
                "../slideMasters/slideMaster1.xml",
            )]),
        )?;
        out.xml("ppt/theme/theme1.xml", theme())?;
        out.xml("docProps/core.xml",format!("<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>Lectern</dc:creator></cp:coreProperties>",xml(&self.deck.title)))?;
        out.xml("docProps/app.xml",format!("<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Application>Lectern</Application><Slides>{}</Slides></Properties>",self.parts.len()))?;
        out.xml("_rels/.rels",relationships(vec![relationship("rId1","officeDocument","ppt/presentation.xml"),format!("<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/>"),relationship("rId3","extended-properties","docProps/app.xml")]))?;
        for (name, kind) in [
            ("ppt/presentation.xml", "presentation"),
            ("ppt/slideMasters/slideMaster1.xml", "slideMaster"),
            ("ppt/slideLayouts/slideLayout1.xml", "slideLayout"),
        ] {
            types += &override_type(name, kind);
        }
        types += "<Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/><Override PartName=\"/docProps/app.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.extended-properties+xml\"/>";
        out.xml("[Content_Types].xml",format!("<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">{types}</Types>"))?;
        crate::portable::zip(out.entries)
    }
    fn fitted(&self, r: Rect, w: u32, h: u32) -> (i64, i64, i64, i64) {
        let scale = (r.width / w as f64).min(r.height / h as f64);
        let (width, height) = (w as f64 * scale, h as f64 * scale);
        let k = CX as f64 / self.deck.dimensions.width as f64;
        (
            ((r.x + (r.width - width) / 2.) * k).round() as i64,
            ((r.y + (r.height - height) / 2.) * k).round() as i64,
            (width * k).round().max(1.) as i64,
            (height * k).round().max(1.) as i64,
        )
    }
    fn timing(&self, index: usize, media: &BTreeMap<String, Media>) -> String {
        let row = &self.parts[index];
        let count = self.deck.slides[index].appearances.len();
        let mut next = 3u32;
        let mut effects = Vec::new();
        let mut sequence = String::new();
        for step in 1..=count {
            let outer = next;
            let inner = next + 1;
            let effect = next + 2;
            next += 3;
            effects.push(effect);
            let mut set = String::new();
            for (n, part) in row
                .iter()
                .enumerate()
                .filter(|(_, p)| p.step() == Some(step))
            {
                let _ = part;
                let id = next;
                next += 1;
                set += &format!(
                    "<p:set><p:cBhvr><p:cTn id=\"{id}\" dur=\"1\" fill=\"hold\"><p:stCondLst><p:cond delay=\"0\"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid=\"{}\"/></p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val=\"visible\"/></p:to></p:set>",
                    n + 2
                );
            }
            sequence += &format!(
                "<p:par><p:cTn id=\"{outer}\" fill=\"hold\"><p:stCondLst><p:cond delay=\"indefinite\"/></p:stCondLst><p:childTnLst><p:par><p:cTn id=\"{inner}\" fill=\"hold\"><p:stCondLst><p:cond delay=\"0\"/></p:stCondLst><p:childTnLst><p:par><p:cTn id=\"{effect}\" presetID=\"1\" presetClass=\"entr\" presetSubtype=\"0\" fill=\"hold\" grpId=\"{}\" nodeType=\"clickEffect\"><p:stCondLst><p:cond delay=\"0\"/></p:stCondLst><p:childTnLst>{set}</p:childTnLst></p:cTn></p:par></p:childTnLst></p:cTn></p:par></p:childTnLst></p:cTn></p:par>",
                step - 1
            );
        }
        let mut videos = String::new();
        for (n, part) in row.iter().enumerate() {
            if let Part::Video {
                element,
                step,
                play,
            } = part
            {
                let Content::Video { asset_id, playback } = &element.content else {
                    unreachable!()
                };
                if media[asset_id].kind == MediaType::Gif {
                    continue;
                }
                let id = next;
                next += 1;
                let start = if *play {
                    step.map(|s| {
                        format!(
                            "<p:cond evt=\"onBegin\" delay=\"0\"><p:tn val=\"{}\"/></p:cond>",
                            effects[s - 1]
                        )
                    })
                    .unwrap_or_default()
                } else {
                    String::new()
                };
                let start = if start.is_empty() {
                    "<p:cond delay=\"indefinite\"/>".into()
                } else {
                    start
                };
                let end=step.filter(|s|*s<count).map(|s|format!("<p:endCondLst><p:cond evt=\"onBegin\" delay=\"0\"><p:tn val=\"{}\"/></p:cond></p:endCondLst>",effects[s])).unwrap_or_default();
                videos += &format!(
                    "<p:video><p:cMediaNode vol=\"{}\" numSld=\"1\" showWhenStopped=\"1\"><p:cTn id=\"{id}\" fill=\"hold\" display=\"0\"{}><p:stCondLst>{start}</p:stCondLst>{end}</p:cTn><p:tgtEl><p:spTgt spid=\"{}\"/></p:tgtEl></p:cMediaNode></p:video>",
                    if playback.muted { 0 } else { 100000 },
                    if playback.looping {
                        " repeatCount=\"indefinite\""
                    } else {
                        ""
                    },
                    n + 2
                );
            }
        }
        if sequence.is_empty() && videos.is_empty() {
            return String::new();
        }
        let seq = if count == 0 {
            String::new()
        } else {
            format!(
                "<p:seq concurrent=\"1\" nextAc=\"seek\"><p:cTn id=\"2\" dur=\"indefinite\" nodeType=\"mainSeq\"><p:childTnLst>{sequence}</p:childTnLst></p:cTn><p:prevCondLst><p:cond evt=\"onPrev\" delay=\"0\"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:prevCondLst><p:nextCondLst><p:cond evt=\"onNext\" delay=\"0\"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:nextCondLst></p:seq>"
            )
        };
        format!(
            "<p:timing><p:tnLst><p:par><p:cTn id=\"1\" dur=\"indefinite\" restart=\"never\" nodeType=\"tmRoot\"><p:childTnLst>{seq}{videos}</p:childTnLst></p:cTn></p:par></p:tnLst></p:timing>"
        )
    }
}
#[derive(Default)]
struct Package {
    entries: Vec<(String, Vec<u8>)>,
    total: usize,
}
impl Package {
    fn add(&mut self, name: String, data: Vec<u8>) -> Result<(), String> {
        self.total = self
            .total
            .checked_add(data.len() + name.len() + 128)
            .ok_or("PowerPoint package size overflow.")?;
        if self.total > 256 * 1024 * 1024 {
            return Err(
                "PowerPoint package exceeds 256 MiB. Use smaller media or split the presentation."
                    .into(),
            );
        }
        self.entries.push((name, data));
        Ok(())
    }
    fn xml(&mut self, name: impl Into<String>, s: String) -> Result<(), String> {
        self.add(
            name.into(),
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>{s}")
                .into_bytes(),
        )
    }
}
fn xml(s: &str) -> String {
    crate::render::escape(
        &s.chars()
            .filter(|&c| {
                c == '\t'
                    || c == '\n'
                    || c == '\r'
                    || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}')
            })
            .collect::<String>(),
    )
}
fn relationship(id: &str, kind: &str, target: &str) -> String {
    format!("<Relationship Id=\"{id}\" Type=\"{R}/{kind}\" Target=\"{target}\"/>")
}
fn relationships(r: Vec<String>) -> String {
    format!(
        "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}</Relationships>",
        r.concat()
    )
}
fn override_type(name: &str, kind: &str) -> String {
    let suffix = if kind == "presentation" {
        "main+xml"
    } else {
        "xml"
    };
    format!(
        "<Override PartName=\"/{name}\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.{kind}{sep}{suffix}\"/>",
        sep = if kind == "presentation" { "." } else { "+" }
    )
}
fn group() -> &'static str {
    "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>"
}
fn picture(
    id: u32,
    image: &str,
    r: (i64, i64, i64, i64),
    media: Option<(String, String)>,
) -> String {
    let (x, y, w, h) = r;
    let link = if media.is_some() {
        "<a:hlinkClick r:id=\"\" action=\"ppaction://media\"/>"
    } else {
        ""
    };
    let video=media.map(|(v,m)|format!("<a:videoFile r:link=\"{v}\"/><p:extLst><p:ext uri=\"{{DAA4B4D4-6D71-4841-9C94-3DE7FCFB9230}}\"><p14:media xmlns:p14=\"http://schemas.microsoft.com/office/powerpoint/2010/main\" r:embed=\"{m}\"/></p:ext></p:extLst>")).unwrap_or_default();
    format!(
        "<p:pic><p:nvPicPr><p:cNvPr id=\"{id}\" name=\"Visual {id}\">{link}</p:cNvPr><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr>{video}</p:nvPr></p:nvPicPr><p:blipFill><a:blip r:embed=\"{image}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>"
    )
}
fn theme() -> String {
    let mut colors = String::new();
    for (k, v) in [
        ("dk1", "000000"),
        ("lt1", "FFFFFF"),
        ("dk2", "223A3C"),
        ("lt2", "FFFEFB"),
        ("accent1", "3F796B"),
        ("accent2", "3584E4"),
        ("accent3", "9B432C"),
        ("accent4", "D7A7EF"),
        ("accent5", "706056"),
        ("accent6", "63706C"),
        ("hlink", "0563C1"),
        ("folHlink", "954F72"),
    ] {
        colors += &format!("<a:{k}><a:srgbClr val=\"{}\"/></a:{k}>", v.replace(' ', ""));
    }
    format!("<a:theme xmlns:a=\"{A}\" name=\"Lectern\"><a:themeElements><a:clrScheme name=\"Lectern\">{colors}</a:clrScheme><a:fontScheme name=\"Lectern\"><a:majorFont><a:latin typeface=\"Arial\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont><a:minorFont><a:latin typeface=\"Arial\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme><a:fmtScheme name=\"Lectern\"><a:fillStyleLst>{}</a:fillStyleLst><a:lnStyleLst>{}</a:lnStyleLst><a:effectStyleLst>{}</a:effectStyleLst><a:bgFillStyleLst>{}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>","<a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>".repeat(3),"<a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>".repeat(3),"<a:effectStyle><a:effectLst/></a:effectStyle>".repeat(3),"<a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>".repeat(3))
}

/// Protect the whole project asset store, including files retained for Undo/Redo.
pub fn validate_destination(
    deck: &Deck,
    directory: Option<&std::path::Path>,
    path: &std::path::Path,
) -> Result<(), String> {
    use std::path::Path;
    let canonical = |p: &Path| {
        p.canonicalize()
            .ok()
            .or_else(|| Some(p.parent()?.canonicalize().ok()?.join(p.file_name()?)))
    };
    let output = canonical(path).ok_or("Choose an existing PowerPoint destination folder.")?;
    if directory
        .and_then(|d| d.canonicalize().ok())
        .is_some_and(|d| {
            output.starts_with(d.join("assets"))
                || output == d.join("deck.json")
                || output == d.join(".lectern.lock")
        })
        || deck
            .assets
            .iter()
            .filter_map(|a| crate::figures::resolve(a, directory).ok())
            .filter_map(|p| canonical(&p))
            .any(|p| p == output)
    {
        return Err(
            "Choose a PowerPoint destination separate from project data and source assets.".into(),
        );
    }
    Ok(())
}
