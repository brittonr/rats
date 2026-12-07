//! Records compile and raster times for two bounded Typst fixtures.
//!
//! This is a single local observation, not a performance budget. Run it from
//! the repository root and redirect stdout to the checked receipt:
//!
//! ```text
//! cargo run --offline -p rat-typst --features compiler \
//!   --example typst_timing > docs/generated/typst/timing-receipt.txt
//! ```
//!
//! The fixtures are deterministic (fixed date, no file or package access) and
//! the recorded content hashes identify the exact raster that was measured.

use std::time::Instant;

use rat_typst::{CompiledDocument, Compiler, CompilerOptions, Datetime, RasterOptions};

const VIEWPORT: &str = "80x24";
const FIXED_YEAR: i32 = 2024;
const FIXED_MONTH: u8 = 1;
const FIXED_DAY: u8 = 1;
const SMALL_FIXTURE_NAME: &str = "small";
const LARGE_FIXTURE_NAME: &str = "large";
const SMALL_FIXTURE: &str = "\
= Small Typst fixture

Ratatui compiles this one-page document in process.

$ sum_(i=1)^n i = (n(n+1))/2 $

#datetime.today().display()
";
const LARGE_FIXTURE: &str = "\
#set page(margin: 2cm)

= Larger Typst fixture

This document is intentionally longer than the small fixture. It exercises
section flow, a table, inline and display math, and explicit page breaks so the
receipt records a multi-page compile and a page raster.

== Section one

Metrics are ordinary Typst layout output; this fixture does not claim anything
about a terminal protocol beyond the prepared page.

#table(
  columns: 3,
  [*Setting*], [*Value*], [*Unit*],
  [pixel per point], [2.0], [px/pt],
  [page margin], [2.0], [cm],
  [raster limit], [4096], [px],
)

$ integral_0^1 x^2 dif x = 1/3 $

#pagebreak()

== Section two

The second page keeps the compiler working on more than a single page.

- compile and raster are caller-invoked
- the raster cache is keyed on the compiled document
- diagnostics remain typed and content free

$ sum_(k=1)^10 k = 55 $

#pagebreak()

== Section three

The third page makes the multi-page state explicit in the receipt.

Typst keeps page selection in the preview adapter; this example records the
compile and first-page raster only.
";

struct Measurement {
    fixture: &'static str,
    pages: usize,
    compile_us: u128,
    raster_us: u128,
    raster_width: u32,
    raster_height: u32,
    content_hash: String,
}

fn fixed_datetime() -> Datetime {
    Datetime::from_ymd(FIXED_YEAR, FIXED_MONTH, FIXED_DAY).expect("fixed date is valid")
}

fn measure(fixture: &'static str, source: &str) -> Result<Measurement, Box<dyn std::error::Error>> {
    let mut compiler = Compiler::new(CompilerOptions::new().with_today(fixed_datetime()));
    let compile_started = Instant::now();
    let output = compiler.compile(source);
    let compile_us = compile_started.elapsed().as_micros().max(1);
    let document = output.document.ok_or_else(|| {
        format!(
            "{fixture} fixture did not compile: {:?}",
            output
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.clone())
                .collect::<Vec<_>>()
        )
    })?;
    let raster_started = Instant::now();
    let page = first_page(&document)?;
    let raster_us = raster_started.elapsed().as_micros().max(1);
    Ok(Measurement {
        fixture,
        pages: document.page_count(),
        compile_us,
        raster_us,
        raster_width: page.width(),
        raster_height: page.height(),
        content_hash: page.content_hash_hex(),
    })
}

fn first_page(
    document: &CompiledDocument,
) -> Result<rat_typst::RenderedPage, Box<dyn std::error::Error>> {
    document
        .render_page(0, &RasterOptions::default())
        .map_err(Into::into)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let small = measure(SMALL_FIXTURE_NAME, SMALL_FIXTURE)?;
    let large = measure(LARGE_FIXTURE_NAME, LARGE_FIXTURE)?;
    if small.pages != 1 {
        return Err(format!("small fixture produced {} pages", small.pages).into());
    }
    if large.pages < 2 {
        return Err(format!("large fixture produced {} pages", large.pages).into());
    }

    println!("schema=rats.typst-timing.v1");
    println!("viewport={VIEWPORT}");
    println!(
        "profile={}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    for measurement in [&small, &large] {
        println!(
            "fixture={} pages={} compile_us={} raster_us={} raster={}x{} content_hash={}",
            measurement.fixture,
            measurement.pages,
            measurement.compile_us,
            measurement.raster_us,
            measurement.raster_width,
            measurement.raster_height,
            measurement.content_hash,
        );
    }
    println!("claim=single-local-observation-not-a-performance-budget");
    Ok(())
}
