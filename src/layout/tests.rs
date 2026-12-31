use super::*;

fn file(items: &str) -> String {
    format!(
        r#"{{"format":"openrecord.input-layout","version":1,"name":"Mine","width":4,"height":2,"items":[{items}]}}"#
    )
}

fn read(items: &str) -> Result<Layout, LayoutError> {
    Layout::read(file(items).as_bytes())
}

const W: &str = r#"{"type":"key","x":1,"y":0,"code":"KeyW"}"#;

#[test]
fn the_layouts_of_the_plugin_keep_the_rules() {
    for one in BuiltIn::ALL {
        assert_eq!(BuiltIn::of(one.name()), Some(one));
        for iso in [false, true] {
            Layout::read(one.file(iso).as_bytes())
                .unwrap_or_else(|error| panic!("{}: {error}", one.name()));
        }
    }
}

#[test]
fn a_european_keyboard_has_its_own_keys() {
    let codes = |iso| {
        let layout = Layout::read(BuiltIn::Full.file(iso).as_bytes()).unwrap();
        layout
            .items
            .into_iter()
            .map(|item| item.code)
            .collect::<Vec<_>>()
    };
    assert_eq!((codes(false).len(), codes(true).len()), (104, 105));
    assert!(codes(true).contains(&"IntlBackslash".to_owned()));
    assert!(!codes(false).contains(&"IntlBackslash".to_owned()));
}

#[test]
fn a_layout_says_which_devices_it_shows() {
    let devices = |one: BuiltIn| Layout::read(one.file(true).as_bytes()).unwrap().devices();
    assert_eq!(devices(BuiltIn::Sixty), [true, false, false]);
    assert_eq!(devices(BuiltIn::Mouse), [false, true, false]);
    assert_eq!(devices(BuiltIn::GamingMouse), [true, true, false]);
    assert_eq!(devices(BuiltIn::PadB), [false, false, true]);
}

#[test]
fn what_breaks_a_rule_is_refused_and_said_where() {
    assert!(read(W).is_ok());
    let wheel = r#"{"type":"wheel","x":0,"y":0}"#;
    let two = |item: &str| read(&format!("{W},{item}")).unwrap_err();
    let cases = [
        (
            r#"{"type":"key","x":0,"y":0,"code":"KeyÉ"}"#,
            LayoutError::Code(2),
        ),
        (r#"{"type":"key","x":0,"y":0}"#, LayoutError::Code(2)),
        (
            r#"{"type":"mouse-button","x":0,"y":0,"code":"9"}"#,
            LayoutError::Code(2),
        ),
        (
            r#"{"type":"wheel","x":0,"y":0,"code":"3"}"#,
            LayoutError::Code(2),
        ),
        (W, LayoutError::Twice(2)),
        (
            r#"{"type":"key","x":3.5,"y":0,"code":"KeyA"}"#,
            LayoutError::Place(2),
        ),
        (
            r#"{"type":"key","x":-1,"y":0,"code":"KeyA"}"#,
            LayoutError::Place(2),
        ),
        (
            r#"{"type":"key","x":0,"y":0,"w":0.1,"code":"KeyA"}"#,
            LayoutError::Place(2),
        ),
        (
            r#"{"type":"key","x":0,"y":0,"code":"KeyA","label":"漢"}"#,
            LayoutError::Label(2),
        ),
        (
            r#"{"type":"key","x":0,"y":0,"code":"KeyA","label":"123456789"}"#,
            LayoutError::Label(2),
        ),
        (
            r#"{"type":"stick","x":0,"y":0,"code":"left","label":"L"}"#,
            LayoutError::Label(2),
        ),
        (
            r#"{"type":"pad-button","x":0,"y":0,"code":"up","shape":"iso-enter"}"#,
            LayoutError::Shape(2),
        ),
        (
            r#"{"type":"key","x":0,"y":0,"code":"KeyA","color":"red"}"#,
            LayoutError::NotTheFormat(1),
        ),
        (
            r#"{"type":"key","x":0,"x":1,"y":0,"code":"KeyA"}"#,
            LayoutError::NotTheFormat(1),
        ),
        (
            r#"{"type":"screen","x":0,"y":0}"#,
            LayoutError::NotTheFormat(1),
        ),
        (
            r#"{"type":"key","x":"0","y":0,"code":"KeyA"}"#,
            LayoutError::NotTheFormat(1),
        ),
    ];
    for (item, error) in cases {
        assert_eq!(two(item), error, "{item}");
    }
    assert!(read(&format!("{W},{wheel}")).is_ok());
    assert_eq!(read(""), Err(LayoutError::Count));
}

#[test]
fn another_file_a_later_version_and_a_broken_one_are_told_apart() {
    let good = file(W);
    let with = |from: &str, to: &str| Layout::read(good.replace(from, to).as_bytes());
    assert_eq!(Layout::read(b"{}"), Err(LayoutError::AnotherFile));
    assert_eq!(with("input-layout", "scene"), Err(LayoutError::AnotherFile));
    assert_eq!(
        with("\"version\":1", "\"version\":2"),
        Err(LayoutError::AnotherVersion)
    );
    assert_eq!(
        with("\"version\":1", "\"version\":0"),
        Err(LayoutError::AnotherVersion)
    );
    assert_eq!(with("\"width\":4", "\"width\":400"), Err(LayoutError::Size));
    assert_eq!(with("Mine", ""), Err(LayoutError::Name));
    assert_eq!(
        with("\"name\"", "\"title\""),
        Err(LayoutError::NotTheFormat(1))
    );
    assert_eq!(
        Layout::read(b"{\n\n  nonsense"),
        Err(LayoutError::NotTheFormat(3))
    );
    assert_eq!(
        Layout::read(&vec![b' '; MAX_BYTES + 1]),
        Err(LayoutError::TooLarge)
    );
    let many = file(&vec![W; MAX_ITEMS + 1].join(","));
    assert_eq!(Layout::read(many.as_bytes()), Err(LayoutError::Count));
}

#[test]
fn every_error_can_be_drawn_in_both_languages_and_repeats_nothing_of_the_file() {
    let errors = [
        LayoutError::Unreadable,
        LayoutError::TooLarge,
        LayoutError::NotTheFormat(120),
        LayoutError::AnotherFile,
        LayoutError::AnotherVersion,
        LayoutError::Name,
        LayoutError::Size,
        LayoutError::Count,
        LayoutError::Place(160),
        LayoutError::Code(1),
        LayoutError::Twice(1),
        LayoutError::Label(1),
        LayoutError::Shape(1),
    ];
    for error in errors {
        for text in error.texts() {
            assert!(text.chars().all(font::knows), "{text}");
        }
    }
}

#[test]
fn the_schema_in_the_docs_is_the_one_of_the_program() {
    let written = include_str!("../../docs/layout.schema.json");
    let written: Value = serde_json::from_str(written).unwrap();
    assert_eq!(written, schema(), "write it again: input-overlay --schema");
}
