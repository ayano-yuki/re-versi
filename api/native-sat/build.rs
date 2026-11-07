use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    let source = prepare_source(&out);
    fs::write(
        out.join("build.h"),
        format!(
            concat!(
                "#define VERSION \"{}\"\n#define ID \"8af8e56\"\n",
                "#define COMPILER \"cargo cc\"\n#define BUILD \"pinned source\"\n",
                "#define DIR \"\"\n",
            ),
            include_str!("vendor/kissat/VERSION").trim(),
        ),
    )
    .expect("write native build metadata");
    let mut files: Vec<_> = fs::read_dir(&source)
        .expect("vendored solver source")
        .map(|entry| entry.expect("solver source entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "c"))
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
        .define("METRICS", None)
        .opt_level(3)
        .warnings(false)
        .compile("othello_kissat");
    println!("cargo:rerun-if-changed=vendor/kissat/src");
    println!("cargo:rerun-if-changed=vendor/kissat/VERSION");
    println!("cargo:rerun-if-changed=src/bridge.c");
    println!("cargo:rerun-if-changed=patches/othello_termination_poll.h");
    println!("cargo:rerun-if-env-changed=CC");
}

fn prepare_source(out: &std::path::Path) -> PathBuf {
    let prepared = out.join("kissat");
    if prepared.exists() {
        fs::remove_dir_all(&prepared).expect("remove stale native source");
    }
    fs::create_dir_all(&prepared).expect("native source directory");
    for entry in fs::read_dir("vendor/kissat/src").expect("pinned native source") {
        let entry = entry.expect("native source entry");
        fs::copy(entry.path(), prepared.join(entry.file_name())).expect("stage native source");
    }
    let header = prepared.join("terminate.h");
    let original = fs::read_to_string(&header).expect("termination header");
    let point = "  assert (0 <= bit), assert (bit < 64);";
    assert_eq!(
        original.matches(point).count(),
        1,
        "upstream polling patch must be reviewed"
    );
    fs::write(
        &header,
        original.replace(
            point,
            &format!("{point}\n#include \"othello_termination_poll.h\""),
        ),
    )
    .expect("adapt termination polling");
    fs::copy(
        "patches/othello_termination_poll.h",
        prepared.join("othello_termination_poll.h"),
    )
    .expect("termination polling glue");
    prepared
}
