use super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Electron",
        key: "electron",
        kind: Kind::Desktop,
        glyph: None,
        deps: &["electron"],
        files: &["electron-builder."],
    },
    Definition {
        name: "Tauri",
        key: "tauri",
        kind: Kind::Desktop,
        glyph: None,
        deps: &["tauri", "@tauri-apps/api"],
        files: &["tauri.conf.json"],
    },
    Definition {
        name: "Bevy",
        key: "bevy",
        kind: Kind::Desktop,
        glyph: None,
        deps: &["bevy"],
        files: &[],
    },
    Definition {
        name: "egui",
        key: "egui",
        kind: Kind::Desktop,
        glyph: None,
        deps: &["egui", "eframe"],
        files: &[],
    },
    Definition {
        name: "JavaFX",
        key: "javafx",
        kind: Kind::Desktop,
        glyph: None,
        deps: &["javafx"],
        files: &[],
    },
];
