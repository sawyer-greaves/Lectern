use std::{fs, os::unix::fs::{symlink, PermissionsExt}, path::PathBuf, process::Command};
use lectern::{model::*, project, samples};

struct TestFolder(PathBuf);
impl TestFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lectern-test-{}", new_id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TestFolder { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[test]
fn three_slides_survive_atomic_save_and_a_fresh_process() {
    let dir = TestFolder::new();
    let mut deck = samples::deck();
    deck.slides[0].elements[0].rect.x = 73.12345678912345;
    deck.slides[1].elements[1].rect.y = 171.875;
    deck.slides[2].elements[4].rect.width = 1100.125;
    deck.math_macros.insert("\\R".into(), "\\mathbb{R}".into());
    let saved = project::save(&dir.0, &deck, None).unwrap();
    assert!(saved.durability_warning.is_none());
    let status = Command::new(env!("CARGO_BIN_EXE_lectern")).arg("--check-project").arg(&dir.0).output().unwrap();
    assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
    assert!(String::from_utf8_lossy(&status.stdout).contains("3 slides; 15 elements"));
    let reopened = project::load(&dir.0.join("deck.json")).unwrap();
    assert_eq!(reopened.deck, deck);
    assert!(dir.0.join("assets").is_dir() && dir.0.join("exports").is_dir());
    assert!(!String::from_utf8_lossy(&saved.location.revision).contains("<html"));
    assert!(!fs::read_dir(&dir.0).unwrap().any(|entry| entry.unwrap().path().extension().is_some_and(|ext| ext == "tmp")));
}

#[test]
fn invalid_operations_leave_the_authoritative_deck_unchanged() {
    let mut deck = samples::deck();
    let initial = deck.clone();
    assert!(deck.apply(Operation::Move { slide_id: "slide-0".into(), element_id: "slide-0-title".into(), x: f64::NAN, y: 20.0 }).is_err());
    assert_eq!(deck, initial);
    assert!(deck.apply(Operation::Resize { slide_id: "slide-0".into(), element_id: "slide-0-title".into(), width: 5000.0, height: 10.0 }).is_err());
    assert_eq!(deck, initial);
    deck.apply(Operation::Move { slide_id: "slide-0".into(), element_id: "slide-0-title".into(), x: 80.25, y: 180.125 }).unwrap();
    assert_eq!(deck.slides[0].elements[1].rect.x, 80.25);
    assert_eq!(deck.slides[0].elements[1].id, initial.slides[0].elements[1].id);
}

#[test]
fn invalid_references_duplicate_ids_geometry_and_styles_are_rejected() {
    for change in 0..5 {
        let mut deck = samples::deck();
        match change {
            0 => deck.slides[1].id = deck.slides[0].id.clone(),
            1 => deck.slides[0].section_id = Some("missing-section".into()),
            2 => deck.slides[0].elements[0].rect.width = -1.0,
            3 => if let Content::Text { style, .. } = &mut deck.slides[0].elements[0].content { style.color = "red;position:fixed".into(); },
            _ => deck.slides[0].elements[0].content = Content::Figure { asset_id: "unknown".into() },
        }
        assert!(deck.validate().is_err(), "case {change}");
    }
}

#[test]
fn malformed_future_and_unknown_field_documents_fail_without_mutating_files() {
    let dir = TestFolder::new();
    let mut document = serde_json::to_value(samples::deck()).unwrap();
    document["schema_version"] = 99.into();
    let bytes = serde_json::to_vec(&document).unwrap();
    fs::write(dir.0.join("deck.json"), &bytes).unwrap();
    assert!(project::load(&dir.0).err().unwrap().contains("Unsupported deck schema"));
    assert_eq!(fs::read(dir.0.join("deck.json")).unwrap(), bytes);
    document["schema_version"] = 1.into();
    document["unknown_future_field"] = true.into();
    assert!(project::decode(&serde_json::to_vec(&document).unwrap()).is_err());
    assert!(project::decode(b"{ definitely not json }").is_err());
}

#[test]
fn conflicts_and_invalid_saves_preserve_the_previous_project() {
    let dir = TestFolder::new();
    let deck = samples::deck();
    let saved = project::save(&dir.0, &deck, None).unwrap();
    assert!(project::save(&dir.0, &deck, None).is_err());
    let mut invalid = deck.clone();
    invalid.slides.clear();
    assert!(project::save(&dir.0, &invalid, Some(&saved.location.revision)).is_err());
    assert_eq!(fs::read(dir.0.join("deck.json")).unwrap(), saved.location.revision);
    let external = b"external editor changed this file";
    fs::write(dir.0.join("deck.json"), external).unwrap();
    assert!(project::save(&dir.0, &deck, Some(&saved.location.revision)).err().unwrap().contains("changed on disk"));
    assert_eq!(fs::read(dir.0.join("deck.json")).unwrap(), external);
}

#[test]
fn a_successful_update_can_be_reopened_with_unchanged_ids() {
    let dir = TestFolder::new();
    let mut deck = samples::deck();
    let first = project::save(&dir.0, &deck, None).unwrap();
    deck.title = "Saved research".into();
    let second = project::save(&dir.0, &deck, Some(&first.location.revision)).unwrap();
    assert_ne!(first.location.revision, second.location.revision);
    assert_eq!(project::load(&dir.0).unwrap().deck, deck);
}

#[test]
fn unsafe_asset_paths_and_symlinked_project_members_are_rejected() {
    for path in ["../secret.svg", "/tmp/secret.svg", "assets/../../secret.svg", "assets/figure\\bad.svg"] {
        assert!(!safe_project_path(path));
    }
    assert!(safe_project_path("assets/figures/plot.svg"));
    let dir = TestFolder::new();
    let outside = TestFolder::new();
    let bytes = serde_json::to_vec(&samples::deck()).unwrap();
    fs::write(outside.0.join("private.json"), &bytes).unwrap();
    symlink(outside.0.join("private.json"), dir.0.join("deck.json")).unwrap();
    assert!(project::load(&dir.0).is_err());
    assert!(project::save(&dir.0, &samples::deck(), None).is_err());
    assert_eq!(fs::read(outside.0.join("private.json")).unwrap(), bytes);
}

#[test]
fn linked_asset_metadata_survives_without_reading_external_files() {
    let dir = TestFolder::new();
    let mut deck = samples::deck();
    deck.assets.push(LinkedAsset { id: "asset-chart".into(), media_type: MediaType::Svg,
        source: AssetSource::External { path: "/not-selected-or-read/chart.svg".into() } });
    deck.slides[0].elements[3].content = Content::Figure { asset_id: "asset-chart".into() };
    project::save(&dir.0, &deck, None).unwrap();
    assert_eq!(project::load(&dir.0).unwrap().deck, deck);
}

#[test]
fn busy_readonly_and_oversized_projects_fail_safely() {
    let dir = TestFolder::new();
    let deck = samples::deck();
    let first = project::save(&dir.0, &deck, None).unwrap();
    let lock = fs::OpenOptions::new().read(true).write(true).open(dir.0.join(".lectern.lock")).unwrap();
    lock.try_lock().unwrap();
    assert!(project::save(&dir.0, &deck, Some(&first.location.revision)).is_err());
    drop(lock);
    fs::set_permissions(dir.0.join("deck.json"), fs::Permissions::from_mode(0o400)).unwrap();
    assert!(project::save(&dir.0, &deck, Some(&first.location.revision)).is_err());
    fs::set_permissions(dir.0.join("deck.json"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::OpenOptions::new().write(true).open(dir.0.join("deck.json")).unwrap().set_len(project::MAX_DECK_BYTES as u64 + 1).unwrap();
    assert!(project::load(&dir.0).err().unwrap().contains("size limit"));
}
