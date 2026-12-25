fn main() {
    println!("cargo:rerun-if-env-changed=RUST_FONTCONFIG_DLOPEN");
    let dlopen = std::env::var_os("RUST_FONTCONFIG_DLOPEN").is_some();
    if dlopen {
        println!("cargo:rustc-cfg=feature=\"dlopen\"");
    }
    if !(dlopen || cfg!(feature = "dlopen")) {
        let library = pkg_config::find_library("fontconfig").unwrap();
        // Rerun when a versioned link dir (e.g. a Homebrew Cellar) is removed
        // (#59). Watch the library files rather than the dir, which Cargo scans
        // recursively (#69); fall back to the dir if no known file name is found.
        // Missing paths are skipped, as they would force a rerun on every build.
        for dir in library.link_paths.iter().filter(|d| d.exists()) {
            let files: Vec<_> = library
                .libs
                .iter()
                .flat_map(|name| {
                    [
                        format!("lib{name}.so"),
                        format!("lib{name}.dylib"),
                        format!("lib{name}.a"),
                        format!("lib{name}.dll.a"),
                        format!("{name}.lib"),
                    ]
                })
                .map(|file| dir.join(file))
                .filter(|path| path.exists())
                .collect();
            if files.is_empty() {
                println!("cargo:rerun-if-changed={}", dir.display());
            }
            for file in files {
                println!("cargo:rerun-if-changed={}", file.display());
            }
        }
    }
}
