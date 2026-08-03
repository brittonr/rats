use super::*;

#[test]
fn protocol_detection_uses_explicit_precedence() {
    let environment = crate::ProtocolEnvironmentSnapshot::new(
        Some("iTerm.app".to_string()),
        true,
        true,
        Some("mlterm".to_string()),
    );
    assert_eq!(
        crate::detect_protocol(&environment),
        crate::ImageProtocol::Iterm2
    );
    assert_eq!(
        crate::detect_protocol(&crate::ProtocolEnvironmentSnapshot::default()),
        crate::ImageProtocol::None
    );
    assert_eq!(
        crate::detect_protocol(&crate::ProtocolEnvironmentSnapshot::new(
            None, false, true, None
        )),
        crate::ImageProtocol::Sixel
    );
}

#[test]
fn writer_capability_is_explicit_and_never_selects_a_fallback() {
    assert_eq!(
        crate::evaluate_terminal_image_writer(crate::TerminalImageWriterCapability::Available),
        crate::TerminalImageWriteReadiness::Ready
    );
    let denied =
        crate::evaluate_terminal_image_writer(crate::TerminalImageWriterCapability::Denied);
    let unsupported =
        crate::evaluate_terminal_image_writer(crate::TerminalImageWriterCapability::Unsupported);
    assert!(matches!(
        denied,
        crate::TerminalImageWriteReadiness::Denied(_)
    ));
    assert!(matches!(
        unsupported,
        crate::TerminalImageWriteReadiness::Unsupported(_)
    ));
}

#[test]
fn conservative_limits_are_finite_and_validated() {
    let profile = crate::TerminalImageLimits::conservative();
    let values = profile.values();
    assert!(values.max_encoded_bytes > 0);
    assert!(values.max_prepared_bytes > 0);
    assert!(values.max_work_units > 0);
    let mut invalid = values;
    invalid.max_encoded_bytes = 0;
    let error = crate::TerminalImageLimits::try_new(invalid, all_protocols(), all_formats())
        .expect_err("zero limit rejected");
    assert_eq!(error.code(), crate::TerminalImageErrorCode::InvalidLimits);
    invalid = values;
    invalid.max_source_pixels = u64::MAX;
    assert_eq!(
        crate::TerminalImageLimits::try_new(invalid, all_protocols(), all_formats())
            .expect_err("hard maximum rejected")
            .code(),
        crate::TerminalImageErrorCode::InvalidLimits
    );
}

#[test]
fn empty_zero_dimension_and_oversized_requests_fail_before_output() {
    let profile = crate::TerminalImageLimits::conservative();
    assert_eq!(
        prepare(&[], crate::ImageProtocol::Kitty, bounds(), &profile)
            .expect_err("empty")
            .code(),
        crate::TerminalImageErrorCode::EmptyInput
    );
    let zero = crate::TerminalImageBounds::new(crate::TerminalCellWidth::new(0), TEST_HEIGHT);
    assert_eq!(
        prepare(
            &red_png((1, 1)),
            crate::ImageProtocol::Kitty,
            zero,
            &profile
        )
        .expect_err("zero")
        .code(),
        crate::TerminalImageErrorCode::InvalidRequest
    );
    let mut values = compact_values();
    values.max_encoded_bytes = 8;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let error = prepare(
        &red_png((1, 1)),
        crate::ImageProtocol::Kitty,
        bounds(),
        &profile,
    )
    .expect_err("encoded limit");
    assert_eq!(error.code(), crate::TerminalImageErrorCode::OversizedInput);
    assert_eq!(
        error.limit(),
        Some(crate::TerminalImageLimitClass::EncodedBytes)
    );
}

#[test]
fn protocol_and_format_policy_is_explicit() {
    let png = red_png((1, 1));
    let profile = checked_limits(
        compact_values(),
        &[crate::ImageProtocol::Kitty],
        &[crate::TerminalImageFormat::Jpeg],
    );
    assert_eq!(
        prepare(&png, crate::ImageProtocol::Iterm2, bounds(), &profile)
            .expect_err("protocol")
            .code(),
        crate::TerminalImageErrorCode::UnsupportedProtocol
    );
    assert_eq!(
        prepare(&png, crate::ImageProtocol::Kitty, bounds(), &profile)
            .expect_err("format")
            .code(),
        crate::TerminalImageErrorCode::UnsupportedFormat
    );
    assert_eq!(
        prepare(
            b"BMunsupported",
            crate::ImageProtocol::Kitty,
            bounds(),
            &profile
        )
        .expect_err("unsupported")
        .code(),
        crate::TerminalImageErrorCode::UnsupportedFormat
    );
}

#[test]
fn every_enabled_static_format_has_bounded_metadata() {
    for (image_format, expected) in [
        (image::ImageFormat::Png, crate::TerminalImageFormat::Png),
        (image::ImageFormat::Jpeg, crate::TerminalImageFormat::Jpeg),
        (image::ImageFormat::Gif, crate::TerminalImageFormat::Gif),
        (image::ImageFormat::WebP, crate::TerminalImageFormat::WebP),
    ] {
        let data = encoded_image((2, 2), image_format);
        let prepared = prepare(
            &data,
            crate::ImageProtocol::Kitty,
            bounds(),
            &crate::TerminalImageLimits::conservative(),
        )
        .expect("enabled static format");
        assert_eq!(prepared.source_format(), Some(expected));
    }
}

#[test]
fn animated_gif_is_rejected_before_protocol_preparation() {
    let data = animated_gif();
    let error = prepare(
        &data,
        crate::ImageProtocol::Kitty,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect_err("animation unsupported");
    assert_eq!(
        error.code(),
        crate::TerminalImageErrorCode::UnsupportedFormat
    );
}

#[test]
fn source_dimensions_and_decode_reserve_are_separate_bounds() {
    let png = red_png((20, 2));
    let mut values = compact_values();
    values.max_source_width = 10;
    values.max_source_pixels = 20;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let error =
        prepare(&png, crate::ImageProtocol::Sixel, bounds(), &profile).expect_err("source width");
    assert_eq!(
        error.code(),
        crate::TerminalImageErrorCode::SourceDimensionsExceeded
    );
    assert_eq!(
        error.limit(),
        Some(crate::TerminalImageLimitClass::SourceWidth)
    );

    let png = red_png((8, 8));
    let mut values = compact_values();
    values.max_source_pixels = 64;
    values.max_decoded_bytes = 256;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let error = prepare(&png, crate::ImageProtocol::Sixel, bounds(), &profile)
        .expect_err("aggregate decode reserve");
    assert_eq!(
        error.code(),
        crate::TerminalImageErrorCode::DecodedBudgetExceeded
    );
}

#[test]
fn malformed_and_truncated_inputs_return_content_free_diagnostics() {
    let png = red_png((2, 2));
    let truncated = &png[..png.len() / 2];
    let error = prepare(
        truncated,
        crate::ImageProtocol::Sixel,
        bounds(),
        &crate::TerminalImageLimits::conservative(),
    )
    .expect_err("truncated");
    assert!(matches!(
        error.code(),
        crate::TerminalImageErrorCode::DecodeFailed
    ));
    let debug = format!("{error:?}");
    assert!(!debug.contains("PNG"));
    assert!(!debug.contains("/"));
}

#[test]
fn kitty_and_iterm_preparation_are_deterministic_and_bounded() {
    let data = red_png((2, 2));
    let profile = crate::TerminalImageLimits::conservative();
    let kitty = prepare(&data, crate::ImageProtocol::Kitty, bounds(), &profile).expect("kitty");
    let again =
        prepare(&data, crate::ImageProtocol::Kitty, bounds(), &profile).expect("kitty again");
    assert_eq!(kitty, again);
    assert!(kitty.test_bytes().starts_with(b"\x1b_G"));
    assert!(kitty.test_bytes().ends_with(b"\x1b\\\n"));
    assert_eq!(kitty.source_format(), Some(crate::TerminalImageFormat::Png));
    let iterm = prepare(&data, crate::ImageProtocol::Iterm2, bounds(), &profile).expect("iterm");
    assert!(iterm.test_bytes().starts_with(b"\x1b]1337;"));
    assert_eq!(iterm.rows().get(), TEST_WIDTH.get());
}

#[test]
fn base64_and_chunk_output_pressure_reject_atomically() {
    let data = red_png((2, 2));
    let mut values = compact_values();
    values.max_prepared_bytes = 32;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let error =
        prepare(&data, crate::ImageProtocol::Iterm2, bounds(), &profile).expect_err("output");
    assert_eq!(
        error.code(),
        crate::TerminalImageErrorCode::OutputBudgetExceeded
    );

    let mut values = compact_values();
    values.max_chunks = 1;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let data = noisy_png((128, 128));
    let error =
        prepare(&data, crate::ImageProtocol::Kitty, bounds(), &profile).expect_err("chunks");
    assert_eq!(error.limit(), Some(crate::TerminalImageLimitClass::Chunks));
}
