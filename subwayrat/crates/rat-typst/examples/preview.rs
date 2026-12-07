//! Compiles a small Typst document in process and reports the preview state.
//!
//! This example exercises the `compiler` feature without touching a terminal.
//! The application shell owns image placement and writes `Preview::write_image`
//! after drawing its ratatui frame.

use rat_typst::{CompilerOptions, Datetime, Preview, PreviewOptions};

const FIXED_YEAR: i32 = 2024;
const FIXED_MONTH: u8 = 1;
const FIXED_DAY: u8 = 1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let today =
        Datetime::from_ymd(FIXED_YEAR, FIXED_MONTH, FIXED_DAY).expect("fixed date is valid");
    let mut preview = Preview::new(PreviewOptions {
        compiler: CompilerOptions::new().with_today(today),
        ..PreviewOptions::default()
    });
    preview.set_source(
        "= Typst preview\n\n\
         Ratatui renders this page in process.\n\n\
         $sum_(i=1)^n i = (n(n+1))/2$\n\n\
         #datetime.today().display()",
    );

    let report = preview.refresh()?;
    println!(
        "compiled={} pages={} page={} diagnostics={}",
        report.compiled,
        report.page_count,
        report.page_index,
        report.diagnostics.len()
    );
    if let Some(image) = preview.prepared() {
        println!(
            "raster={}x{} px hash={}",
            image.rendered().width(),
            image.rendered().height(),
            image.rendered().content_hash_hex()
        );
    }
    Ok(())
}
