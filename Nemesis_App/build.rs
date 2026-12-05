//! Build the cxx bridge (src/engine.rs + cxx/engine_bridge.cpp) and link the C++ engine
//! (static libraries built by xmake).
//!
//! `xmake build Nemesis_App` passes:
//! - `NEMESIS_LINK_LIBS`: static library files, in link order (dependents first), separated by `;`.
//! - `NEMESIS_LINK_DIRS` / `NEMESIS_SYS_LIBS`: extra search directories and libraries from packages
//!   (e.g. Python), separated by `;`.
//! - `NEMESIS_INCLUDE_DIRS`: include directories of the engine headers, separated by `;`.
//! - `CXX`: the C++ compiler xmake uses, so that the bridge is compiled like the engine.
//!
//! Without them (plain `cargo build`), the libraries are taken from
//! `<workspace>/build/<plat>/<arch>/release`, the default xmake output of `xmake f -m release`.

use std::env;
use std::path::{Path, PathBuf};

const ENGINE_LIBS: [&str; 2] = ["Nemesis_Core_Engine_static", "Nemesis_Havok_static"];

fn split_list(var: &str) -> Vec<String> {
    println!("cargo:rerun-if-env-changed={var}");
    env::var(var)
        .map(|value| value.split(';').filter(|s| !s.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn workspace_dir() -> PathBuf {
    PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("..")
}

fn static_lib_file_name(name: &str, target_env: &str) -> String {
    if target_env == "msvc" { format!("{name}.lib") } else { format!("lib{name}.a") }
}

/// `foo.lib` -> `foo`, `libfoo.a` -> `foo`
fn lib_name(file: &Path) -> String {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let is_unix_archive = file.extension().is_some_and(|ext| ext == "a");

    match stem.strip_prefix("lib") {
        Some(name) if is_unix_archive => name.to_owned(),
        _ => stem.into_owned(),
    }
}

fn default_libs(target_os: &str, target_arch: &str, target_env: &str) -> Vec<PathBuf> {
    let plat = match target_os {
        "windows" if target_env == "msvc" => "windows",
        "windows" => "mingw",
        "macos" => "macosx",
        other => other,
    };
    let arch = match (plat, target_arch) {
        ("windows" | "mingw", "x86_64") => "x64",
        (_, other) => other,
    };
    let dir = workspace_dir().join("build").join(plat).join(arch).join("release");

    ENGINE_LIBS.iter().map(|name| dir.join(static_lib_file_name(name, target_env))).collect()
}

fn default_include_dirs() -> Vec<PathBuf> {
    let workspace = workspace_dir();
    vec![
        workspace.clone(),
        workspace.join("Nemesis_Havok").join("include"),
        workspace.join("Nemesis_Core_Engine").join("include"),
    ]
}

/// Compile the C++ side of the bridge. Emits its static library first: it depends on the engine.
fn build_bridge(target_env: &str) {
    let mut include_dirs: Vec<PathBuf> = split_list("NEMESIS_INCLUDE_DIRS").into_iter().map(PathBuf::from).collect();

    if include_dirs.is_empty() {
        include_dirs = default_include_dirs();
    }

    println!("cargo:rerun-if-changed=cxx/engine_bridge.h");
    println!("cargo:rerun-if-changed=cxx/engine_bridge.cpp");
    println!("cargo:rerun-if-env-changed=CXX");

    let mut build = cxx_build::bridge("src/engine.rs");
    build.file("cxx/engine_bridge.cpp").include("cxx").includes(&include_dirs).warnings(false);

    if target_env == "msvc" {
        build.flag("/std:c++latest").flag("/EHsc").flag("/utf-8");
    } else {
        build.std("c++23");
    }

    build.compile("nemesis_engine_bridge");
    export_bridge_headers();
}

/// Copy the generated headers to `<workspace>/target/cxxbridge-include` for clangd (see xmake.lua).
///
/// cxx_build links them into `target/cxxbridge` too, but those symlinks are broken on Windows.
fn export_bridge_headers() {
    let out_include = PathBuf::from(env::var("OUT_DIR").unwrap()).join("cxxbridge").join("include");
    let export_dir = workspace_dir().join("target").join("cxxbridge-include");

    for header in [Path::new("rust/cxx.h"), Path::new("nemesis_app/src/engine.rs.h")] {
        let dest = export_dir.join(header);
        // `fs::read` follows symlinks (rust/cxx.h is one).
        let Ok(content) = std::fs::read(out_include.join(header)) else {
            continue;
        };

        if std::fs::read(&dest).is_ok_and(|old| old == content) {
            continue;
        }

        if let Some(dir) = dest.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&dest, content);
    }
}

/// Embed the icon and the version information (shown in the file properties) into release executables.
fn embed_windows_resources() {
    println!("cargo:rerun-if-changed=resources/icon.ico");

    let authors = env::var("CARGO_PKG_AUTHORS").unwrap_or_default().replace(':', ", ");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("resources/icon.ico")
        .set("ProductName", "Nemesis Unlimited Behavior Engine")
        .set("FileDescription", "Nemesis Unlimited Behavior Engine")
        .set("OriginalFilename", "Nemesis_App.exe")
        .set("InternalName", "Nemesis_App")
        .set("LegalCopyright", &format!("Copyright (C) {authors}. Licensed under the GPL-3.0."));

    if let Err(error) = res.compile() {
        println!("cargo:warning=failed to embed the Windows resources: {error}");
    }
}

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_os == "windows" && env::var("PROFILE").is_ok_and(|profile| profile == "release") {
        embed_windows_resources();
    }

    build_bridge(&target_env);

    let mut libs: Vec<PathBuf> = split_list("NEMESIS_LINK_LIBS").into_iter().map(PathBuf::from).collect();

    if libs.is_empty() {
        libs = default_libs(&target_os, &target_arch, &target_env);
    }

    for lib in &libs {
        println!("cargo:rerun-if-changed={}", lib.display());

        if !lib.is_file() {
            println!(
                "cargo:warning={} not found. Build the engine first: `xmake build Nemesis_App` \
                 (or `xmake f -m release && xmake build Nemesis_Core_Engine_static`)",
                lib.display()
            );
        }

        if let Some(dir) = lib.parent() {
            println!("cargo:rustc-link-search=native={}", dir.display());
        }
        println!("cargo:rustc-link-lib=static={}", lib_name(lib));
    }

    for dir in split_list("NEMESIS_LINK_DIRS") {
        println!("cargo:rustc-link-search=native={dir}");
    }

    for lib in split_list("NEMESIS_SYS_LIBS") {
        println!("cargo:rustc-link-lib={lib}");
    }

    // C++ standard library (MSVC pulls it in through the objects' default libraries).
    // The engine libraries need it, after them in the link order.
    match target_os.as_str() {
        "macos" | "ios" => println!("cargo:rustc-link-lib=c++"),
        "windows" if target_env == "msvc" => {}
        _ => println!("cargo:rustc-link-lib=stdc++"),
    }
}
