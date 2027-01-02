//! File-level policies for paths that ArchUnit's cross-crate graph collapses
//! to the destination crate root (notably App Server's entry points).
use super::{metadata, test_only};
use archunit::{assert_passes, project_files_in, FileInfo};
use std::collections::HashMap;
use syn::{spanned::Spanned, visit::Visit, Item, UseTree};

// Cargo reports the real package name even for renamed and target-specific dependencies.
pub(super) fn dependency_owner(name: &str) -> Option<&'static str> {
    match name {
        "keyring" | "dbus" | "reqwest" | "image" => Some("macaron-adapters"),
        "httparse" => Some("macaron-web-server"),
        _ => None,
    }
}

#[test]
fn production_sources_respect_service_and_host_boundaries() {
    for package in metadata().workspace_packages() {
        let aliases: HashMap<_, _> = package
            .dependencies
            .iter()
            .filter(|dep| dep.kind == cargo_metadata::DependencyKind::Normal)
            .filter_map(|dep| {
                Some((
                    dep.rename.as_ref()?.replace('-', "_"),
                    dep.name.replace('-', "_"),
                ))
            })
            .collect();
        let rule = project_files_in("..")
            .in_path(format!("{}/src/**", package.name))
            .should()
            .adhere_to(move |file| check_file(file, &aliases), "Keep service entry points, host I/O, web resources and test helpers in their owning layers");
        assert_passes!(rule);
    }
}

fn check_file(file: &FileInfo, aliases: &HashMap<String, String>) -> bool {
    let (package, source) = file.path.split_once("/src/").unwrap();
    if file.name.ends_with("_tests") || file.name == "tests" {
        return true;
    }
    let mut check = Boundary {
        aliases,
        package,
        source,
        valid: true,
    };
    check.visit_file(&syn::parse_file(&file.content).unwrap());
    check.valid
}

struct Boundary<'a> {
    aliases: &'a HashMap<String, String>,
    package: &'a str,
    source: &'a str,
    valid: bool,
}

impl Boundary<'_> {
    fn reject(&mut self, span: proc_macro2::Span, detail: &str) {
        eprintln!(
            "{}/src/{}:{}: {detail}",
            self.package,
            self.source,
            span.start().line
        );
        self.valid = false;
    }

    fn resource(&mut self, lit: &syn::LitStr) {
        let path = lit.value().replace('\\', "/");
        if path
            .split('/')
            .any(|s| s == "tests" || s == "tests.rs" || s.ends_with("_tests.rs"))
        {
            self.reject(lit.span(), "production code includes test resources");
        }
        if self.package != "macaron-web-server"
            && [".html", ".css", ".js", ".mjs"]
                .iter()
                .any(|ext| path.ends_with(ext))
        {
            self.reject(lit.span(), "web assets belong to Web Server");
        }
    }

    fn check(&mut self, mut names: Vec<String>, span: proc_macro2::Span) {
        if let Some(first) = names.first_mut() {
            if let Some(real) = self.aliases.get(first) {
                first.clone_from(real);
            }
        }
        let parts: Vec<_> = names.iter().map(String::as_str).collect();
        let path = parts.as_slice();
        let owner = self.package;
        let forbidden = match path {
            ["macaron_app_server", api, ..] if owner == "macaron-cli" => *api != "in_process",
            ["macaron_app_server", api, ..] if owner == "macaron-web-server" => {
                !matches!(*api, "parent" | "session")
            }
            ["macaron_app_server"] => matches!(owner, "macaron-cli" | "macaron-web-server"),
            ["crate" | "macaron_core", "provider", ..]
            | ["crate", "sync", "Sync" | "execution" | "init", ..]
                if owner == "macaron-runtime" && self.source.starts_with("query/") =>
            {
                true
            }
            ["std", "net", "TcpListener" | "TcpStream" | "UdpSocket", ..] => !matches!(
                owner,
                "macaron-app-server" | "macaron-web-server" | "macaron-adapters"
            ),
            ["std", "process", "Command", ..] => !matches!(owner, "macaron" | "macaron-adapters"),
            ["std", "os" | "env" | "process", ..] => owner == "macaron-core",
            ["std", "fs", "File" | "Metadata"] => false,
            ["std", "fs", ..] => owner == "macaron-core",
            ["std", "io", "stdin" | "stdout" | "stderr", ..] => {
                matches!(owner, "macaron-core" | "macaron-runtime")
            }
            ["keyring" | "dbus", _, ..] => {
                owner != "macaron-adapters" || self.source != "credential.rs"
            }
            ["image", _, ..] => owner != "macaron-adapters" || self.source != "images.rs",
            ["reqwest", _, ..] => owner != "macaron-adapters",
            ["httparse", _, ..] => owner != "macaron-web-server",
            _ => false,
        };
        if forbidden {
            self.reject(span, &format!("forbidden dependency {}", path.join("::")));
        }
    }

    fn import(&mut self, prefix: &mut Vec<String>, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.import(prefix, &p.tree);
                prefix.pop();
            }
            UseTree::Group(g) => {
                for child in &g.items {
                    self.import(prefix, child);
                }
            }
            _ => {
                let name = match tree {
                    UseTree::Name(n) => n.ident.to_string(),
                    UseTree::Rename(r) => r.ident.to_string(),
                    _ => "*".into(),
                };
                let mut parts = prefix.clone();
                if name != "self" {
                    parts.push(name);
                }
                self.check(parts, tree.span());
            }
        }
    }
}

impl<'ast> Visit<'ast> for Boundary<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        let attrs = match item {
            Item::Mod(m) => &m.attrs,
            Item::Use(u) => &u.attrs,
            Item::Fn(f) => &f.attrs,
            Item::Impl(i) => &i.attrs,
            Item::Const(c) => &c.attrs,
            Item::Macro(m) => &m.attrs,
            _ => return syn::visit::visit_item(self, item),
        };
        if test_only(attrs) {
            return;
        }
        if let Item::Mod(m) = item {
            for attr in m.attrs.iter().filter(|a| a.path().is_ident("path")) {
                let syn::Meta::NameValue(nv) = &attr.meta else {
                    continue;
                };
                let syn::Expr::Lit(expr) = &nv.value else {
                    continue;
                };
                if let syn::Lit::Str(lit) = &expr.lit {
                    self.resource(lit);
                }
            }
            if m.ident == "tests" || m.ident.to_string().ends_with("_tests") {
                self.reject(m.span(), "test module needs #[cfg(test)]");
            }
        }
        if let Item::Use(u) = item {
            self.import(&mut vec![], &u.tree);
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let names: Vec<_> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        self.check(names, path.span());
        syn::visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(name) = mac.path.segments.last() {
            match name.ident.to_string().as_str() {
                "print" | "println" | "eprint" | "eprintln" | "dbg"
                    if matches!(self.package, "macaron-core" | "macaron-runtime") =>
                {
                    self.reject(mac.span(), "terminal output belongs to the caller")
                }
                "include" | "include_str" | "include_bytes" => {
                    if let Ok(lit) = mac.parse_body::<syn::LitStr>() {
                        self.resource(&lit);
                    }
                }
                _ => {}
            }
        }
        syn::visit::visit_macro(self, mac);
    }
}

#[test]
fn session_authorization_does_not_enter_trusted_commands() {
    let rule = project_files_in("..")
        .in_path("macaron-app-server/src/session.rs")
        .should_not()
        .depend_on_files()
        .in_path("macaron-app-server/src/in_process/**")
        .because("browser authorization must not depend on the trusted CLI entry");
    assert_passes!(rule);
}

#[test]
fn offline_readers_do_not_depend_on_write_use_cases() {
    for target in [
        "backup/**",
        "restore/**",
        "sync/execution.rs",
        "sync/execution/**",
        "sync/init.rs",
    ] {
        let rule = project_files_in("..")
            .in_path("macaron-runtime/src/query/**")
            .should_not()
            .depend_on_files()
            .in_path(format!("macaron-runtime/src/{target}"))
            .because("reading archived history must not invoke write use cases");
        assert_passes!(rule);
    }
}
