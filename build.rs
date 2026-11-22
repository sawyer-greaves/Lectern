use std::{env, fs, path::{Path, PathBuf}, process::Command};

fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("Read bundled assets") {
        let path = entry.expect("Read asset entry").path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=assets");
    let assets = Path::new("assets");
    assert!(assets.join("vendor/katex/katex.min.js").is_file(),
        "Bundled KaTeX is missing. Review dev/vendor-katex.py and obtain manual download approval.");
    let mut files = Vec::new();
    collect(assets, &mut files);
    files.sort();
    let mut manifest = String::from("<gresources><gresource prefix=\"/org/lectern/app\">\n");
    for file in &files {
        let name = file.strip_prefix(assets).unwrap().to_str().expect("UTF-8 asset path");
        assert!(!name.contains(['&', '<', '>', '\"', '\'']), "Unexpected asset filename");
        manifest.push_str(&format!("<file>{name}</file>\n"));
    }
    manifest.push_str("</gresource></gresources>\n");
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut embedded = String::from("const KATEX_FONTS: &[(&str,&[u8])] = &[\n");
    for file in &files {
        if file.parent().is_some_and(|p| p.ends_with("vendor/katex/fonts")) {
            embedded.push_str(&format!("({:?},include_bytes!({:?})),\n",file.file_name().unwrap().to_str().unwrap(),fs::canonicalize(file).unwrap()));
        }
    }
    embedded.push_str("];\n");fs::write(output.join("export_fonts.rs"),embedded).expect("Embed offline fonts");
    let manifest_path = output.join("lectern.gresource.xml");
    fs::write(&manifest_path, manifest).expect("Write resource manifest");
    let status = Command::new("glib-compile-resources")
        .arg(&manifest_path).arg("--sourcedir=assets")
        .arg("--target").arg(output.join("lectern.gresource"))
        .status().expect("glib-compile-resources is required in the development image");
    assert!(status.success(), "Resource compilation failed");
}
