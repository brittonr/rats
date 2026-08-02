fn main() {
    let Ok(target) = std::env::var("TARGET") else {
        eprintln!("Cargo did not supply TARGET to iced-showcase/build.rs");
        std::process::exit(1);
    };
    println!("cargo:rustc-env=ICED_SHOWCASE_TARGET_TRIPLE={target}");
}
