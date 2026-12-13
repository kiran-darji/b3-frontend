// Integration tests: each file in tests/ is compiled as a separate crate
// and can only use the public API of the library.

#[test]
fn site_name_is_set() {
    assert_eq!(
        b3_frontend::SITE_NAME,
        "Breadboards, Bare metal, and Backpropagation"
    );
}
