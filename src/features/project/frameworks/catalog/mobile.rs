use super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "React Native",
        key: "reactnative",
        kind: Kind::Mobile,
        glyph: None,
        deps: &["react-native"],
        files: &["metro.config."],
    },
    Definition {
        name: "Expo",
        key: "expo",
        kind: Kind::Mobile,
        glyph: None,
        deps: &["expo"],
        files: &[],
    },
    Definition {
        name: "Flutter",
        key: "flutter",
        kind: Kind::Mobile,
        glyph: None,
        deps: &["flutter"],
        files: &[],
    },
    Definition {
        name: "Ionic",
        key: "ionic",
        kind: Kind::Mobile,
        glyph: None,
        deps: &["@ionic/react", "@ionic/angular", "@ionic/vue"],
        files: &[],
    },
    Definition {
        name: "Android",
        key: "android",
        kind: Kind::Mobile,
        glyph: Some('\u{e70e}'),
        deps: &["com.android.application", "com.android.library", "androidx"],
        files: &["androidmanifest.xml"],
    },
    Definition {
        name: ".NET MAUI",
        key: "maui",
        kind: Kind::Mobile,
        glyph: None,
        deps: &["microsoft.maui", "maui"],
        files: &[],
    },
];
