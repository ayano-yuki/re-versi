use std::{env, fs, path::PathBuf};

fn main() {
    let source = PathBuf::from("vendor/kissat/src");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    fs::write(
        out.join("build.h"),
        concat!(
            "#define VERSION \"4.0.4\"\n#define ID \"8af8e56\"\n",
            "#define COMPILER \"cargo cc\"\n#define BUILD \"pinned source\"\n",
            "#define DIR \"\"\n",
        ),
    )
    .expect("write native build metadata");
    let excluded = [
        "application.c",
        "handle.c",
        "main.c",
        "parse.c",
        "witness.c",
    ];
    let mut files: Vec<_> = fs::read_dir(&source)
        .expect("vendored solver source")
        .map(|entry| entry.expect("solver source entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "c"))
        .filter(|path| !excluded.contains(&path.file_name().unwrap().to_str().unwrap()))
        .collect();
    files.sort();
    let mut build = cc::Build::new();
    // Reuse the configured Rust linker on minimal Nix installations without `cc` in PATH.
    let target = env::var("TARGET")
        .expect("Cargo TARGET")
        .to_uppercase()
        .replace('-', "_");
    if env::var_os("CC").is_none()
        && let Some(compiler) = env::var_os(format!("CARGO_TARGET_{target}_LINKER"))
    {
        build.compiler(compiler);
    }
    build
        .files(files)
        .file("src/bridge.c")
        .include(source)
        .include(out)
        .define("NDEBUG", None)
        .opt_level(3)
        .warnings(false)
        .compile("othello_kissat");
    println!("cargo:rerun-if-changed=vendor/kissat/src");
    println!("cargo:rerun-if-changed=src/bridge.c");
    println!("cargo:rerun-if-env-changed=CC");
}
