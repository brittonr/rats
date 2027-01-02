//! Unit tests for GPU smoke receipt validation and state progression.

use std::time::Instant;

use crate::splat::SplatDemo;

use super::receipt::close_to;
use super::*;

#[test]
fn frame_intervals_report_percentiles() {
    let intervals = FrameIntervals::from_samples(vec![30, 10, 20, 40, 50]).expect("samples");
    assert_eq!(intervals.samples, 5);
    assert_eq!(intervals.p50_us, 30);
    assert_eq!(intervals.p95_us, 50);
    assert_eq!(intervals.min_us, 10);
    assert_eq!(intervals.max_us, 50);
}

#[test]
fn tiny_skia_identity_fails_the_adapter_stage() {
    let mut run = GpuSmokeRun::new();
    run.set_graphics(AdapterIdentity {
        backend: "tiny-skia".to_string(),
        adapter: "CPU".to_string(),
    });
    assert_eq!(run.stage(), GpuStage::Warmup);
    let receipt = run.receipt(&fake_demo(), "wayland", "immediate");
    assert_eq!(receipt.status, "fail");
    assert_eq!(receipt.stage, "graphics-adapter");
    assert!(
        receipt
            .diagnostic
            .as_deref()
            .unwrap_or_default()
            .contains("tiny-skia")
    );
}

#[test]
fn passing_receipt_binds_the_ordered_resize_transitions() {
    let mut receipt = passing_receipt();
    assert!(validate_gpu_smoke_receipt(&receipt).is_empty());

    receipt
        .observed_sizes
        .retain(|&(width, height)| !close_to((width, height), RESIZE_SMALL));
    assert!(
        validate_gpu_smoke_receipt(&receipt)
            .iter()
            .any(|issue| issue.contains("requested small then restored sizes"))
    );

    receipt.observed_sizes = vec![RESIZE_RESTORED, RESIZE_SMALL];
    assert!(
        validate_gpu_smoke_receipt(&receipt)
            .iter()
            .any(|issue| issue.contains("requested small then restored sizes"))
    );
}

#[test]
fn resize_observations_keep_transitions_not_repeats() {
    let mut run = GpuSmokeRun::new();
    run.observe_resize(900.0, 650.0);
    run.observe_resize(900.0, 650.0);
    assert_eq!(run.observed_sizes(), &[(900.0, 650.0)]);
    run.observe_resize(700.0, 520.0);
    run.observe_resize(900.0, 650.0);
    assert_eq!(
        run.observed_sizes(),
        &[(900.0, 650.0), (700.0, 520.0), (900.0, 650.0)]
    );
}

#[test]
fn full_stage_progression_reaches_complete_with_valid_receipt_and_json_roundtrip() {
    let mut run = GpuSmokeRun::new();
    let mut now = Instant::now();
    assert_eq!(run.stage(), GpuStage::WaitingAdapter);
    assert_eq!(run.on_frame(now), GpuFrameAction::Redraw);

    run.set_graphics(AdapterIdentity {
        backend: "Vulkan".to_string(),
        adapter: "RADV test device".to_string(),
    });
    assert_eq!(run.stage(), GpuStage::Warmup);
    assert_eq!(
        run.graphics_label().as_deref(),
        Some("RADV test device/Vulkan")
    );

    for _ in 0..WARMUP_FRAMES {
        now += std::time::Duration::from_millis(16);
        assert_eq!(run.on_frame(now), GpuFrameAction::Redraw);
    }
    assert_eq!(run.stage(), GpuStage::Orbit);

    for _ in 0..2 {
        now += std::time::Duration::from_millis(16);
        assert!(matches!(run.on_frame(now), GpuFrameAction::Orbit { .. }));
        run.record_orbit(true);
    }
    assert_eq!(run.stage(), GpuStage::Zoom);

    for _ in 0..2 {
        now += std::time::Duration::from_millis(16);
        assert!(matches!(run.on_frame(now), GpuFrameAction::Zoom { .. }));
        run.record_zoom(true);
    }
    assert_eq!(run.stage(), GpuStage::ResizeSmall);

    now += std::time::Duration::from_millis(16);
    assert_eq!(
        run.on_frame(now),
        GpuFrameAction::Resize {
            width: RESIZE_SMALL.0,
            height: RESIZE_SMALL.1,
        }
    );
    run.observe_resize(RESIZE_SMALL.0, RESIZE_SMALL.1);
    assert_eq!(run.stage(), GpuStage::ResizeBack);

    now += std::time::Duration::from_millis(16);
    assert_eq!(
        run.on_frame(now),
        GpuFrameAction::Resize {
            width: RESIZE_RESTORED.0,
            height: RESIZE_RESTORED.1,
        }
    );
    run.observe_resize(RESIZE_RESTORED.0, RESIZE_RESTORED.1);
    assert_eq!(run.stage(), GpuStage::Drill);

    now += std::time::Duration::from_millis(16);
    assert_eq!(run.on_frame(now), GpuFrameAction::Drill);
    run.record_device_loss(DeviceLossEvidence {
        result: "pass".to_string(),
        scope: "fresh-device-rebuild-same-adapter".to_string(),
        adapter: "RADV test device".to_string(),
        backend: "Vulkan".to_string(),
        first_coverage: 10,
        recovered_coverage: 10,
    });
    assert_eq!(run.stage(), GpuStage::Timing);

    // First timing frame seeds last_frame, next GPU_SMOKE_TIMING_SAMPLES frames record intervals.
    for sample in 0..=GPU_SMOKE_TIMING_SAMPLES {
        now += std::time::Duration::from_millis(16);
        let action = run.on_frame(now);
        if sample == GPU_SMOKE_TIMING_SAMPLES {
            assert_eq!(action, GpuFrameAction::Finish);
        } else {
            assert_eq!(action, GpuFrameAction::Redraw);
        }
    }
    assert_eq!(run.stage(), GpuStage::Complete);

    let demo = fake_demo();
    let receipt = run.receipt(&demo, "wayland", "mailbox");
    assert_eq!(receipt.status, "pass");
    assert_eq!(receipt.stage, "complete");
    assert!(receipt.orbit_applied);
    assert!(receipt.zoom_applied);
    assert!(receipt.resize_applied);
    assert!(receipt.device_loss.is_some());
    assert_eq!(
        receipt.frame_intervals.map(|intervals| intervals.samples),
        Some(u32::try_from(GPU_SMOKE_TIMING_SAMPLES).unwrap_or(u32::MAX))
    );
    let serialized = serde_json::to_vec(&receipt).expect("serialize gpu receipt");
    let round_trip: GpuSmokeReceipt =
        serde_json::from_slice(&serialized).expect("deserialize gpu receipt");
    assert_eq!(round_trip, receipt);
}

fn passing_receipt() -> GpuSmokeReceipt {
    GpuSmokeReceipt {
        schema: GPU_SMOKE_SCHEMA.to_string(),
        status: "pass".to_string(),
        stage: "complete".to_string(),
        target: crate::TARGET_TRIPLE.to_string(),
        iced_version: crate::ICED_VERSION.to_string(),
        gpu_path: "wgpu-27".to_string(),
        window_backend: "wayland".to_string(),
        present_mode: "mailbox".to_string(),
        graphics: Some(AdapterIdentity {
            backend: "Vulkan".to_string(),
            adapter: "RADV test device".to_string(),
        }),
        initial_size: INITIAL_SIZE,
        observed_sizes: vec![RESIZE_SMALL, RESIZE_RESTORED],
        splats: u32::try_from(GPU_SMOKE_SPLATS).unwrap_or(u32::MAX),
        packed_gaussians: 1_000_000,
        packs: 1,
        worker_sorts: 1,
        camera_changes: 2,
        orbit_applied: true,
        zoom_applied: true,
        resize_applied: true,
        draws: 1,
        device_loss: Some(DeviceLossEvidence {
            result: "pass".to_string(),
            scope: "fresh-device-rebuild-same-adapter".to_string(),
            adapter: "RADV test device".to_string(),
            backend: "Vulkan".to_string(),
            first_coverage: 1,
            recovered_coverage: 1,
        }),
        frame_intervals: FrameIntervals::from_samples(vec![1_000; 60]),
        exit_reason: "gpu-smoke-complete".to_string(),
        diagnostic: None,
    }
}

fn fake_demo() -> SplatDemo {
    SplatDemo::with_count(7, 64, 320, 240).expect("fixture packs")
}
