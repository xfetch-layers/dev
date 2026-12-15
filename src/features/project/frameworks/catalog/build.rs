use super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Vite",
        key: "vite",
        kind: Kind::Build,
        glyph: None,
        deps: &["vite"],
        files: &["vite.config."],
    },
    Definition {
        name: "Webpack",
        key: "webpack",
        kind: Kind::Build,
        glyph: None,
        deps: &["webpack"],
        files: &["webpack.config."],
    },
    Definition {
        name: "Rollup",
        key: "rollup",
        kind: Kind::Build,
        glyph: None,
        deps: &["rollup"],
        files: &[],
    },
    Definition {
        name: "esbuild",
        key: "esbuild",
        kind: Kind::Build,
        glyph: None,
        deps: &["esbuild"],
        files: &[],
    },
    Definition {
        name: "Nx",
        key: "nx",
        kind: Kind::Build,
        glyph: None,
        deps: &["nx"],
        files: &[],
    },
    Definition {
        name: "Turborepo",
        key: "turborepo",
        kind: Kind::Build,
        glyph: None,
        deps: &["turbo"],
        files: &[],
    },
];
