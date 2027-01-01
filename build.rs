//! Finds every file in `src/functions` and `src/aggregates` and registers it,
//! so adding a built-in means adding one file and touching nothing else.
use std::{env, fs, path::Path};

fn register(dir: &str, item: &str, ty: &str) {
    println!("cargo:rerun-if-changed={dir}");
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.unwrap().file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(".rs").map(str::to_string))
        .filter(|n| n != "mod")
        .collect();
    names.sort();
    let mut out = String::new();
    for n in &names {
        let path = Path::new(&root).join(dir).join(format!("{n}.rs"));
        out += &format!("#[path = {path:?}]\nmod r#{n};\n");
    }
    out += &format!("pub static ALL: &[&[{ty}]] = &[\n");
    for n in &names {
        out += &format!("    r#{n}::{item},\n");
    }
    out += "];\n";
    let file = format!("{}.rs", Path::new(dir).file_name().unwrap().to_str().unwrap());
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join(file), out).unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    register("src/functions", "FUNCTIONS", "Function");
    register("src/aggregates", "AGGREGATES", "Aggregate");
}
