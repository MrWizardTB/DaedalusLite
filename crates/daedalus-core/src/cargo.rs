//! Cargo tool window (Daedalus Rust): what `Cargo.toml` declares (package,
//! edition, MSRV, workspace members, features, dependencies, targets) and
//! the common cargo commands, which run through the Run pipeline. Features
//! ticked in the window are passed as `--features` to every command that
//! takes them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::command::CargoAction;
use crate::run::{RunConfig, RunKind};
use crate::state::AppState;

/// Commands listed in the window, in order: (command, description).
pub const COMMANDS: [(&str, &str); 9] = [
    ("check", "Type-check without building"),
    ("build", "Compile in debug mode"),
    ("build --release", "Compile with optimisations"),
    ("run", "Build and run the main binary"),
    ("test", "Run unit and integration tests"),
    ("clippy", "Lint with Clippy"),
    ("doc --no-deps", "Build the crate docs"),
    ("fmt", "Format with rustfmt"),
    ("clean", "Delete the target directory"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CargoInfo {
    /// Package name, else the folder name (virtual workspaces).
    pub name: String,
    pub version: Option<String>,
    pub edition: Option<String>,
    pub rust_version: Option<String>,
    /// `[workspace] members`.
    pub members: Vec<String>,
    /// `[features]` names, `default` first.
    pub features: Vec<String>,
    /// `name version` for `[dependencies]`.
    pub dependencies: Vec<String>,
    /// `[dev-dependencies]` and `[build-dependencies]`, tagged.
    pub dev_dependencies: Vec<String>,
    /// `bin name`, `lib`, `example name`.
    pub targets: Vec<String>,
    pub lockfile: bool,
    pub manifest: PathBuf,
    /// Why the manifest could not be read, if it could not.
    pub error: Option<String>,
}

pub fn is_cargo(root: &Path) -> bool {
    root.join("Cargo.toml").is_file()
}

fn dep_line(name: &str, v: &toml::Value) -> String {
    let ver = match v {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Table(t) => t
            .get("version")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .or_else(|| {
                t.get("path")
                    .and_then(|p| p.as_str())
                    .map(|p| format!("path {p}"))
            })
            .or_else(|| {
                t.get("git")
                    .and_then(|g| g.as_str())
                    .map(|g| format!("git {g}"))
            })
            .or_else(|| {
                t.get("workspace")
                    .and_then(|w| w.as_bool())
                    .filter(|w| *w)
                    .map(|_| "workspace".into())
            }),
        _ => None,
    };
    match ver {
        Some(v) => format!("{name} {v}"),
        None => name.to_owned(),
    }
}

fn deps(t: Option<&toml::Value>) -> Vec<String> {
    t.and_then(|d| d.as_table())
        .map(|d| d.iter().map(|(k, v)| dep_line(k, v)).collect())
        .unwrap_or_default()
}

/// `edition.workspace = true` style values resolve to "workspace".
fn str_or_ws(v: Option<&toml::Value>) -> Option<String> {
    match v? {
        toml::Value::String(s) => Some(s.clone()),
        toml::Value::Table(t) if t.get("workspace").and_then(|w| w.as_bool()) == Some(true) => {
            Some("workspace".into())
        }
        _ => None,
    }
}

/// What the tool window shows for `root/Cargo.toml`.
pub fn inspect(root: &Path) -> CargoInfo {
    let manifest = root.join("Cargo.toml");
    let mut info = CargoInfo {
        name: root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        lockfile: root.join("Cargo.lock").is_file(),
        manifest: manifest.clone(),
        ..Default::default()
    };
    let text = match std::fs::read_to_string(&manifest) {
        Ok(t) => t,
        Err(e) => {
            info.error = Some(e.to_string());
            return info;
        }
    };
    let doc: toml::Table = match text.parse() {
        Ok(d) => d,
        Err(e) => {
            info.error = Some(format!("Cargo.toml: {}", e.message()));
            return info;
        }
    };
    let ws = doc.get("workspace").and_then(|w| w.as_table());
    if let Some(pkg) = doc.get("package").and_then(|p| p.as_table()) {
        if let Some(n) = pkg.get("name").and_then(|n| n.as_str()) {
            info.name = n.to_owned();
        }
        info.version = str_or_ws(pkg.get("version"));
        info.edition = str_or_ws(pkg.get("edition"));
        info.rust_version = str_or_ws(pkg.get("rust-version"));
        // Inherited values: show the workspace's own when it has them.
        let ws_pkg = ws.and_then(|w| w.get("package")).and_then(|p| p.as_table());
        for (field, key) in [
            (&mut info.version, "version"),
            (&mut info.edition, "edition"),
            (&mut info.rust_version, "rust-version"),
        ] {
            if field.as_deref() == Some("workspace")
                && let Some(v) = ws_pkg.and_then(|p| p.get(key)).and_then(|v| v.as_str())
            {
                *field = Some(v.to_owned());
            }
        }
        if root.join("src/lib.rs").is_file() || doc.contains_key("lib") {
            info.targets.push("lib".into());
        }
        if root.join("src/main.rs").is_file() {
            info.targets.push(format!("bin {}", info.name));
        }
    }
    if let Some(w) = ws {
        info.members = w
            .get("members")
            .and_then(|m| m.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|m| m.as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
    }
    for (key, kind) in [("bin", "bin"), ("example", "example")] {
        for t in doc
            .get(key)
            .and_then(|b| b.as_array())
            .into_iter()
            .flatten()
        {
            if let Some(n) = t.get("name").and_then(|n| n.as_str()) {
                let s = format!("{kind} {n}");
                if !info.targets.contains(&s) {
                    info.targets.push(s);
                }
            }
        }
    }
    if let Some(f) = doc.get("features").and_then(|f| f.as_table()) {
        info.features = f.keys().filter(|k| *k != "default").cloned().collect();
        if f.contains_key("default") {
            info.features.insert(0, "default".into());
        }
    }
    info.dependencies = deps(doc.get("dependencies"));
    if info.dependencies.is_empty() {
        info.dependencies = deps(ws.and_then(|w| w.get("dependencies")));
    }
    for (key, tag) in [("dev-dependencies", "dev"), ("build-dependencies", "build")] {
        info.dev_dependencies.extend(
            deps(doc.get(key))
                .into_iter()
                .map(|d| format!("{d} ({tag})")),
        );
    }
    info
}

/// `command` with the ticked features added where cargo accepts them.
pub fn with_features(command: &str, features: &BTreeSet<String>) -> String {
    let sub = command.split_whitespace().next().unwrap_or("");
    let takes = matches!(
        sub,
        "check" | "build" | "run" | "test" | "clippy" | "doc" | "bench"
    );
    let list: Vec<&str> = features
        .iter()
        .map(String::as_str)
        .filter(|f| *f != "default")
        .collect();
    let mut out = command.to_owned();
    if takes && !list.is_empty() {
        out.push_str(" --features ");
        out.push_str(&list.join(","));
    }
    if takes && !features.is_empty() && !features.contains("default") {
        out.push_str(" --no-default-features");
    }
    out
}

// ---- state -----------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CargoState {
    pub info: Option<CargoInfo>,
    pub expanded: BTreeSet<String>,
    pub selected: Option<String>,
    /// Ticked features. Empty = cargo's defaults (nothing passed).
    pub features: BTreeSet<String>,
    /// Seconds since the epoch of the last command started here.
    pub last_run: Option<u64>,
}

impl AppState {
    pub(crate) fn refresh_cargo(&mut self) {
        let Some(root) = self.project.root.clone().filter(|r| is_cargo(r)) else {
            self.cargo = CargoState::default();
            return;
        };
        if self.cargo.expanded.is_empty() {
            self.cargo.expanded.insert("Commands".into());
        }
        let info = inspect(&root);
        // Drop ticks for features that no longer exist.
        self.cargo.features.retain(|f| info.features.contains(f));
        self.cargo.info = Some(info);
    }

    pub(crate) fn cargo_action(&mut self, action: CargoAction) {
        match action {
            CargoAction::Refresh => self.refresh_cargo(),
            CargoAction::Toggle(g) => {
                if !self.cargo.expanded.remove(&g) {
                    self.cargo.expanded.insert(g);
                }
            }
            CargoAction::Select(c) => self.cargo.selected = Some(c),
            CargoAction::ToggleFeature(f) => {
                if !self.cargo.features.remove(&f) {
                    self.cargo.features.insert(f);
                }
            }
            CargoAction::Run(command) => {
                let Some(root) = self.project.root.clone() else {
                    return;
                };
                let full = with_features(&command, &self.cargo.features);
                let mut cfg = RunConfig::new(format!("cargo {full}"), RunKind::Cargo);
                cfg.command = full.clone();
                cfg.activate_tool_window = false;
                match cfg.launch(&root, &self.config) {
                    Ok(launch) => {
                        self.cargo.selected = Some(command);
                        self.cargo.last_run = Some(crate::config::unix_now());
                        self.launch_adhoc(&cfg.name, launch, false);
                    }
                    Err(e) => self.report(format!("Cannot run cargo {full}: {e}"), true),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
[package]
name = "labyrinth"
version = "0.4.1"
edition = "2024"
rust-version = "1.85"

[features]
default = ["render"]
render = []
serde = ["dep:serde"]

[dependencies]
ropey = "1.6"
serde = { version = "1", optional = true }
maze-model = { path = "../model" }

[dev-dependencies]
proptest = "1"

[[bin]]
name = "solve"
path = "src/bin/solve.rs"
"#;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("daedalus-cargo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        d
    }

    #[test]
    fn reads_a_manifest() {
        let d = tmp("read");
        assert!(!is_cargo(&d));
        std::fs::write(d.join("Cargo.toml"), MANIFEST).unwrap();
        std::fs::write(d.join("src/main.rs"), "fn main() {}").unwrap();
        assert!(is_cargo(&d));
        let i = inspect(&d);
        assert_eq!(i.error, None);
        assert_eq!(i.name, "labyrinth");
        assert_eq!(i.version.as_deref(), Some("0.4.1"));
        assert_eq!(i.edition.as_deref(), Some("2024"));
        assert_eq!(i.rust_version.as_deref(), Some("1.85"));
        assert_eq!(i.features, ["default", "render", "serde"]);
        assert_eq!(
            i.dependencies,
            ["maze-model path ../model", "ropey 1.6", "serde 1"]
        );
        assert_eq!(i.dev_dependencies, ["proptest 1 (dev)"]);
        assert_eq!(i.targets, ["bin labyrinth", "bin solve"]);
        assert!(!i.lockfile);
        std::fs::write(d.join("Cargo.toml"), "[package\nname=").unwrap();
        assert!(inspect(&d).error.is_some());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn reads_a_virtual_workspace() {
        let d = tmp("ws");
        std::fs::write(
            d.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\n\
             [workspace.dependencies]\nserde = \"1\"\n",
        )
        .unwrap();
        let i = inspect(&d);
        assert_eq!(i.members, ["crates/a", "crates/b"]);
        assert_eq!(i.dependencies, ["serde 1"]);
        assert!(i.targets.is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn features_are_added_only_where_cargo_takes_them() {
        let none = BTreeSet::new();
        assert_eq!(with_features("test", &none), "test");
        let f: BTreeSet<String> = ["default".into(), "serde".into()].into();
        assert_eq!(
            with_features("build --release", &f),
            "build --release --features serde"
        );
        assert_eq!(with_features("fmt", &f), "fmt");
        let only: BTreeSet<String> = ["render".into()].into();
        assert_eq!(
            with_features("clippy", &only),
            "clippy --features render --no-default-features"
        );
    }

    #[test]
    fn running_a_command_uses_the_run_pipeline() {
        if !crate::WindowId::Cargo.in_edition() {
            return; // Daedalus Lite: no Cargo window
        }
        let d = tmp("run");
        std::fs::write(d.join("Cargo.toml"), MANIFEST).unwrap();
        let mut s = AppState::default();
        s.apply(crate::Command::OpenProject(d.clone()));
        s.apply(crate::Command::ShowWindow(crate::WindowId::Cargo));
        assert!(s.cargo.info.is_some());
        assert!(s.cargo.expanded.contains("Commands"));
        s.apply(crate::Command::Cargo(CargoAction::ToggleFeature(
            "serde".into(),
        )));
        s.apply(crate::Command::Cargo(CargoAction::ToggleFeature(
            "default".into(),
        )));
        let fx = s.apply(crate::Command::Cargo(CargoAction::Run("test".into())));
        let launch = fx
            .iter()
            .find_map(|c| match c {
                crate::Command::StartRun(l) => Some(l),
                _ => None,
            })
            .expect("StartRun");
        assert!(launch.program.ends_with("cargo"));
        assert_eq!(launch.args[0], "test");
        assert!(launch.args.windows(2).any(|w| w == ["--features", "serde"]));
        assert_eq!(s.cargo.selected.as_deref(), Some("test"));
        let _ = std::fs::remove_dir_all(d);
    }
}
