fn main() {
    println!("cargo:rerun-if-changed=src/tap.c");
    cc::Build::new().file("src/tap.c").compile("tap");
    println!("cargo:rustc-link-lib=framework=ApplicationServices");
    tauri_build::build()
}
