use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "SvelteKit",
        key: "sveltekit",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["@sveltejs/kit"],
        files: &[],
    },
    Definition {
        name: "Astro",
        key: "astro",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["astro"],
        files: &["astro.config."],
    },
    Definition {
        name: "SolidJS",
        key: "solid",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["solid-js"],
        files: &[],
    },
    Definition {
        name: "Preact",
        key: "preact",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["preact"],
        files: &[],
    },
    Definition {
        name: "Remix",
        key: "remix",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["@remix-run/react", "@remix-run/node", "@remix-run/dev"],
        files: &["remix.config."],
    },
    Definition {
        name: "Ember",
        key: "ember",
        kind: Kind::Frontend,
        glyph: None,
        deps: &["ember-source"],
        files: &["ember-cli-build.js"],
    },
    Definition {
        name: "Blazor",
        key: "blazor",
        kind: Kind::Frontend,
        glyph: None,
        deps: &[
            "blazor",
            "microsoft.aspnetcore.components.webassembly",
            "microsoft.aspnetcore.components",
        ],
        files: &[],
    },
];
