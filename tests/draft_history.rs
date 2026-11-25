use lectern::draft_history::History;
#[test]
fn grouping_undo_redo_branch_and_reset_are_independent() {
    let mut h = History::new("initial".to_string());
    h.record("typed a".into(), false);
    h.record("typed ab".into(), true);
    assert_eq!(h.undo().as_deref(), Some("initial"));
    assert_eq!(h.redo().as_deref(), Some("typed ab"));
    h.undo();
    h.record("different".into(), false);
    assert!(!h.can_redo());
    assert_eq!(h.undo().as_deref(), Some("initial"));
    h.reset("measured baseline".into());
    assert!(!h.can_undo());
    assert!(!h.can_redo());
}
#[test]
fn complete_drags_are_separate_steps_noops_preserve_redo_and_history_is_bounded() {
    let mut h = History::new(0);
    for i in 1..=150 {
        h.record(i, false);
    }
    let mut n = 0;
    while h.undo().is_some() {
        n += 1;
    }
    assert_eq!(n, 100);
    h.record(50, false);
    assert!(h.can_redo());
    assert_eq!(h.redo(), Some(51));
}
#[test]
fn zip_selection_has_actionable_message_and_real_zip_named_folders_still_open() {
    use lectern::{
        model::{Deck, new_id},
        project,
    };
    let root = std::env::temp_dir().join(format!("lectern-open-zip-{}", new_id()));
    std::fs::create_dir(&root).unwrap();
    let zip = root.join("talk.ZIP");
    std::fs::write(&zip, b"PK").unwrap();
    assert!(
        project::load(&zip)
            .err()
            .unwrap()
            .contains("Extract the ZIP first")
    );
    let folder = root.join("real-project.zip");
    std::fs::create_dir(&folder).unwrap();
    project::save(&folder, &Deck::blank(), None).unwrap();
    assert!(project::load(&folder).is_ok());
}
