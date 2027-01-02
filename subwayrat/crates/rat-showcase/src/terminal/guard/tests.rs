use std::cell::RefCell;
use std::rc::Rc;

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    EnableRaw,
    DisableRaw,
    EnterAlternate,
    LeaveAlternate,
    HideCursor,
    ShowCursor,
    EnableMouse,
    DisableMouse,
}

#[derive(Clone)]
struct Recorder {
    steps: Rc<RefCell<Vec<Step>>>,
    fail_on: Option<Step>,
}

impl Recorder {
    fn new(fail_on: Option<Step>) -> (Self, Rc<RefCell<Vec<Step>>>) {
        let steps = Rc::new(RefCell::new(Vec::new()));
        (
            Self {
                steps: Rc::clone(&steps),
                fail_on,
            },
            steps,
        )
    }

    fn record(&self, step: Step) -> std::io::Result<()> {
        self.steps.borrow_mut().push(step);
        if self.fail_on == Some(step) {
            Err(std::io::Error::other(format!("failed {step:?}")))
        } else {
            Ok(())
        }
    }
}

impl LifecycleOps for Recorder {
    fn enable_raw_mode(&mut self) -> std::io::Result<()> {
        self.record(Step::EnableRaw)
    }

    fn disable_raw_mode(&mut self) -> std::io::Result<()> {
        self.record(Step::DisableRaw)
    }

    fn enter_alternate_screen(&mut self) -> std::io::Result<()> {
        self.record(Step::EnterAlternate)
    }

    fn leave_alternate_screen(&mut self) -> std::io::Result<()> {
        self.record(Step::LeaveAlternate)
    }

    fn hide_cursor(&mut self) -> std::io::Result<()> {
        self.record(Step::HideCursor)
    }

    fn show_cursor(&mut self) -> std::io::Result<()> {
        self.record(Step::ShowCursor)
    }

    fn enable_mouse_capture(&mut self) -> std::io::Result<()> {
        self.record(Step::EnableMouse)
    }

    fn disable_mouse_capture(&mut self) -> std::io::Result<()> {
        self.record(Step::DisableMouse)
    }
}

fn acquire_all(guard: &mut LifecycleGuard<Recorder>) -> std::io::Result<()> {
    guard.acquire_raw_mode()?;
    guard.acquire_alternate_screen()?;
    guard.acquire_hidden_cursor()?;
    guard.acquire_mouse_capture()
}

#[test]
fn normal_cleanup_is_ordered_and_idempotent() {
    let (ops, steps) = Recorder::new(None);
    let mut guard = LifecycleGuard::new(ops);
    acquire_all(&mut guard).expect("setup succeeds");

    assert!(guard.cleanup().is_clean());
    assert!(guard.cleanup().is_clean());
    drop(guard);

    assert_eq!(
        *steps.borrow(),
        vec![
            Step::EnableRaw,
            Step::EnterAlternate,
            Step::HideCursor,
            Step::EnableMouse,
            Step::DisableMouse,
            Step::ShowCursor,
            Step::LeaveAlternate,
            Step::DisableRaw,
        ]
    );
}

#[test]
fn partial_setup_only_restores_acquired_capabilities() {
    let (ops, steps) = Recorder::new(Some(Step::EnterAlternate));
    {
        let mut guard = LifecycleGuard::new(ops);
        assert!(guard.acquire_raw_mode().is_ok());
        assert!(guard.acquire_alternate_screen().is_err());
    }

    assert_eq!(
        *steps.borrow(),
        vec![Step::EnableRaw, Step::EnterAlternate, Step::DisableRaw]
    );
}

#[test]
fn cleanup_continues_after_one_restore_failure() {
    let (ops, steps) = Recorder::new(Some(Step::ShowCursor));
    let mut guard = LifecycleGuard::new(ops);
    acquire_all(&mut guard).expect("setup succeeds");

    let report = guard.cleanup();

    assert!(!report.is_clean());
    assert!(report.summary().contains("cursor"));
    assert!(steps.borrow().contains(&Step::LeaveAlternate));
    assert!(steps.borrow().contains(&Step::DisableRaw));
}

#[test]
fn primary_error_kind_and_message_remain_visible_with_cleanup_error() {
    let mut cleanup = CleanupReport::default();
    cleanup.push("cursor", std::io::Error::other("show failed"));
    let primary = std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "event read failed");

    let error = finish_run::<()>(Err(primary), cleanup).expect_err("run must fail");

    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
    assert!(error.to_string().starts_with("event read failed"));
    assert!(error.to_string().contains("cleanup also failed"));
}

#[test]
fn cleanup_error_fails_an_otherwise_successful_run() {
    let mut cleanup = CleanupReport::default();
    cleanup.push("raw mode", std::io::Error::other("disable failed"));

    let error = finish_run(Ok(()), cleanup).expect_err("cleanup must be reported");

    assert_eq!(error.kind(), std::io::ErrorKind::Other);
    assert!(error.to_string().contains("raw mode"));
}

#[test]
fn guard_attempts_restoration_during_unwind() {
    let (ops, steps) = Recorder::new(None);

    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut guard = LifecycleGuard::new(ops);
        acquire_all(&mut guard).expect("setup succeeds");
        panic!("fixture panic");
    }));

    assert!(panic_result.is_err());
    assert!(steps.borrow().contains(&Step::DisableMouse));
    assert!(steps.borrow().contains(&Step::ShowCursor));
    assert!(steps.borrow().contains(&Step::LeaveAlternate));
    assert!(steps.borrow().contains(&Step::DisableRaw));
}

#[test]
fn lifo_stack_unwinds_in_exact_reverse_acquisition_order_and_dedups_acquires() {
    let (ops, steps) = Recorder::new(None);
    {
        let mut guard = LifecycleGuard::new(ops);
        guard.acquire_hidden_cursor().expect("hide cursor");
        guard.acquire_raw_mode().expect("raw mode");
        guard.acquire_hidden_cursor().expect("idempotent re-acquire");
        guard.acquire_mouse_capture().expect("mouse capture");
    }

    assert_eq!(
        *steps.borrow(),
        vec![
            Step::HideCursor,
            Step::EnableRaw,
            Step::EnableMouse,
            Step::DisableMouse,
            Step::DisableRaw,
            Step::ShowCursor,
        ]
    );
}
