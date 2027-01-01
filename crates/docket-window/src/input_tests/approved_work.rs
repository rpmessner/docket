use super::*;

#[test]
fn parent_numbers_use_the_epic_not_the_child() {
    let mut s = Session::sized(658., 960.).on_list();
    s.copy_number("test-1");
    assert_eq!(s.clipboard().as_deref(), Some("test-1"));
}
