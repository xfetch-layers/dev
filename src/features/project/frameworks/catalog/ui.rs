use super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "Tailwind CSS",
        key: "tailwind",
        kind: Kind::Ui,
        glyph: None,
        deps: &["tailwindcss"],
        files: &["tailwind.config."],
    },
    Definition {
        name: "Bootstrap",
        key: "bootstrap",
        kind: Kind::Ui,
        glyph: None,
        deps: &["bootstrap"],
        files: &[],
    },
    Definition {
        name: "Material UI",
        key: "mui",
        kind: Kind::Ui,
        glyph: None,
        deps: &["@mui/material"],
        files: &[],
    },
    Definition {
        name: "Chakra UI",
        key: "chakra",
        kind: Kind::Ui,
        glyph: None,
        deps: &["@chakra-ui/react"],
        files: &[],
    },
    Definition {
        name: "Ant Design",
        key: "antd",
        kind: Kind::Ui,
        glyph: None,
        deps: &["antd"],
        files: &[],
    },
    Definition {
        name: "shadcn/ui",
        key: "shadcn",
        kind: Kind::Ui,
        glyph: None,
        deps: &[],
        files: &["components.json"],
    },
];
