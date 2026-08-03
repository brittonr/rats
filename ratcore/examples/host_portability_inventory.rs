use ratcore::host_portability::{
    built_in_host_effects, built_in_package_surfaces, render_effect_inventory_markdown,
    render_effect_inventory_tsv, render_package_inventory_markdown, render_package_inventory_tsv,
    validate_built_in_host_portability_policy,
};

fn main() {
    let report = validate_built_in_host_portability_policy();
    if !report.is_valid() {
        for issue in report.issues {
            eprintln!(
                "host-portability policy error: {:?}:{}:{}",
                issue.code, issue.domain, issue.subject
            );
        }
        std::process::exit(1);
    }
    let mode = std::env::args().nth(1).unwrap_or_default();
    let output = match mode.as_str() {
        "packages-tsv" => render_package_inventory_tsv(&built_in_package_surfaces()),
        "effects-tsv" => render_effect_inventory_tsv(&built_in_host_effects()),
        "packages-markdown" => render_package_inventory_markdown(&built_in_package_surfaces()),
        "effects-markdown" => render_effect_inventory_markdown(&built_in_host_effects()),
        _ => {
            eprintln!(
                "usage: host_portability_inventory \
                 <packages-tsv|effects-tsv|packages-markdown|effects-markdown>"
            );
            std::process::exit(64);
        }
    };
    print!("{output}");
}
