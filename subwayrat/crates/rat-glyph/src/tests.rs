use std::io::Write;

#[test]
fn exact_support_frame_matches_protocol_vector() {
    let prepared = crate::prepare_glyph_support(&crate::ProtocolLimits::conservative()).unwrap();
    assert_eq!(prepared.bytes(), b"\x1b_25a1;s\x1b\\");
}

#[test]
fn exact_query_and_clear_frames_match_protocol_vectors() {
    let limits = crate::ProtocolLimits::conservative();
    assert_eq!(
        crate::prepare_glyph_query(crate::QueryRequest { codepoint: 0xe000 }, &limits)
            .unwrap()
            .bytes(),
        b"\x1b_25a1;q;cp=e000\x1b\\"
    );
    assert_eq!(
        crate::prepare_glyph_clear(crate::ClearRequest { slot: Some(0xe000) }, &limits)
            .unwrap()
            .bytes(),
        b"\x1b_25a1;c;cp=e000\x1b\\"
    );
    assert_eq!(
        crate::prepare_glyph_clear(crate::ClearRequest { slot: None }, &limits)
            .unwrap()
            .bytes(),
        b"\x1b_25a1;c\x1b\\"
    );
}

#[test]
fn registration_is_complete_and_keeps_fallback() {
    let limits = crate::ProtocolLimits::conservative();
    let payload = [0, 1, 2];
    let prepared = crate::prepare_glyph_registration(
        crate::CheckedRegistrationRequest::new(0xe000, crate::Encoding::Glyf, &payload, "[]"),
        &limits,
    )
    .unwrap();
    assert_eq!(prepared.fallback(), Some("[]"));
    assert_eq!(
        prepared.bytes(),
        b"\x1b_25a1;r;cp=e000;fmt=glyf;reply=1;upm=1000;aw=1000;lh=1000;width=1;size=height;align=center,center;pad=0,0,0,0;AAEC\x1b\\"
    );
    assert!(!format!("{prepared:?}").contains("AAEC"));
}

#[test]
fn invalid_registration_happens_before_writer_use() {
    let limits = crate::ProtocolLimits::conservative();
    let payload = [1];
    let error = crate::prepare_glyph_registration(
        crate::CheckedRegistrationRequest::new(0x41, crate::Encoding::Glyf, &payload, "A"),
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.code(), crate::ErrorCode::NonPrivateUseSlot);
}

#[test]
fn support_is_fallback_first() {
    assert_eq!(
        crate::classify_support(&crate::CapabilitySnapshot::unknown(), crate::Encoding::Glyf),
        crate::SupportStatus::Unknown
    );
    assert!(crate::SupportStatus::Unknown.renders_fallback());
    assert_eq!(
        crate::classify_support(
            &crate::CapabilitySnapshot::supported(vec![crate::Encoding::Glyf]),
            crate::Encoding::ColrV1
        ),
        crate::SupportStatus::Denied
    );
}

struct ShortWriter {
    bytes: Vec<u8>,
    interrupted: bool,
    fail_after: Option<usize>,
}

impl Write for ShortWriter {
    fn write(&mut self, input: &[u8]) -> std::io::Result<usize> {
        if self.interrupted {
            self.interrupted = false;
            return Err(std::io::Error::from(std::io::ErrorKind::Interrupted));
        }
        if self.fail_after == Some(self.bytes.len()) {
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        }
        let remaining = self
            .fail_after
            .map_or(input.len(), |limit| limit.saturating_sub(self.bytes.len()));
        let count = remaining.min(2).min(input.len());
        if count == 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        }
        self.bytes.extend_from_slice(&input[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn writer_loops_short_and_interrupted_writes() {
    let prepared = crate::prepare_glyph_support(&crate::ProtocolLimits::conservative()).unwrap();
    let mut writer = ShortWriter {
        bytes: Vec::new(),
        interrupted: true,
        fail_after: None,
    };
    let outcome = crate::write_prepared_glyph_frames(&mut writer, &prepared).unwrap();
    assert_eq!(outcome.bytes_written, prepared.prepared_bytes());
    assert_eq!(writer.bytes, prepared.bytes());
}

#[test]
fn writer_reports_exact_partial_prefix() {
    let prepared = crate::prepare_glyph_support(&crate::ProtocolLimits::conservative()).unwrap();
    let mut writer = ShortWriter {
        bytes: Vec::new(),
        interrupted: false,
        fail_after: Some(3),
    };
    let error = crate::write_prepared_glyph_frames(&mut writer, &prepared).unwrap_err();
    assert_eq!(error.bytes_written(), 3);
    assert!(error.may_be_partial());
    assert_eq!(&writer.bytes, &prepared.bytes()[..3]);
}
