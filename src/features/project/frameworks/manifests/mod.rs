mod cargo;
mod go;
mod json;
mod python;
mod ruby;
mod version;
pub(super) use version::clean_version;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Manifest {
    PackageJson,
    CargoToml,
    PyprojectToml,
    ComposerJson,
    Requirements,
    GoMod,
    Gemfile,
    PomXml,
    Gradle,
    Pubspec,
    MixExs,
    Csproj,
    PackageSwift,
}

impl Manifest {
    pub(super) fn is_heuristic(self) -> bool {
        matches!(
            self,
            Self::PomXml
                | Self::Gradle
                | Self::Pubspec
                | Self::MixExs
                | Self::Csproj
                | Self::PackageSwift
        )
    }
}

pub(super) fn manifest_for(name: &str) -> Option<Manifest> {
    let lower = name.to_ascii_lowercase();
    let manifest = match lower.as_str() {
        "package.json" => Manifest::PackageJson,
        "cargo.toml" => Manifest::CargoToml,
        "pyproject.toml" => Manifest::PyprojectToml,
        "composer.json" => Manifest::ComposerJson,
        "go.mod" => Manifest::GoMod,
        "gemfile" => Manifest::Gemfile,
        "pom.xml" => Manifest::PomXml,
        "build.gradle" | "build.gradle.kts" => Manifest::Gradle,
        "pubspec.yaml" => Manifest::Pubspec,
        "mix.exs" => Manifest::MixExs,
        "package.swift" => Manifest::PackageSwift,
        value if value.ends_with(".csproj") => Manifest::Csproj,
        value
            if value == "requirements.txt"
                || value.ends_with("-requirements.txt")
                || (value.starts_with("requirements-") && value.ends_with(".txt")) =>
        {
            Manifest::Requirements
        }
        _ => return None,
    };
    Some(manifest)
}

pub(super) fn dependencies(manifest: Manifest, text: &str) -> Vec<(String, Option<String>)> {
    match manifest {
        Manifest::PackageJson => json::sections(
            text,
            &[
                "dependencies",
                "devDependencies",
                "peerDependencies",
                "optionalDependencies",
            ],
        ),
        Manifest::ComposerJson => json::sections(text, &["require", "require-dev"]),
        Manifest::CargoToml => cargo::deps(text),
        Manifest::PyprojectToml => python::deps(text),
        Manifest::Requirements => python::requirements(text),
        Manifest::GoMod => go::deps(text),
        Manifest::Gemfile => ruby::deps(text),
        Manifest::PomXml
        | Manifest::Gradle
        | Manifest::Pubspec
        | Manifest::MixExs
        | Manifest::Csproj
        | Manifest::PackageSwift => Vec::new(),
    }
}
