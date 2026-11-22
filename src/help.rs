//! Bundled offline authoring kit. No repository paths are needed at runtime.
use std::{fs::{self,OpenOptions},io::Write,path::{Path,PathBuf}};
pub const GUIDE:&str=include_str!("../docs/HELP.md");
pub const KIT:[(&str,&[u8]);3]=[("README.md",GUIDE.as_bytes()),("palette.starter.json",include_bytes!("../examples/customization/palette.starter.json")),("template.starter.json",include_bytes!("../examples/customization/template.starter.json"))];
/// Always creates a fresh subfolder, preserving any existing files and previous kits.
pub fn save_kit(parent:&Path)->Result<PathBuf,String>{
    for n in 1..=100 {
        let dir=parent.join(if n==1{"Lectern authoring kit".into()}else{format!("Lectern authoring kit {n}")});
        match fs::create_dir(&dir){Ok(())=>(),Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(format!("Cannot create authoring kit: {e}"))}
        for (name,bytes) in KIT {let result=OpenOptions::new().write(true).create_new(true).open(dir.join(name)).and_then(|mut f|{f.write_all(bytes)?;f.sync_all()});if let Err(e)=result{return Err(format!("Could not finish kit in {}: {e}. Previous files were not overwritten; retry in a writable folder.",dir.display()));}}
        return Ok(dir);
    }Err("Choose a folder with fewer existing Lectern authoring kits.".into())
}

/// Render trusted guide prose using native text, preserving the syntax examples.
pub fn display_guide()->(String,Vec<(i32,i32)>){
    let mut text=String::new();let mut headings=vec![];let mut after_heading=false;
    for line in GUIDE.lines(){
        if line.is_empty(){while text.ends_with(' '){text.pop();}if !text.ends_with("\n\n"){text.push_str("\n\n");}after_heading=false;continue;}
        let heading=line.starts_with('#');let start_line=heading || line.starts_with("- ") || line.as_bytes().get(1)==Some(&b'.') || after_heading;
        if !text.is_empty() && !text.ends_with('\n'){text.push(if start_line{'\n'}else{' '});}
        let start=text.chars().count() as i32;let line=if heading{line.trim_start_matches('#').trim_start()}else{line.trim()};text.push_str(line);
        if heading{headings.push((start,text.chars().count() as i32));}after_heading=heading;
    }(text,headings)
}
