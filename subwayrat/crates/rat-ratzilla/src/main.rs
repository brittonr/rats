#[cfg(target_arch = "wasm32")]
fn main() -> std::io::Result<()> {
    rat_ratzilla::web_mount::run_standalone()
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let _ = rat_ratzilla::evidence();
}
