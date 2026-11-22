//! Developer diagnostic: run inside the installed sandbox with one disposable
//! portal-granted parent directory. Retains its uniquely named test projects.
use lectern::{model::{Deck,new_id},project};
use std::path::PathBuf;
fn run()->Result<(),String>{
    let parent=PathBuf::from(std::env::args_os().nth(1).ok_or("Pass a disposable portal-granted parent directory")?);
    if parent==std::path::Path::new("--chooser-hint") {
        let project=PathBuf::from(std::env::args_os().nth(2).ok_or("Pass a project directory")?);
        let hint=adw::glib::MainContext::default().block_on(lectern::portal::chooser_hint(&project,true)).ok_or("No host-visible hint available")?;
        println!("HOST PICKER HINT: {}",hint.display());return Ok(());
    }

    if let Some(existing)=std::env::args_os().nth(2){
        let previous=project::load(&PathBuf::from(existing))?;
        let alias=adw::glib::MainContext::default().block_on(lectern::portal::through_parent(&previous.location,&parent))?;
        let mut deck=previous.deck;deck.title.push_str(" renamed");
        let saved=project::save_renamed(&alias,&deck)?;
        if project::load(&saved.location.directory)?.deck!=deck{return Err("Granted-parent rename/reopen differs".into());}
        println!("PORTAL PARENT RENAME CHECK PASSED: {}",saved.location.directory.display());return Ok(());
    }

    println!("cwd: {:?}",std::env::current_dir());
    println!("parent: {}",parent.display());
    let mut deck=Deck::blank();deck.title=format!("Portal filesystem {}",new_id());
    let first=project::create_named(&parent,&deck)?;
    if project::load(&first.location.directory)?.deck!=deck{return Err("Initial reopen differs".into());}
    deck.slides[0].notes="Private portal persistence check".into();
    let changed=project::save(&first.location.directory,&deck,Some(&first.location.revision))?;
    if project::save(&first.location.directory,&deck,Some(&first.location.revision)).is_ok(){return Err("Stale revision was overwritten".into());}
    deck.title.push_str(" renamed");let renamed=project::save_renamed(&changed.location,&deck)?;
    if first.location.directory.exists() || project::load(&renamed.location.directory)?.deck!=deck{return Err("Rename/reopen differs".into());}
    let mut copy=deck.clone();copy.title.push_str(" copy");let copied=project::create_named(&parent,&copy)?;
    if project::create_named(&parent,&copy).is_ok(){return Err("Duplicate destination was overwritten".into());}
    let collision=project::named_collision(&parent,&copy.title)?.ok_or("Collision missing")?;
    copy.slides[0].notes.push_str(" replacement confirmed");let replaced=project::replace_confirmed(&collision,&copy)?;
    if project::load(&copied.location.directory)?.deck!=copy || project::load(&renamed.location.directory)?.deck!=deck{return Err("Save As changed original or confirmed replacement differs".into());}
    let checked=std::process::Command::new("/app/bin/lectern").arg("--check-project").arg(&replaced.location.directory).output().map_err(|e|e.to_string())?;
    if !checked.status.success(){return Err(String::from_utf8_lossy(&checked.stderr).into());}
    println!("{}",String::from_utf8_lossy(&checked.stdout));
    println!("PORTAL FILESYSTEM CHECK PASSED: {}",renamed.location.directory.display());
    Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("PORTAL FILESYSTEM CHECK FAILED: {e}");std::process::exit(1);}}
