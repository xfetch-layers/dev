use super::super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Gin",
        key: "gin",
        kind: Kind::Backend,
        glyph: None,
        deps: &["github.com/gin-gonic/gin"],
        files: &[],
    },
    Definition {
        name: "Echo",
        key: "echo",
        kind: Kind::Backend,
        glyph: None,
        deps: &["github.com/labstack/echo"],
        files: &[],
    },
    Definition {
        name: "Fiber",
        key: "fiber",
        kind: Kind::Backend,
        glyph: None,
        deps: &["github.com/gofiber/fiber"],
        files: &[],
    },
    Definition {
        name: "Chi",
        key: "chi",
        kind: Kind::Backend,
        glyph: None,
        deps: &["github.com/go-chi/chi"],
        files: &[],
    },
    Definition {
        name: "GORM",
        key: "gorm",
        kind: Kind::Backend,
        glyph: None,
        deps: &["gorm.io/gorm"],
        files: &[],
    },
];
