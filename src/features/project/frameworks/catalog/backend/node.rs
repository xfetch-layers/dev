use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Express",
        key: "express",
        kind: Kind::Backend,
        glyph: None,
        deps: &["express"],
        files: &[],
    },
    Definition {
        name: "Fastify",
        key: "fastify",
        kind: Kind::Backend,
        glyph: None,
        deps: &["fastify"],
        files: &[],
    },
    Definition {
        name: "Koa",
        key: "koa",
        kind: Kind::Backend,
        glyph: None,
        deps: &["koa"],
        files: &[],
    },
    Definition {
        name: "NestJS",
        key: "nestjs",
        kind: Kind::Backend,
        glyph: None,
        deps: &["@nestjs/core", "@nestjs/common"],
        files: &[],
    },
    Definition {
        name: "Hono",
        key: "hono",
        kind: Kind::Backend,
        glyph: None,
        deps: &["hono"],
        files: &[],
    },
];
