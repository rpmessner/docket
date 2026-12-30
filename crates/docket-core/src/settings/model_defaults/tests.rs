use super::{AUTOMATIC, Catalog, Choices, Kind, OPUS, SOL, SONNET, Status, Store};

const AGY: &str = "agy:gemini-4-neon";
const CODEX: &str = "codex:gpt-6.2-sol";

fn machine(listed: &[&str], limited: &[&str], order: &[&str]) -> Catalog {
    let names = |ids: &[&str]| ids.iter().copied().map(str::to_owned).collect::<Vec<_>>();
    Catalog::new(
        names(listed).into_iter().collect(),
        names(limited).into_iter().collect(),
        names(order),
    )
}

#[test]
fn agy_is_offered_for_project_coordinators_and_chat_but_not_issue_chat() {
    let catalog = machine(&[SOL, AGY, CODEX, OPUS, SONNET], &[], &[]);
    let ids = |kind| {
        catalog
            .options(kind)
            .into_iter()
            .map(|model| model.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(Kind::Builds), [OPUS, SONNET, AGY, CODEX, SOL]);
    assert_eq!(ids(Kind::Coordinators), [OPUS, SONNET, AGY]);
    assert_eq!(
        catalog
            .resolve(Kind::Coordinators, AGY, false)
            .model
            .unwrap()
            .id,
        AGY
    );
    assert_eq!(ids(Kind::Chats), [AUTOMATIC, OPUS, SONNET, AGY]);
    assert_eq!(
        catalog.resolve(Kind::Chats, AGY, false).model.unwrap().id,
        AGY
    );
    assert_eq!(
        catalog.resolve(Kind::Chats, AGY, true).model.unwrap().id,
        SONNET
    );
}

#[test]
fn a_saved_agy_coordinator_never_falls_back_to_claude() {
    let catalog = machine(&[OPUS, SONNET], &[], &[]);
    let next = catalog.resolve(Kind::Coordinators, AGY, false);
    assert_eq!(next.status, Status::Missing);
    assert_eq!(next.model, None);
}

#[test]
fn automatic_chat_uses_the_default_for_each_chat_kind() {
    let catalog = machine(&[OPUS, SONNET], &[], &[]);
    assert_eq!(
        catalog
            .resolve(Kind::Chats, AUTOMATIC, false)
            .model
            .unwrap()
            .id,
        OPUS
    );
    assert_eq!(
        catalog
            .resolve(Kind::Chats, AUTOMATIC, true)
            .model
            .unwrap()
            .id,
        SONNET
    );
}

#[test]
fn a_limited_build_skips_unlisted_models_in_dispatch_order() {
    let catalog = machine(&[SOL, SONNET, OPUS], &[SOL], &[OPUS, SOL, AGY, SONNET]);
    let next = catalog.resolve(Kind::Builds, SOL, false);
    assert_eq!(next.status, Status::Limited);
    let model = next.model.unwrap();
    assert_eq!(model.name, "Claude Sonnet 5.5");
    assert_eq!(model.harness, "Claude Code");
}

#[test]
fn a_missing_choice_prefers_the_starting_model_without_overwriting_it() {
    let catalog = machine(&[SOL, SONNET], &[], &[SONNET, SOL]);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path());
    let start = store.read().unwrap();
    let mut saved = start.clone();
    saved.builds = AGY.into();
    store
        .save(&start, &saved, &machine(&[AGY], &[], &[]))
        .unwrap();
    let next = catalog.resolve(Kind::Builds, &store.read().unwrap().builds, false);
    assert_eq!(next.status, Status::Missing);
    assert_eq!(next.model.unwrap().id, SOL);
    assert_eq!(store.read().unwrap().builds, AGY);
}

#[test]
fn no_eligible_fallback_does_not_offer_a_build_harness_for_chats() {
    let catalog = machine(&[OPUS, SOL], &[OPUS], &[SOL]);
    let next = catalog.resolve(Kind::Chats, OPUS, false);
    assert_eq!(next.status, Status::Limited);
    assert_eq!(next.model, None);
}

#[test]
fn saving_a_different_row_keeps_an_unlisted_saved_choice() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path());
    let original = Choices::default();
    let changed = Choices {
        chats: SONNET.into(),
        ..original.clone()
    };
    store
        .save(&original, &changed, &machine(&[SONNET], &[], &[]))
        .unwrap();
    assert_eq!(store.read().unwrap(), changed);
}

#[test]
fn stale_editor_cannot_clobber_another_editor() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path());
    let catalog = machine(&[OPUS, SONNET], &[], &[]);
    let original = Choices::default();
    let first = Choices {
        chats: OPUS.into(),
        ..original.clone()
    };
    let stale = Choices {
        chats: SONNET.into(),
        ..original.clone()
    };
    store.save(&original, &first, &catalog).unwrap();
    assert!(store.save(&original, &stale, &catalog).is_err());
    assert_eq!(store.read().unwrap(), first);
}
