fn main() {
    println!(
        "cargo:rustc-env=ICED_WORKBENCH_TARGET_TRIPLE={}",
        std::env::var("TARGET").unwrap_or_else(|_| "unknown".to_string())
    );
    println!("cargo:rerun-if-changed=build.rs");
}
