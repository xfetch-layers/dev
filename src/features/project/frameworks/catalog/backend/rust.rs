use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Axum",
        key: "axum",
        kind: Kind::Backend,
        glyph: None,
        deps: &["axum"],
        files: &[],
    },
    Definition {
        name: "Actix Web",
        key: "actixweb",
        kind: Kind::Backend,
        glyph: None,
        deps: &["actix-web"],
        files: &[],
    },
    Definition {
        name: "Rocket",
        key: "rocket",
        kind: Kind::Backend,
        glyph: None,
        deps: &["rocket"],
        files: &[],
    },
    Definition {
        name: "Warp",
        key: "warp",
        kind: Kind::Backend,
        glyph: None,
        deps: &["warp"],
        files: &[],
    },
];
