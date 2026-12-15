use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Django",
        key: "django",
        kind: Kind::Backend,
        glyph: None,
        deps: &["django"],
        files: &["manage.py"],
    },
    Definition {
        name: "Flask",
        key: "flask",
        kind: Kind::Backend,
        glyph: None,
        deps: &["flask"],
        files: &[],
    },
    Definition {
        name: "FastAPI",
        key: "fastapi",
        kind: Kind::Backend,
        glyph: None,
        deps: &["fastapi"],
        files: &[],
    },
];
