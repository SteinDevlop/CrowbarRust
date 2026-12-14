//! cr-cli library — architecture layer-rule checker.
//!
//! Provides `violations` and `workspace_edges` used by the integration test
//! in `tests/architecture.rs`. Kept separate from `main.rs` so tests can
//! import it as a library.

use serde::Deserialize;
use std::collections::HashSet;
use std::process::Command;

pub mod check;
pub mod console;
pub mod decompile;
pub mod find;
pub mod inspect;
pub mod list;
pub mod pack;
pub mod texture;
pub mod unpack;
pub mod versions;

// Crates that are adapters: they may depend on cr-app and cr-domain, but never
// on another adapter.
const ADAPTERS: &[&str] = &[
    "cr-mdl",
    "cr-export",
    "cr-package",
    "cr-texture",
    "cr-game",
    "cr-tools",
    "cr-workshop",
    "cr-platform",
];

// cr-steam-ipc may only be consumed by cr-workshop and cr-steam-helper.
const STEAM_IPC_CONSUMERS: &[&str] = &["cr-workshop", "cr-steam-helper"];

/// Return the list of edges that violate the layer rules.
///
/// `edges` is a list of (from, to) crate name pairs. An edge is a violation
/// when:
/// - `cr-domain` depends on anything;
/// - `cr-app` depends on anything except `cr-domain`;
/// - an adapter depends on another adapter;
/// - `cr-steam-ipc` is consumed by anything other than `cr-workshop` or
///   `cr-steam-helper`.
pub fn violations(edges: &[(String, String)]) -> Vec<(String, String)> {
    let adapters: HashSet<&str> = ADAPTERS.iter().copied().collect();
    let steam_ipc_consumers: HashSet<&str> = STEAM_IPC_CONSUMERS.iter().copied().collect();

    edges
        .iter()
        .filter(|(from, to)| {
            // cr-domain may not depend on any workspace crate.
            if from == "cr-domain" {
                return true;
            }
            // cr-app may only depend on cr-domain.
            if from == "cr-app" && to != "cr-domain" {
                return true;
            }
            // An adapter may not depend on another adapter.
            if adapters.contains(from.as_str()) && adapters.contains(to.as_str()) {
                return true;
            }
            // cr-steam-ipc may only be consumed by cr-workshop and cr-steam-helper.
            if to == "cr-steam-ipc" && !steam_ipc_consumers.contains(from.as_str()) {
                return true;
            }
            false
        })
        .map(|(from, to)| (from.clone(), to.clone()))
        .collect()
}

/// Read workspace edges from `cargo metadata --format-version 1 --no-deps`,
/// including dev-dependencies, and return (from, to) pairs for workspace
/// members only.
pub fn workspace_edges() -> Vec<(String, String)> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .output()
        .expect("cargo metadata must run");

    if !output.status.success() {
        panic!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let metadata: Metadata =
        serde_json::from_slice(&output.stdout).expect("cargo metadata output must be valid JSON");

    let workspace_names: HashSet<&str> =
        metadata.packages.iter().map(|p| p.name.as_str()).collect();

    let mut edges: Vec<(String, String)> = Vec::new();
    for pkg in &metadata.packages {
        for dep in &pkg.dependencies {
            if workspace_names.contains(dep.name.as_str()) {
                edges.push((pkg.name.clone(), dep.name.clone()));
            }
        }
    }
    edges
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
}
