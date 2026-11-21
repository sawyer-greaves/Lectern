//! Development fixture for native reopen/geometry verification. Never replaces a folder.
use lectern::{model::Deck, project, samples};

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().ok_or("Usage: roundtrip_fixture <new-folder> [blank]")?;
    let blank = args.next().is_some_and(|arg| arg == "blank");
    let mut deck = if blank { Deck::blank() } else { samples::deck() };
    if !blank {
        deck.slides[0].elements[0].rect.x = 73.12345678912345;
        deck.slides[1].elements[1].rect.y = 171.875;
        deck.slides[2].elements[4].rect.width = 1100.125;
    }
    let path = std::path::Path::new(&path);
    std::fs::create_dir(path).map_err(|error| format!("Choose a new fixture folder: {error}"))?;
    project::save(path, &deck, None)?;
    if project::load(path)?.deck != deck { return Err("Round-trip comparison failed.".into()); }
    println!("Saved and reopened {} slides in {}", deck.slides.len(), path.display());
    Ok(())
}
