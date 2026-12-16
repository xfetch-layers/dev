// Copyright (C) 2026 x@xscriptor.com
// SPDX-License-Identifier: GPL-3.0-only

mod adoc;
mod asyncapi;
mod bib;
mod css;
mod csv;
mod diff;
mod dockerfile;
mod env;
mod graphql;
mod hcl;
mod html;
mod ics;
mod ini;
mod json;
mod json5;
mod jsonc;
mod jsonl;
mod jsonschema;
mod kdl;
pub mod md;
mod openapi;
mod org;
mod po;
mod properties;
mod proto;
mod ron;
mod rst;
mod sql;
mod srt;
mod svg;
mod tex;
mod text;
mod toml;
mod tsv;
mod typ;
mod util;
mod vtt;
mod xml;
mod yaml;

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocFormat {
    OpenApi,
    AsyncApi,
    JsonSchema,
    Json,
    Jsonc,
    Json5,
    Jsonl,
    Toml,
    Yaml,
    Markdown,
    Svg,
    Xml,
    Ini,
    Properties,
    Env,
    Csv,
    Tsv,
    Hcl,
    Kdl,
    Graphql,
    Sql,
    Proto,
    Html,
    Rst,
    Asciidoc,
    Org,
    Tex,
    Typst,
    Text,
    Po,
    Bib,
    Diff,
    Srt,
    Vtt,
    Ics,
    Css,
    Dockerfile,
    Ron,
}

impl DocFormat {
    pub const ALL: &'static [DocFormat] = &[
        Self::OpenApi,
        Self::AsyncApi,
        Self::JsonSchema,
        Self::Json,
        Self::Jsonc,
        Self::Json5,
        Self::Jsonl,
        Self::Toml,
        Self::Yaml,
        Self::Markdown,
        Self::Svg,
        Self::Xml,
        Self::Ini,
        Self::Properties,
        Self::Env,
        Self::Csv,
        Self::Tsv,
        Self::Hcl,
        Self::Kdl,
        Self::Graphql,
        Self::Sql,
        Self::Proto,
        Self::Html,
        Self::Rst,
        Self::Asciidoc,
        Self::Org,
        Self::Tex,
        Self::Typst,
        Self::Text,
        Self::Po,
        Self::Bib,
        Self::Diff,
        Self::Srt,
        Self::Vtt,
        Self::Ics,
        Self::Css,
        Self::Dockerfile,
        Self::Ron,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::OpenApi => "openapi",
            Self::AsyncApi => "asyncapi",
            Self::JsonSchema => "jsonschema",
            Self::Json => "json",
            Self::Jsonc => "jsonc",
            Self::Json5 => "json5",
            Self::Jsonl => "jsonl",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Markdown => "md",
            Self::Svg => "svg",
            Self::Xml => "xml",
            Self::Ini => "ini",
            Self::Properties => "properties",
            Self::Env => "env",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Hcl => "hcl",
            Self::Kdl => "kdl",
            Self::Graphql => "graphql",
            Self::Sql => "sql",
            Self::Proto => "proto",
            Self::Html => "html",
            Self::Rst => "rst",
            Self::Asciidoc => "adoc",
            Self::Org => "org",
            Self::Tex => "tex",
            Self::Typst => "typ",
            Self::Text => "text",
            Self::Po => "po",
            Self::Bib => "bib",
            Self::Diff => "diff",
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Ics => "ics",
            Self::Css => "css",
            Self::Dockerfile => "dockerfile",
            Self::Ron => "ron",
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::OpenApi => &["openapi"],
            Self::AsyncApi => &["asyncapi"],
            Self::JsonSchema => &["jsonschema", "schema"],
            Self::Json => &["json", "geojson", "webmanifest", "ipynb", "har", "avsc"],
            Self::Jsonc => &["jsonc"],
            Self::Json5 => &["json5"],
            Self::Jsonl => &["jsonl", "ndjson"],
            Self::Toml => &["toml"],
            Self::Yaml => &["yaml", "yml"],
            Self::Markdown => &["md", "markdown", "mdown", "mkd", "mdx"],
            Self::Svg => &["svg"],
            Self::Xml => &[
                "xml", "xhtml", "xsl", "xslt", "rss", "atom", "plist", "csproj", "vbproj",
                "fsproj", "props", "targets", "xaml", "xsd", "wsdl", "resx", "gpx", "kml", "xul",
                "xht",
            ],
            Self::Ini => &["ini", "cfg", "conf", "editorconfig", "desktop"],
            Self::Properties => &["properties"],
            Self::Env => &["env"],
            Self::Csv => &["csv"],
            Self::Tsv => &["tsv", "tab"],
            Self::Hcl => &["hcl", "tf", "tfvars", "nomad"],
            Self::Kdl => &["kdl"],
            Self::Graphql => &["graphql", "gql"],
            Self::Sql => &["sql", "ddl", "dml"],
            Self::Proto => &["proto"],
            Self::Html => &["html", "htm", "shtml"],
            Self::Rst => &["rst", "rest"],
            Self::Asciidoc => &["adoc", "asciidoc"],
            Self::Org => &["org"],
            Self::Tex => &["tex", "latex", "sty", "cls"],
            Self::Typst => &["typ"],
            Self::Text => &["txt", "text", "log"],
            Self::Po => &["po", "pot"],
            Self::Bib => &["bib", "bibtex"],
            Self::Diff => &["diff", "patch"],
            Self::Srt => &["srt"],
            Self::Vtt => &["vtt"],
            Self::Ics => &["ics", "ical", "ifb"],
            Self::Css => &["css", "scss", "less"],
            Self::Dockerfile => &["dockerfile", "containerfile"],
            Self::Ron => &["ron"],
        }
    }

    fn special_filename(self, name: &str) -> bool {
        match self {
            Self::OpenApi => matches!(
                name,
                "openapi.json"
                    | "openapi.yaml"
                    | "openapi.yml"
                    | "swagger.json"
                    | "swagger.yaml"
                    | "swagger.yml"
            ),
            Self::AsyncApi => matches!(name, "asyncapi.json" | "asyncapi.yaml" | "asyncapi.yml"),
            Self::JsonSchema => {
                name.ends_with(".schema.json")
                    || name.ends_with(".schema.yaml")
                    || name.ends_with(".schema.yml")
            }
            Self::Toml => name == "cargo.lock",
            Self::Ini => matches!(name, ".editorconfig" | ".gitconfig" | ".npmrc"),
            Self::Env => name == ".env" || name.starts_with(".env."),
            Self::Dockerfile => {
                matches!(name, "dockerfile" | "containerfile")
                    || name.ends_with(".dockerfile")
                    || name.ends_with(".containerfile")
            }
            _ => false,
        }
    }

    pub fn matches_path(self, path: &Path) -> bool {
        if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
            let lower = name.to_ascii_lowercase();
            if self.special_filename(&lower) {
                return true;
            }
        }
        let Some(extension) = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase)
        else {
            return false;
        };
        self.extensions().contains(&extension.as_str())
    }
}

pub fn parse_format(value: &str) -> Option<DocFormat> {
    match value.to_ascii_lowercase().as_str() {
        "openapi" | "swagger" => Some(DocFormat::OpenApi),
        "asyncapi" => Some(DocFormat::AsyncApi),
        "jsonschema" | "json-schema" | "schema" => Some(DocFormat::JsonSchema),
        "json" => Some(DocFormat::Json),
        "jsonc" => Some(DocFormat::Jsonc),
        "json5" => Some(DocFormat::Json5),
        "jsonl" | "ndjson" => Some(DocFormat::Jsonl),
        "toml" => Some(DocFormat::Toml),
        "yaml" | "yml" => Some(DocFormat::Yaml),
        "markdown" | "md" | "mdown" | "mkd" | "mdx" => Some(DocFormat::Markdown),
        "svg" => Some(DocFormat::Svg),
        "xml" => Some(DocFormat::Xml),
        "ini" | "editorconfig" => Some(DocFormat::Ini),
        "properties" => Some(DocFormat::Properties),
        "env" | "dotenv" => Some(DocFormat::Env),
        "csv" => Some(DocFormat::Csv),
        "tsv" | "tab" => Some(DocFormat::Tsv),
        "hcl" | "terraform" | "tf" => Some(DocFormat::Hcl),
        "kdl" => Some(DocFormat::Kdl),
        "graphql" | "gql" => Some(DocFormat::Graphql),
        "sql" => Some(DocFormat::Sql),
        "proto" | "protobuf" => Some(DocFormat::Proto),
        "html" | "htm" => Some(DocFormat::Html),
        "rst" | "restructuredtext" => Some(DocFormat::Rst),
        "adoc" | "asciidoc" => Some(DocFormat::Asciidoc),
        "org" => Some(DocFormat::Org),
        "tex" | "latex" => Some(DocFormat::Tex),
        "typ" | "typst" => Some(DocFormat::Typst),
        "text" | "txt" | "plain" => Some(DocFormat::Text),
        "po" | "pot" | "gettext" => Some(DocFormat::Po),
        "bib" | "bibtex" => Some(DocFormat::Bib),
        "diff" | "patch" => Some(DocFormat::Diff),
        "srt" => Some(DocFormat::Srt),
        "vtt" | "webvtt" => Some(DocFormat::Vtt),
        "ics" | "ical" | "icalendar" => Some(DocFormat::Ics),
        "css" | "scss" | "less" => Some(DocFormat::Css),
        "dockerfile" | "containerfile" => Some(DocFormat::Dockerfile),
        "ron" => Some(DocFormat::Ron),
        _ => None,
    }
}

pub fn detect_format(path: &Path) -> Option<DocFormat> {
    DocFormat::ALL
        .iter()
        .copied()
        .find(|format| format.matches_path(path))
}

pub fn validate(format: DocFormat, text: &str) -> Vec<String> {
    let text = util::strip_bom(text);
    match format {
        DocFormat::OpenApi => openapi::validate(text),
        DocFormat::AsyncApi => asyncapi::validate(text),
        DocFormat::JsonSchema => jsonschema::validate(text),
        DocFormat::Json => json::validate(text),
        DocFormat::Jsonc => jsonc::validate(text),
        DocFormat::Json5 => json5::validate(text),
        DocFormat::Jsonl => jsonl::validate(text),
        DocFormat::Toml => toml::validate(text),
        DocFormat::Yaml => yaml::validate(text),
        DocFormat::Markdown => md::validate(text),
        DocFormat::Svg => svg::validate(text),
        DocFormat::Xml => xml::validate(text),
        DocFormat::Ini => ini::validate(text),
        DocFormat::Properties => properties::validate(text),
        DocFormat::Env => env::validate(text),
        DocFormat::Csv => csv::validate(text),
        DocFormat::Tsv => tsv::validate(text),
        DocFormat::Hcl => hcl::validate(text),
        DocFormat::Kdl => kdl::validate(text),
        DocFormat::Graphql => graphql::validate(text),
        DocFormat::Sql => sql::validate(text),
        DocFormat::Proto => proto::validate(text),
        DocFormat::Html => html::validate(text),
        DocFormat::Rst => rst::validate(text),
        DocFormat::Asciidoc => adoc::validate(text),
        DocFormat::Org => org::validate(text),
        DocFormat::Tex => tex::validate(text),
        DocFormat::Typst => typ::validate(text),
        DocFormat::Text => text::validate(text),
        DocFormat::Po => po::validate(text),
        DocFormat::Bib => bib::validate(text),
        DocFormat::Diff => diff::validate(text),
        DocFormat::Srt => srt::validate(text),
        DocFormat::Vtt => vtt::validate(text),
        DocFormat::Ics => ics::validate(text),
        DocFormat::Css => css::validate(text),
        DocFormat::Dockerfile => dockerfile::validate(text),
        DocFormat::Ron => ron::validate(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_format_from_extension() {
        assert_eq!(detect_format(Path::new("doc.json")), Some(DocFormat::Json));
        assert_eq!(
            detect_format(Path::new("doc.md")),
            Some(DocFormat::Markdown)
        );
        assert_eq!(detect_format(Path::new("doc.yaml")), Some(DocFormat::Yaml));
        assert_eq!(detect_format(Path::new("doc.yml")), Some(DocFormat::Yaml));
        assert_eq!(detect_format(Path::new("doc.svg")), Some(DocFormat::Svg));
        assert_eq!(
            detect_format(Path::new("openapi.yaml")),
            Some(DocFormat::OpenApi)
        );
        assert_eq!(
            detect_format(Path::new("Dockerfile")),
            Some(DocFormat::Dockerfile)
        );
        assert_eq!(detect_format(Path::new("doc.tf")), Some(DocFormat::Hcl));
        assert_eq!(detect_format(Path::new(".env")), Some(DocFormat::Env));
        assert_eq!(
            detect_format(Path::new(".editorconfig")),
            Some(DocFormat::Ini)
        );
        assert_eq!(
            detect_format(Path::new("Cargo.lock")),
            Some(DocFormat::Toml)
        );
        assert_eq!(detect_format(Path::new("doc.unknown")), None);
    }

    #[test]
    fn parses_format_names() {
        assert_eq!(parse_format("toml"), Some(DocFormat::Toml));
        assert_eq!(parse_format("MD"), Some(DocFormat::Markdown));
        assert_eq!(parse_format("yml"), Some(DocFormat::Yaml));
        assert_eq!(parse_format("dotenv"), Some(DocFormat::Env));
        assert_eq!(parse_format("typst"), Some(DocFormat::Typst));
        assert_eq!(parse_format("unknown"), None);
    }

    #[test]
    fn every_format_has_a_unique_name_and_extension() {
        let mut names: Vec<&str> = DocFormat::ALL
            .iter()
            .map(|format| format.as_str())
            .collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), DocFormat::ALL.len());
        for format in DocFormat::ALL {
            assert!(!format.extensions().is_empty(), "{}", format.as_str());
        }
    }
}
