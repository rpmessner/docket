use super::{Arc, BTreeMap, Event, Gallery, ImageRequest, State, TABLE, images, step};

#[test]
fn one_request_per_gallery_and_only_its_own_reply_can_settle() {
    for row in TABLE {
        for &from in row.from {
            let allowed = matches!(
                (from, row.event),
                (State::Idle, Event::Demand) | (State::Fetching, Event::Reply)
            );
            assert_eq!(step(from, row.event).is_ok(), allowed);
        }
    }
    let mut gallery = Gallery {
        source: Arc::new(ImageRequest {
            v: 1,
            read: "detail".into(),
            store: "home".into(),
            project: "alpha".into(),
            target: "app-1".into(),
            version: "version".into(),
            image: String::new(),
        }),
        visible: images::Visibility::default(),
        urls: vec!["preview".into()],
        loaded: BTreeMap::new(),
        pending: None,
        card: None,
        first: 0,
        body: None,
    };
    let job = gallery.next(None).unwrap();
    assert!(gallery.next(None).is_none());
    gallery.finish(&Arc::new(job.as_ref().clone()), Err("old reply"));
    assert_eq!(gallery.state(), State::Fetching);
    assert!(gallery.loaded.is_empty());
    gallery.finish(&job, Err("offline"));
    assert_eq!(gallery.state(), State::Idle);
    assert!(matches!(
        gallery.loaded.get("preview"),
        Some(Err("offline"))
    ));
    assert!(gallery.next(None).is_none());
}
