use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Spring Boot",
        key: "springboot",
        kind: Kind::Backend,
        glyph: None,
        deps: &["spring-boot"],
        files: &[],
    },
    Definition {
        name: "Quarkus",
        key: "quarkus",
        kind: Kind::Backend,
        glyph: None,
        deps: &["quarkus"],
        files: &[],
    },
    Definition {
        name: "Micronaut",
        key: "micronaut",
        kind: Kind::Backend,
        glyph: None,
        deps: &["micronaut"],
        files: &[],
    },
];
