use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "React",
        key: "react",
        kind: Kind::Frontend,
        glyph: Some('\u{e7ba}'),
        deps: &["react", "react-dom", "@types/react"],
        files: &[],
    },
    Definition {
        name: "Next.js",
        key: "nextjs",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["next"],
        files: &["next.config."],
    },
    Definition {
        name: "Vue.js",
        key: "vue",
        kind: Kind::Frontend,
        glyph: Some('\u{e6a0}'),
        deps: &["vue"],
        files: &["vue.config."],
    },
    Definition {
        name: "Nuxt",
        key: "nuxt",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["nuxt"],
        files: &["nuxt.config."],
    },
    Definition {
        name: "Angular",
        key: "angular",
        kind: Kind::Frontend,
        glyph: Some('\u{e753}'),
        deps: &["@angular/core", "@angular/cli"],
        files: &["angular.json"],
    },
    Definition {
        name: "Svelte",
        key: "svelte",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["svelte"],
        files: &["svelte.config."],
    },
];
