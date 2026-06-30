//! Process-shell CLI parsing for the showcase binary.

const EXPORT_TYPST_ARG: &str = "--export-typst";
const EXPORT_HELP_ARG: &str = "--help";
const DEFAULT_TYPST_EXPORT_PATH: &str = "showcase.typ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StartupMode {
    Interactive,
    Help,
    ExportTypst(std::path::PathBuf),
}

pub(crate) fn parse_startup_args(
    args: impl IntoIterator<Item = std::ffi::OsString>,
) -> std::io::Result<StartupMode> {
    debug_assert!(EXPORT_HELP_ARG.starts_with("--"));
    debug_assert!(EXPORT_TYPST_ARG.starts_with("--"));
    let mut args = args.into_iter();
    let Some(first_arg) = args.next() else {
        return Ok(StartupMode::Interactive);
    };
    let first_arg_text = first_arg.to_string_lossy();

    if first_arg_text == EXPORT_HELP_ARG {
        reject_extra_args(args.next(), "--help does not accept extra arguments")?;
        return Ok(StartupMode::Help);
    }

    if first_arg_text == EXPORT_TYPST_ARG {
        return parse_typst_export(args);
    }

    Err(invalid_argument(format!(
        "unknown showcase argument: {first_arg_text}",
    )))
}

pub(crate) fn maybe_handle_startup(
    args: impl IntoIterator<Item = std::ffi::OsString>,
    export_typst: fn(std::path::PathBuf) -> std::io::Result<()>,
) -> std::io::Result<bool> {
    match parse_startup_args(args)? {
        StartupMode::Interactive => Ok(false),
        StartupMode::Help => {
            print_usage();
            Ok(true)
        }
        StartupMode::ExportTypst(output_path) => {
            export_typst(output_path)?;
            Ok(true)
        }
    }
}

pub(crate) fn print_usage() {
    println!("Usage: showcase [{EXPORT_TYPST_ARG} [output.typ]]");
    println!("Tabs include: Parity, Terminal IDE, Chrome, widgets, data, and docs examples");
}

fn parse_typst_export(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> std::io::Result<StartupMode> {
    let output_path = args
        .next()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(DEFAULT_TYPST_EXPORT_PATH));
    reject_extra_args(
        args.next(),
        "--export-typst accepts at most one output path",
    )?;
    Ok(StartupMode::ExportTypst(output_path))
}

fn reject_extra_args(
    extra_arg: Option<std::ffi::OsString>,
    message: &'static str,
) -> std::io::Result<()> {
    if extra_arg.is_some() {
        return Err(invalid_argument(message));
    }
    Ok(())
}

fn invalid_argument(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUSTOM_EXPORT_PATH: &str = "target/showcase.typ";

    #[test]
    fn parses_interactive_mode_without_arguments() {
        assert_eq!(parse_startup_args([]).unwrap(), StartupMode::Interactive);
    }

    #[test]
    fn parses_typst_export_with_custom_path() {
        let args = [
            std::ffi::OsString::from(EXPORT_TYPST_ARG),
            std::ffi::OsString::from(CUSTOM_EXPORT_PATH),
        ];

        assert_eq!(
            parse_startup_args(args).unwrap(),
            StartupMode::ExportTypst(std::path::PathBuf::from(CUSTOM_EXPORT_PATH))
        );
    }

    #[test]
    fn rejects_unknown_argument() {
        let error = parse_startup_args([std::ffi::OsString::from("--bogus")]).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn rejects_extra_help_argument() {
        let args = [
            std::ffi::OsString::from(EXPORT_HELP_ARG),
            std::ffi::OsString::from("extra"),
        ];

        let error = parse_startup_args(args).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    }
}
