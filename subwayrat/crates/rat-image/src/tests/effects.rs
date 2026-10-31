use super::*;

#[test]
fn sixel_work_limit_rejects_before_index_and_payload_allocation() {
    let data = red_png((2, 2));
    let mut values = crate::TerminalImageLimits::conservative().values();
    values.max_work_units = 1;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let error =
        prepare(&data, crate::ImageProtocol::Sixel, bounds(), &profile).expect_err("work bound");
    assert_eq!(
        error.limit(),
        Some(crate::TerminalImageLimitClass::WorkUnits)
    );
}

#[test]
fn sixel_preparation_is_finite_and_never_falls_back() {
    let data = red_png((2, 2));
    let profile = crate::TerminalImageLimits::conservative();
    let prepared = prepare(&data, crate::ImageProtocol::Sixel, bounds(), &profile).expect("sixel");
    assert!(prepared.test_bytes().starts_with(b"\x1bP"));
    assert!(prepared.test_bytes().ends_with(b"\x1b\\\n"));
    assert!(!prepared.test_bytes().starts_with(b"[Image:"));
    assert!(prepared.prepared_bytes() <= profile.values().max_prepared_bytes);
}

#[test]
fn sixel_palette_reaches_full_intensity_for_saturated_channels() {
    let data = red_png((2, 2));
    let profile = crate::TerminalImageLimits::conservative();
    let prepared = prepare(&data, crate::ImageProtocol::Sixel, bounds(), &profile).expect("sixel");
    let text = String::from_utf8(prepared.test_bytes().to_vec()).expect("sixel is ASCII");
    // A solid (255, 0, 0) image has one palette entry. The brightest quantized
    // bucket must still print as 100%, not as its 248/255 lower edge (97%).
    assert!(text.contains("#0;2;100;0;0"), "sixel payload: {text:?}");
}

#[test]
fn explicit_placeholder_is_content_free_and_bounded() {
    let secret = b"secret terminal text";
    let prepared = prepare(
        secret,
        crate::ImageProtocol::None,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect("placeholder");
    assert_eq!(prepared.test_bytes(), b"[Image: 20 bytes]\n");
    assert!(
        !prepared
            .test_bytes()
            .windows(6)
            .any(|part| part == b"secret")
    );
    assert_eq!(prepared.source_format(), None);
}

#[test]
fn preparation_does_not_mutate_input_or_write() {
    let data = red_png((2, 2));
    let original = data.clone();
    let _prepared = prepare(
        &data,
        crate::ImageProtocol::Kitty,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect("prepared");
    assert_eq!(data, original);
    let writer = RecordingWriter::default();
    assert!(writer.bytes.is_empty());
    assert_eq!(writer.flushes, 0);
}

#[test]
fn complete_short_and_interrupted_writers_report_exact_completion() {
    let prepared = prepare(
        &red_png((1, 1)),
        crate::ImageProtocol::Kitty,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect("prepared");
    let mut writer = ShortWriter {
        max: 3,
        interrupt_once: false,
        bytes: Vec::new(),
    };
    let outcome = crate::write_prepared_terminal_image(&mut writer, &prepared)
        .expect("short writes complete");
    assert_eq!(outcome.bytes_written, prepared.prepared_bytes());
    assert_eq!(writer.bytes, prepared.test_bytes());
    let mut interrupted = ShortWriter {
        max: usize::MAX,
        interrupt_once: true,
        bytes: Vec::new(),
    };
    assert!(crate::write_prepared_terminal_image(&mut interrupted, &prepared).is_ok());
    assert_eq!(interrupted.bytes, prepared.test_bytes());
}

#[test]
fn writer_failures_distinguish_zero_and_partial_results() {
    let prepared = prepare(
        &red_png((1, 1)),
        crate::ImageProtocol::Kitty,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect("prepared");
    let mut zero = FailingWriter {
        remaining: 0,
        bytes: Vec::new(),
    };
    let error =
        crate::write_prepared_terminal_image(&mut zero, &prepared).expect_err("zero failure");
    assert_eq!(error.code(), crate::TerminalImageErrorCode::WriterFailed);
    assert!(!error.may_be_partial());
    let mut partial = FailingWriter {
        remaining: 5,
        bytes: Vec::new(),
    };
    let error =
        crate::write_prepared_terminal_image(&mut partial, &prepared).expect_err("partial failure");
    assert_eq!(error.bytes_written(), 5);
    assert!(error.may_be_partial());
}

#[test]
fn flush_failure_reports_the_complete_written_prefix_as_partial() {
    let prepared = prepare(
        &red_png((1, 1)),
        crate::ImageProtocol::Kitty,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect("prepared");
    let mut writer = FlushFailWriter { bytes: Vec::new() };
    let error =
        crate::write_prepared_terminal_image(&mut writer, &prepared).expect_err("flush failure");
    assert_eq!(error.bytes_written(), prepared.prepared_bytes());
    assert!(error.may_be_partial());
}

#[test]
fn prepared_debug_omits_protocol_bytes_and_source_content() {
    let prepared = prepare(
        &red_png((1, 1)),
        crate::ImageProtocol::Kitty,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect("prepared");
    let debug = format!("{prepared:?}");
    assert!(debug.contains("prepared_bytes"));
    assert!(!debug.contains("1337"));
    assert!(!debug.contains("iVBOR"));
}

#[test]
fn sixel_bits_reject_out_of_band_offsets() {
    assert_eq!(crate::sixel::bit(crate::SIXEL_ROW_PIXEL_HEIGHT), 0);
}
