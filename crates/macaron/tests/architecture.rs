use archunit::{assert_passes, project_files_in};
use cargo_metadata::{DependencyKind, MetadataCommand};

use std::{fs, path::Path};
use syn::{spanned::Spanned, visit::Visit, Item, UseTree};

fn metadata() -> cargo_metadata::Metadata {
    MetadataCommand::new()
        .no_deps()
        .other_options(vec!["--locked".into(), "--offline".into()])
        .exec()
        .unwrap()
}

#[test]
fn workspace_production_dependencies_follow_architecture() {
    let workspace = metadata();
    let members = workspace.workspace_packages();
    for package in &members {
        let allowed: &[&str] = match package.name.as_str() {
            "macaron-core" => &[],
            "macaron-adapters" | "macaron-runtime" => &["macaron-core"],
            "macaron-app-server" => &["macaron-core", "macaron-runtime"],
            "macaron-cli" | "macaron-web-server" => &["macaron-app-server"],
            "macaron" => &[
                "macaron-core",
                "macaron-adapters",
                "macaron-app-server",
                "macaron-cli",
                "macaron-web-server",
            ],
            name => panic!("Missing workspace dependency policy for {name}"),
        };
        for dep in &package.dependencies {
            if dep.kind != DependencyKind::Normal {
                continue;
            }
            assert_ne!(
                dep.name, "archunit",
                "ArchUnit is test-only in {}",
                package.name
            );
            if let Some(owner) = boundaries::dependency_owner(&dep.name) {
                assert_eq!(
                    package.name.as_str(),
                    owner,
                    "production dependency {} belongs to {owner}",
                    dep.name
                );
            }
            if members.iter().any(|p| p.name.as_str() == dep.name) {
                assert!(
                    allowed.contains(&dep.name.as_str()),
                    "Forbidden production dependency: {} -> {}",
                    package.name,
                    dep.name
                );
            }
        }
    }
}

// ArchUnit combines cfg branches. Keep both platform files under distinct module
// names and remove test-only items before it follows their shared #[path] files.
#[derive(Default)]
struct Production(Vec<(std::ops::Range<usize>, String)>);

fn has_cfg(attrs: &[syn::Attribute], name: &str) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("cfg") && a.parse_args::<syn::Ident>().is_ok_and(|id| id == name)
    })
}

fn test_only(attrs: &[syn::Attribute]) -> bool {
    has_cfg(attrs, "test") || attrs.iter().any(|a| a.path().is_ident("test"))
}

impl Production {
    // Resolve the storage imports exposed at the adapters crate root.
    fn expand_alias(&mut self, id: &syn::Ident) {
        if id == "local" || id == "remote" {
            self.0
                .push((id.span().byte_range(), format!("storage::{id}")));
        }
    }

    fn root_use(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => self.expand_alias(&p.ident),
            UseTree::Name(n) => self.expand_alias(&n.ident),
            UseTree::Rename(r) => self.expand_alias(&r.ident),
            UseTree::Group(g) => g.items.iter().for_each(|i| self.root_use(i)),
            UseTree::Glob(_) => {}
        }
    }

    fn source(mut self, mut text: String) -> String {
        self.visit_file(&syn::parse_file(&text).unwrap());
        self.0
            .sort_by_key(|(range, _)| std::cmp::Reverse(range.start));
        for (range, replacement) in self.0 {
            let lines = text[range.clone()].matches('\n').count();
            text.replace_range(range, &(replacement + &"\n".repeat(lines)));
        }
        text
    }
}

impl<'ast> Visit<'ast> for Production {
    fn visit_item(&mut self, item: &'ast Item) {
        let attrs = match item {
            Item::Mod(m) => &m.attrs,
            Item::Use(u) => &u.attrs,
            Item::Fn(f) => &f.attrs,
            _ => return syn::visit::visit_item(self, item),
        };
        if test_only(attrs) {
            self.0.push((item.span().byte_range(), String::new()));
            return;
        }
        if let Item::Mod(m) = item {
            if m.ident == "platform" && has_cfg(attrs, "windows") {
                self.0
                    .push((m.ident.span().byte_range(), "platform_windows".into()));
            }
        }
        if let Item::Use(u) = item {
            if let UseTree::Path(p) = &u.tree {
                if p.ident == "crate" {
                    self.root_use(&p.tree);
                }
            }
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.segments.len() >= 2 && path.segments[0].ident == "crate" {
            self.expand_alias(&path.segments[1].ident);
        }
        syn::visit::visit_path(self, path);
    }
}

fn copy_sources(source: &Path, dest: &Path) {
    fs::create_dir(dest).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let target = dest.join(entry.file_name());
        if path.is_dir() {
            copy_sources(&path, &target);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            fs::write(target, Production::default().source(text)).unwrap();
        }
    }
}

#[test]
fn provider_and_storage_are_independent() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    fs::write(root.join("Cargo.toml"), "[workspace]\n[package]\nname = \"macaron-adapters\"\nversion = \"0.0.0\"\nedition = \"2021\"\n").unwrap();
    copy_sources(Path::new("../macaron-adapters/src"), &root.join("src"));
    for (from, to) in [("provider", "storage"), ("storage", "provider")] {
        let rule = project_files_in(root)
            .in_path(format!("src/{from}/**"))
            .should_not()
            .depend_on_files()
            .in_path(format!("src/{to}/**"));
        assert_passes!(rule);
    }
}

#[path = "architecture/boundaries.rs"]
mod boundaries;
