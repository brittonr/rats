#[path = "export/smoke.rs"]
mod smoke;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    smoke::run()
}
