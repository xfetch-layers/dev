use super::{Definition, Kind};

pub(super) static ENTRIES: &[Definition] = &[
    Definition {
        name: "PyTorch",
        key: "pytorch",
        kind: Kind::Ml,
        glyph: None,
        deps: &["torch"],
        files: &[],
    },
    Definition {
        name: "TensorFlow",
        key: "tensorflow",
        kind: Kind::Ml,
        glyph: None,
        deps: &["tensorflow"],
        files: &[],
    },
    Definition {
        name: "scikit-learn",
        key: "scikitlearn",
        kind: Kind::Ml,
        glyph: None,
        deps: &["scikit-learn"],
        files: &[],
    },
    Definition {
        name: "Streamlit",
        key: "streamlit",
        kind: Kind::Ml,
        glyph: None,
        deps: &["streamlit"],
        files: &[],
    },
];
