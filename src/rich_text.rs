//! Data-only rich text block rendering. Source stays in the Rust-owned document.
use crate::render::{escape, inline_citations, markdown_flat_citations};
type Citations<'a>=Option<&'a crate::citations::Context>;

fn item(line:&str)->Option<(usize,&str)> {
    let clean=line.trim_start_matches([' ', '\t']);
    let indent=line[..line.len()-clean.len()].chars().map(|c|if c=='\t'{2}else{1}).sum::<usize>();
    let depth=indent/2;
    if depth>8 {return None;}
    clean.strip_prefix("- ").or_else(||clean.strip_prefix("* ")).map(|s|(depth,s))
}
fn list(lines:&[&str],i:&mut usize,depth:usize,citations:Citations)->String {
    let mut html=String::from("<ul class=\"text-list\">");
    while *i<lines.len() {
        let Some((level,body))=item(lines[*i]) else {break;};
        if level<depth {break;}
        let task=body.strip_prefix("[ ] ").map(|s|(false,s)).or_else(||body.strip_prefix("[x] ").or_else(||body.strip_prefix("[X] ")).map(|s|(true,s)));
        if let Some((checked,text))=task {
            html.push_str(&format!("<li class=\"task-item\"><span class=\"task-check\" role=\"checkbox\" aria-checked=\"{checked}\" aria-disabled=\"true\">{}</span><div class=\"task-content\">{}",if checked{"☑"}else{"☐"},inline_citations(text,citations)));
        } else {html.push_str(&format!("<li>{}",inline_citations(body,citations)));}
        *i+=1;
        if let Some((next,_))=lines.get(*i).and_then(|s|item(s)) {if next>level{html.push_str(&list(lines,i,next,citations));}}
        if task.is_some(){html.push_str("</div>");}html.push_str("</li>");
    }
    html.push_str("</ul>");html
}
fn paragraph(lines:&[&str],citations:Citations)->String {
    if !lines.iter().any(|s|item(s).is_some_and(|(n,_)|n>0)){return markdown_flat_citations(&lines.join("\n"),citations);}
    let mut result=String::new();let mut i=0;
    while i<lines.len(){if let Some((n,_))=item(lines[i]){result.push_str(&list(lines,&mut i,n,citations));}else{result.push_str(&format!("<div class=\"text-line\">{}</div>",inline_citations(lines[i],citations)));i+=1;}}
    result
}
pub(crate) fn fence(line:&str)->Option<&'static str>{
    let line=line.trim();
    if line=="$$"{Some("$$")}else if line.strip_prefix("```").is_some_and(|s|s.len()<=32&&s.chars().all(|c|c.is_ascii_alphanumeric()||"_+-".contains(c))){Some("```")}else{None}
}
/// Return complete display-math bodies plus prose with fenced content removed.
/// Clipboard macro extraction must never treat code as executable mathematics.
pub fn math_and_prose(source:&str)->(Vec<String>,String){
    let lines:Vec<_>=source.split('\n').collect();let mut math=Vec::new();let mut prose=String::new();let mut i=0;
    while i<lines.len(){if let Some(marker)=fence(lines[i]){if let Some(end)=(i+1..lines.len()).find(|n|lines[*n].trim()==marker){if marker=="$$"{math.push(lines[i+1..end].join("\n"));}prose.push('\n');i=end+1;continue;}else{break;}}
        prose.push_str(lines[i]);prose.push('\n');i+=1;
    }(math,prose)
}
/// Fenced display math (`$$` on separate lines) and code (``` plus optional label),
/// alongside inline Markdown and nested lists. Unclosed fences remain literal.
pub fn render(source:&str)->String {render_citations(source,None)}
pub fn render_citations(source:&str,citations:Citations)->String {
    let lines:Vec<_>=source.split('\n').collect();let mut output=String::new();let mut from=0;let mut i=0;
    while i<lines.len(){
        let marker=fence(lines[i]);
        let Some(marker)=marker else{i+=1;continue;};
        let Some(end)=(i+1..lines.len()).find(|n|lines[*n].trim()==marker) else{
            output.push_str(&paragraph(&lines[from..i],citations));if i>from{output.push('\n');}output.push_str(&escape(&lines[i..].join("\n")));return output;
        };
        output.push_str(&paragraph(&lines[from..i],citations));let body=lines[i+1..end].join("\n");
        if marker=="$$"{output.push_str(&format!("<div class=\"rich-display-math\" data-display=\"true\" data-multiline=\"true\" data-equation=\"{}\"></div>",escape(&body)));}
        else{output.push_str(&format!("<pre class=\"rich-code\"><code>{}</code></pre>",escape(&body)));}
        i=end+1;from=i;
    }
    output.push_str(&paragraph(&lines[from..],citations));output
}
