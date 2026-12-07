use super::*;

fn key(image: u32, placement: u32) -> crate::KittyImageKey {
    crate::KittyImageKey::try_new(image, placement).expect("test key")
}

fn placement(columns: u16, rows: u16) -> crate::KittyPlacement {
    crate::KittyPlacement::try_new(columns, rows).expect("test placement")
}

fn request<'a>(
    data: &'a [u8],
    placement: crate::KittyPlacement,
) -> crate::KittyTransmitRequest<'a> {
    crate::KittyTransmitRequest {
        key: key(42, 7),
        placement,
        source: crate::KittyImageSource::Encoded(data),
        unicode_placeholder: false,
    }
}

fn apc_commands(bytes: &[u8]) -> Vec<(String, String)> {
    let start = b"\x1b_G";
    let end = b"\x1b\\";
    let mut rest = bytes;
    let mut commands = Vec::new();
    while let Some(open) = rest.windows(start.len()).position(|window| window == start) {
        let body = &rest[open + start.len()..];
        let Some(close) = body.windows(end.len()).position(|window| window == end) else {
            break;
        };
        let command = &body[..close];
        let split = command
            .iter()
            .position(|byte| *byte == b';')
            .expect("APC control data separator");
        commands.push((
            String::from_utf8(command[..split].to_vec()).expect("ASCII control data"),
            String::from_utf8(command[split + 1..].to_vec()).expect("ASCII payload"),
        ));
        rest = &body[close + end.len()..];
    }
    commands
}

#[test]
fn ids_reject_zero_and_allocator_is_bounded_without_ambient_state() {
    assert_eq!(
        crate::KittyImageId::try_new(0)
            .expect_err("zero image")
            .code(),
        crate::TerminalImageErrorCode::InvalidRequest
    );
    assert_eq!(
        crate::KittyPlacementId::try_new(0)
            .expect_err("zero placement")
            .code(),
        crate::TerminalImageErrorCode::InvalidRequest
    );
    assert!(crate::KittyImageKey::try_new(1, 0).is_err());
    assert!(crate::KittyIdAllocator::try_new(0).is_err());
    let mut allocator = crate::KittyIdAllocator::try_new(3).expect("bounded allocator");
    assert_eq!(allocator.limit(), 3);
    for expected in 1..=3 {
        let key = allocator.allocate().expect("id within bound");
        assert_eq!(key.image().get(), expected);
        assert_eq!(key.placement().get(), expected);
    }
    assert!(allocator.allocate().is_none());
}

#[test]
fn transmit_uses_checked_ids_quiet_and_chunk_continuations() {
    let profile = crate::TerminalImageLimits::conservative();
    let data = noisy_png((64, 64));
    let prepared =
        crate::prepare_kitty_transmit(request(&data, placement(4, 2)), &profile).expect("transmit");
    assert_eq!(prepared.kind(), crate::KittyCommandKind::Transmit);
    assert_eq!(prepared.rows().get(), 2);
    assert!(prepared.prepared_bytes() == u64::try_from(prepared.bytes().len()).unwrap());
    let commands = apc_commands(prepared.bytes());
    assert!(commands.len() >= 2, "64x64 PNG should span chunks");
    let first = &commands[0].0;
    assert!(first.contains("a=T"));
    assert!(first.contains("q=2"));
    assert!(first.contains("i=42"));
    assert!(first.contains("p=7"));
    assert!(first.contains("f=100"));
    assert!(first.contains("c=4"));
    assert!(first.contains("r=2"));
    assert!(first.contains("m=1"));
    let last = commands.last().expect("last chunk");
    assert_eq!(last.0, "m=0");
    for (_, payload) in &commands {
        assert!(!payload.is_empty());
    }
    assert!(prepared.bytes().ends_with(b"\x1b\\\n"));
}

#[test]
fn chunk_budget_is_measured_before_payload_allocation() {
    let mut values = compact_values();
    values.max_chunks = 1;
    let profile = checked_limits(values, all_protocols(), all_formats());
    let data = noisy_png((128, 128));
    let error = crate::prepare_kitty_transmit(request(&data, placement(4, 2)), &profile)
        .expect_err("one chunk is not enough");
    assert_eq!(
        error.code(),
        crate::TerminalImageErrorCode::OutputBudgetExceeded
    );
    assert_eq!(error.limit(), Some(crate::TerminalImageLimitClass::Chunks));
}

#[test]
fn rgba8_transmit_declares_format_and_source_dimensions() {
    let profile = crate::TerminalImageLimits::conservative();
    let pixels = [255u8, 0, 0, 255, 0, 255, 0, 255];
    let request = crate::KittyTransmitRequest {
        key: key(9, 3),
        placement: placement(2, 1),
        source: crate::KittyImageSource::Rgba8 {
            bytes: &pixels,
            width: 2,
            height: 1,
        },
        unicode_placeholder: false,
    };
    let prepared = crate::prepare_kitty_transmit(request, &profile).expect("rgba transmit");
    let command = &apc_commands(prepared.bytes())[0].0;
    assert!(command.contains("f=32"));
    assert!(command.contains("s=2"));
    assert!(command.contains("v=1"));

    let mismatched = crate::KittyTransmitRequest {
        key: key(9, 3),
        placement: placement(2, 1),
        source: crate::KittyImageSource::Rgba8 {
            bytes: &pixels[..7],
            width: 2,
            height: 1,
        },
        unicode_placeholder: false,
    };
    let error = crate::prepare_kitty_transmit(mismatched, &profile).expect_err("short rgba");
    assert_eq!(
        error.limit(),
        Some(crate::TerminalImageLimitClass::DecodedBytes)
    );
    assert_eq!(error.observed(), Some(7));
    assert_eq!(error.allowed(), Some(8));
}

#[test]
fn delete_place_and_replace_emit_checked_quiet_lifecycle_commands() {
    let profile = crate::TerminalImageLimits::conservative();
    let place =
        crate::prepare_kitty_place(key(42, 7), placement(10, 5), false, &profile).expect("place");
    assert_eq!(place.kind(), crate::KittyCommandKind::Place);
    let command = std::str::from_utf8(place.bytes()).expect("ASCII place");
    assert_eq!(command, "\x1b_Ga=p,q=2,i=42,p=7,c=10,r=5\x1b\\");

    let delete = crate::prepare_kitty_delete_placement(key(42, 7), &profile).expect("delete");
    assert_eq!(delete.kind(), crate::KittyCommandKind::DeletePlacement);
    assert_eq!(
        std::str::from_utf8(delete.bytes()).expect("ASCII delete"),
        "\x1b_Ga=d,d=i,q=2,i=42,p=7\x1b\\"
    );

    let free = crate::prepare_kitty_delete_image(key(42, 7), &profile).expect("free");
    assert_eq!(free.kind(), crate::KittyCommandKind::DeleteImage);
    assert_eq!(
        std::str::from_utf8(free.bytes()).expect("ASCII free"),
        "\x1b_Ga=d,d=I,q=2,i=42\x1b\\"
    );

    let data = red_png((2, 2));
    let replace =
        crate::prepare_kitty_replace(request(&data, placement(4, 2)), &profile).expect("replace");
    assert_eq!(replace.kind(), crate::KittyCommandKind::Replace);
    let text = std::str::from_utf8(replace.bytes()).expect("ASCII replace");
    assert!(text.starts_with("\x1b_Ga=d,d=I,q=2,i=42\x1b\\\x1b_Ga=T,q=2,i=42,p=7"));
    assert!(!text.contains(",U=1"));
}

#[test]
fn cleanup_deduplicates_image_ids_and_is_bounded() {
    let profile = crate::TerminalImageLimits::conservative();
    let keys = [key(1, 2), key(3, 4), key(1, 9)];
    let cleanup = crate::prepare_kitty_cleanup(&keys, &profile).expect("cleanup");
    assert_eq!(cleanup.kind(), crate::KittyCommandKind::Cleanup);
    assert_eq!(
        std::str::from_utf8(cleanup.bytes()).expect("ASCII cleanup"),
        "\x1b_Ga=d,d=I,q=2,i=1\x1b\\\x1b_Ga=d,d=I,q=2,i=3\x1b\\"
    );
    let mut values = compact_values();
    values.max_prepared_bytes = 4;
    let tight = checked_limits(values, all_protocols(), all_formats());
    assert_eq!(
        crate::prepare_kitty_cleanup(&keys, &tight)
            .expect_err("bounded cleanup")
            .code(),
        crate::TerminalImageErrorCode::OutputBudgetExceeded
    );
}

#[test]
fn unicode_placeholder_emits_diacritics_and_requires_bounded_cells() {
    let profile = crate::TerminalImageLimits::conservative();
    let data = red_png((2, 2));
    let prepared =
        crate::prepare_kitty_unicode_placeholder(request(&data, placement(2, 2)), &profile)
            .expect("placeholder");
    assert_eq!(prepared.kind(), crate::KittyCommandKind::UnicodePlaceholder);
    let text = std::str::from_utf8(prepared.bytes()).expect("placeholder text is UTF-8");
    assert!(text.contains("\x1b_Ga=T,q=2,i=42,p=7"));
    assert!(text.contains(",U=1"));
    assert!(text.contains("\x1b[38;2;42;0;0m"));
    assert_eq!(text.matches('\u{10EEEE}').count(), 4);
    assert!(text.contains("\u{10EEEE}\u{0305}\u{0305}"));
    assert!(text.contains("\u{10EEEE}\u{0305}\u{030D}"));
    assert!(text.contains("\r\n"));
    assert!(text.ends_with("\x1b[39m"));
    // A virtual placement does not occupy rows: the first placeholder cell
    // must follow the APC directly instead of an escape or newline.
    let foreground = text.find("\x1b[38;2;42;0;0m").expect("foreground prefix");
    let transmit = text.find("\x1b_Ga=T").expect("transmit APC");
    assert!(foreground < transmit);
    assert!(text.contains("\x1b\\\u{10EEEE}"));
    assert!(!text.contains("\x1b\\\n\u{10EEEE}"));

    let large_id = crate::KittyTransmitRequest {
        key: key(33_554_474, 7),
        placement: placement(1, 1),
        source: crate::KittyImageSource::Encoded(&data),
        unicode_placeholder: true,
    };
    let high = crate::prepare_kitty_unicode_placeholder(large_id, &profile).expect("large id");
    let high_text = std::str::from_utf8(high.bytes()).expect("large id text");
    assert!(high_text.contains("\u{10EEEE}\u{0305}\u{0305}\u{030E}"));

    let wide =
        crate::prepare_kitty_unicode_placeholder(request(&data, placement(256, 1)), &profile)
            .expect_err("placeholder cells are bounded");
    assert_eq!(
        wide.limit(),
        Some(crate::TerminalImageLimitClass::TerminalWidth)
    );

    let eleventh =
        crate::prepare_kitty_unicode_placeholder(request(&data, placement(11, 1)), &profile)
            .expect("eleven columns use the eleventh diacritic");
    let eleventh_text = std::str::from_utf8(eleventh.bytes()).expect("text");
    assert!(eleventh_text.contains('\u{034B}'));
}

#[test]
fn placement_limits_and_empty_placement_are_checked() {
    assert_eq!(
        crate::KittyPlacement::try_new(0, 1)
            .expect_err("zero columns")
            .code(),
        crate::TerminalImageErrorCode::InvalidRequest
    );
    let profile = crate::TerminalImageLimits::conservative();
    let data = red_png((2, 2));
    let error = crate::prepare_kitty_transmit(request(&data, placement(4, 129)), &profile)
        .expect_err("too tall");
    assert_eq!(
        error.limit(),
        Some(crate::TerminalImageLimitClass::TerminalHeight)
    );
}

#[test]
fn prepared_bytes_write_with_exact_completion_and_prefix_reporting() {
    let profile = crate::TerminalImageLimits::conservative();
    let prepared = crate::prepare_kitty_delete_image(key(42, 7), &profile).expect("delete");
    let mut writer = RecordingWriter::default();
    let outcome =
        crate::write_prepared_kitty_image(&mut writer, &prepared).expect("complete write");
    assert_eq!(outcome.bytes_written, prepared.prepared_bytes());
    assert_eq!(outcome.rows.get(), 0);
    assert_eq!(writer.flushes, 1);

    let mut short = ShortWriter {
        max: 3,
        interrupt_once: false,
        bytes: Vec::new(),
    };
    let outcome = crate::write_prepared_kitty_image(&mut short, &prepared).expect("short writes");
    assert_eq!(outcome.bytes_written, prepared.prepared_bytes());

    let mut failing = FailingWriter {
        remaining: 5,
        bytes: Vec::new(),
    };
    let error = crate::write_prepared_kitty_image(&mut failing, &prepared).expect_err("partial");
    assert_eq!(error.bytes_written(), 5);
    assert!(error.may_be_partial());
}
