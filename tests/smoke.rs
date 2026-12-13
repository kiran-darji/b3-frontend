// Integration tests: each file in tests/ is compiled as a separate crate
// and can only use the public API of the library.

#[test]
fn greeting_mentions_project() {
    assert!(bbb_frontend::greeting().contains("bbb-frontend"));
}
