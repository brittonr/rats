use std::path::{Path, PathBuf};
use std::time::Duration;

use iced::widget::{column, scrollable, text};
use iced::{Element, Event, Subscription, Task, event};

use iced_showcase::evidence::{
    iced_evidence_matrix, validate_iced_evidence, write_portable_evidence,
};
use iced_showcase::fixtures::{
    IcedChromeFixture, IcedDialogFixture, IcedThemeFixture, iced_chrome_fixture,
    iced_dialog_fixture, iced_theme_fixture, iced_workspace_fixture,
};
use iced_showcase::gallery;
use iced_showcase::runtime::{IcedShellMessage, IcedShellState};
use iced_showcase::smoke::{
    DisplaySession, NativeSmokeReceipt, SMOKE_DEADLINE_SECONDS, SmokeEvent, SmokeProgress,
    SmokeRun, contain_backend_panic, read_native_smoke_receipt, validate_native_smoke_receipt,
    windowing_backend, write_native_smoke_receipt,
};
use iced_showcase::views;
use iced_widgets::dialog::IcedDialogEvent;
use iced_widgets::input::{
    IcedGeometryContext, IcedInputAdapter, IcedNormalizedInput, IcedWindowInput,
};
use ratcore::animation_parity::AnimationReducedMotionPolicy;

const DEFAULT_WIDTH: f32 = 900.0;
const DEFAULT_HEIGHT: f32 = 650.0;
const ACTION_WORKSPACE_SAVE: &str = "workspace.save";
const ACTION_WORKSPACE_RUN_TESTS: &str = "workspace.run-tests";

#[derive(Debug, Clone)]
enum Message {
    Native(Event),
    Frame,
    Deadline,
    RunPositiveFixture,
    Dialog(IcedDialogEvent),
    MotionPreference(bool),
    NoOp,
}

#[derive(Clone)]
struct ShowcaseState {
    theme_fixture: IcedThemeFixture,
    chrome_fixture: IcedChromeFixture,
    dialog_fixture: IcedDialogFixture,
    dialog_outcome: String,
    workspace_fixture: Vec<iced_showcase::replay::IcedReplayArtifact>,
    shell: IcedShellState,
    input: IcedInputAdapter,
    motion: AnimationReducedMotionPolicy,
    catalog_input: ratcore::action_registry::CatalogInput,
    workspace_saved: bool,
    smoke_receipt: Option<PathBuf>,
    run: SmokeRun,
    #[cfg(feature = "splat-gpu")]
    splat: Option<std::sync::Arc<std::sync::Mutex<iced_showcase::splat::SplatDemo>>>,
}

impl ShowcaseState {
    /// Builds the shell. A smoke run supplies its receipt path and the window path it took.
    fn new(smoke: Option<(PathBuf, &'static str)>) -> Result<Self, String> {
        let (smoke_receipt, backend) = match smoke {
            Some((path, backend)) => (Some(path), backend),
            None => (None, iced_showcase::iced_backend()),
        };
        Ok(Self {
            theme_fixture: iced_theme_fixture()
                .map_err(|issues| format!("theme projection failed: {issues:?}"))?,
            chrome_fixture: iced_chrome_fixture(120),
            dialog_fixture: iced_dialog_fixture()
                .map_err(|issue| format!("dialog fixture failed: {issue:?}"))?,
            dialog_outcome: "none".to_string(),
            workspace_fixture: iced_workspace_fixture(),
            shell: IcedShellState::default(),
            input: IcedInputAdapter::new(IcedGeometryContext::logical(
                f64::from(DEFAULT_WIDTH),
                f64::from(DEFAULT_HEIGHT),
                1.0,
            )),
            motion: AnimationReducedMotionPolicy::FullMotion,
            catalog_input: showcase_catalog_input()?,
            workspace_saved: false,
            smoke_receipt,
            run: SmokeRun::new(backend),
            #[cfg(feature = "splat-gpu")]
            splat: iced_showcase::splat::SplatDemo::new()
                .map(|demo| std::sync::Arc::new(std::sync::Mutex::new(demo))),
        })
    }

    fn is_smoke(&self) -> bool {
        self.smoke_receipt.is_some()
    }
}

fn main() {
    let code = match run_cli() {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("iced-showcase: {error}");
            1
        }
    };
    std::process::exit(code);
}

fn run_cli() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => run_application(None),
        [command] if command == "--generate-evidence" => write_portable_evidence(workspace_root()),
        [command] if command == "--validate-evidence" => {
            let root = workspace_root();
            let records = iced_evidence_matrix(&root);
            let issues = validate_iced_evidence(&root, &records);
            if issues.is_empty() {
                Ok(())
            } else {
                Err(format!("Iced evidence invalid: {issues:?}"))
            }
        }
        [command, path] if command == "--validate-receipt" => {
            let receipt = read_native_smoke_receipt(path)?;
            let issues = validate_native_smoke_receipt(&receipt);
            if issues.is_empty() {
                Ok(())
            } else {
                Err(format!("native receipt invalid: {issues:?}"))
            }
        }
        [command, flag, path] if command == "--smoke" && flag == "--receipt" => {
            run_native_smoke(PathBuf::from(path))
        }
        _ => Err("usage: iced-showcase [--generate-evidence|--validate-evidence|--validate-receipt PATH|--smoke --receipt PATH]".to_string()),
    }
}

fn run_native_smoke(receipt_path: PathBuf) -> Result<(), String> {
    let session = DisplaySession::from_variables(env_is_set);
    let backend = match windowing_backend(iced_showcase::TARGET_TRIPLE, session) {
        Ok(backend) => backend,
        Err((stage, diagnostic)) => {
            let receipt =
                NativeSmokeReceipt::failed(iced_showcase::iced_backend(), stage, diagnostic);
            write_native_smoke_receipt(&receipt_path, &receipt)?;
            return Err(format!(
                "native smoke failed at stage {stage}: {diagnostic}"
            ));
        }
    };
    match contain_backend_panic(|| run_application(Some((receipt_path.clone(), backend)))) {
        Ok(()) => accepted_receipt(&receipt_path, backend),
        Err(error) => {
            let receipt = NativeSmokeReceipt::failed(
                backend,
                "backend-initialization",
                "Iced native window or renderer initialization failed",
            );
            write_native_smoke_receipt(receipt_path, &receipt)?;
            Err(error)
        }
    }
}

/// Accepts the receipt a run left behind only when it is the pass receipt. A failure receipt is
/// reported with the stage it names.
fn accepted_receipt(path: &Path, backend: &str) -> Result<(), String> {
    let receipt = read_native_smoke_receipt(path)?;
    if receipt == NativeSmokeReceipt::passed(backend) {
        return Ok(());
    }
    Err(match receipt.diagnostic {
        Some(diagnostic) => format!(
            "native smoke failed at stage {}: {diagnostic}",
            receipt.stage
        ),
        None => "native smoke exited without an accepted pass receipt".to_string(),
    })
}

/// A variable counts only when it is set and non-empty, the way `winit` reads the session.
fn env_is_set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty())
}

fn run_application(smoke: Option<(PathBuf, &'static str)>) -> Result<(), String> {
    let state = ShowcaseState::new(smoke)?;
    iced::application(move || (state.clone(), startup_task(&state)), update, view)
        .title("Rats Iced")
        .subscription(subscription)
        .theme(views::shell_theme())
        .window_size((DEFAULT_WIDTH, DEFAULT_HEIGHT))
        .exit_on_close_request(false)
        .run()
        .map_err(|_| "Iced application runtime failed".to_string())
}

/// Starts the bounded wait that turns a stalled smoke into a named failure stage.
///
/// The `thread-pool` executor has no timer, and sleeping inside a pool task would starve a
/// one-CPU pool, so a dedicated thread sleeps and then drops the sender, which completes the
/// receiver the task awaits.
fn startup_task(state: &ShowcaseState) -> Task<Message> {
    let mut tasks = vec![Task::perform(
        observe_reduced_motion(),
        Message::MotionPreference,
    )];
    if state.is_smoke() {
        let (expire, expired) = iced::futures::channel::oneshot::channel::<()>();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(SMOKE_DEADLINE_SECONDS));
            drop(expire);
        });
        tasks.push(Task::perform(expired, |_| Message::Deadline));
    }
    Task::batch(tasks)
}

/// Observes the platform motion preference without reading it from a view.
async fn observe_reduced_motion() -> bool {
    let env = std::env::var("RATS_REDUCED_MOTION").unwrap_or_default();
    if matches!(
        env.to_ascii_lowercase().as_str(),
        "1" | "true" | "reduce" | "reduced"
    ) {
        return true;
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
        {
            let value = String::from_utf8_lossy(&output.stdout);
            if value.trim() == "false" {
                return true;
            }
        }
    }
    false
}

fn policy_for_reduced_motion(reduced: bool) -> AnimationReducedMotionPolicy {
    if reduced {
        AnimationReducedMotionPolicy::Snap
    } else {
        AnimationReducedMotionPolicy::FullMotion
    }
}

fn showcase_catalog_input() -> Result<ratcore::action_registry::CatalogInput, String> {
    use ratcore::action_registry::{
        APPLICATION_DEFAULT_LAYER_ID, ActionDescriptor, ActionRendererAdapter, ActionSource,
        BindingCatalogBuilder, CatalogInput,
    };
    let actions = vec![
        ActionDescriptor::new(
            ACTION_WORKSPACE_SAVE,
            "Save",
            ActionSource::new("iced-showcase"),
        )
        .with_category("workspace"),
        ActionDescriptor::new(
            ACTION_WORKSPACE_RUN_TESTS,
            "Run positive fixture",
            ActionSource::new("iced-showcase"),
        )
        .with_category("workspace"),
    ];
    let defaults = BindingCatalogBuilder::application_defaults(1)
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            ACTION_WORKSPACE_SAVE,
            "Ctrl+s",
        )
        .map_err(|issues| format!("save binding: {issues:?}"))?
        .bind(
            APPLICATION_DEFAULT_LAYER_ID,
            ACTION_WORKSPACE_RUN_TESTS,
            "Ctrl+Enter",
        )
        .map_err(|issues| format!("run binding: {issues:?}"))?;
    CatalogInput::new(actions, defaults, 1, ActionRendererAdapter::Iced)
        .map_err(|error| format!("iced input catalog rejected: {error:?}"))
}

fn subscription(_state: &ShowcaseState) -> Subscription<Message> {
    Subscription::batch([
        event::listen().map(Message::Native),
        iced::window::frames().map(|_| Message::Frame),
    ])
}

fn update(state: &mut ShowcaseState, message: Message) -> Task<Message> {
    match message {
        Message::Frame => handle_frame(state),
        Message::Deadline => {
            let ended = state.run.deadline_elapsed();
            finish(state, ended)
        }
        Message::RunPositiveFixture => {
            let output = state.shell.update(&IcedShellMessage::RunWorkspaceFixture(
                "workspace-shell.positive".to_string(),
            ));
            settle(
                state,
                if output.accepted {
                    SmokeEvent::InteractionAccepted
                } else {
                    SmokeEvent::InteractionRejected
                },
            )
        }
        Message::NoOp => {
            let _ = state.shell.update(&IcedShellMessage::NoOp);
            Task::none()
        }
        Message::Dialog(event) => {
            let outcome = state.dialog_fixture.apply(event);
            state.dialog_outcome = outcome.label();
            state.shell.record_diagnostics(&outcome.diagnostics);
            Task::none()
        }
        Message::MotionPreference(reduced) => {
            state.motion = policy_for_reduced_motion(reduced);
            Task::none()
        }
        Message::Native(native) => {
            #[cfg(feature = "splat-gpu")]
            if let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) = &native {
                if let Some(splat) = state.splat.as_ref() {
                    if let Ok(mut splat) = splat.lock() {
                        if splat.handle_key(key.clone()) {
                            return Task::none();
                        }
                    }
                }
            }
            match state.input.normalize_event(native) {
                Ok(inputs) => handle_native_inputs(state, &inputs),
                Err(issue) => {
                    state
                        .shell
                        .record_diagnostics(&[format!("native-input:{:?}", issue.code)]);
                    Task::none()
                }
            }
        }
    }
}

fn handle_frame(state: &mut ShowcaseState) -> Task<Message> {
    let first_frame = state.run.progress() == SmokeProgress::Starting;
    let task = settle(state, SmokeEvent::Frame);
    #[cfg(feature = "splat-gpu")]
    if let Some(splat) = state.splat.as_ref() {
        // A finished worker sort replaces the primitive; the window already
        // renders every frame, so no separate redraw request is needed.
        if let Ok(mut splat) = splat.lock() {
            let _ = splat.poll();
        }
    }
    if first_frame {
        return Task::done(Message::RunPositiveFixture);
    }
    task
}

/// Feeds one observation to the smoke run and exits when it ends a smoke.
fn settle(state: &mut ShowcaseState, event: SmokeEvent) -> Task<Message> {
    let ended = state.run.observe(event);
    finish(state, ended)
}

/// Records the receipt that ends a smoke run and asks the runtime to exit. An interactive
/// session has no receipt path, so it records nothing and keeps running.
fn finish(state: &mut ShowcaseState, ended: Option<NativeSmokeReceipt>) -> Task<Message> {
    let Some(receipt) = ended else {
        return Task::none();
    };
    if !state.is_smoke() {
        return Task::none();
    }
    record_receipt(state, &receipt);
    iced::exit()
}

fn record_receipt(state: &mut ShowcaseState, receipt: &NativeSmokeReceipt) {
    if let Some(path) = &state.smoke_receipt
        && write_native_smoke_receipt(path, receipt).is_err()
    {
        state
            .shell
            .record_diagnostics(&["native-receipt-write-failed".to_string()]);
    }
}

fn handle_native_inputs(
    state: &mut ShowcaseState,
    inputs: &[IcedNormalizedInput],
) -> Task<Message> {
    for input in inputs {
        match input {
            IcedNormalizedInput::Window(IcedWindowInput::RedrawRequested) => {}
            IcedNormalizedInput::Window(IcedWindowInput::CloseRequested) => {
                if let Some(receipt) = state.run.close_requested()
                    && state.is_smoke()
                {
                    record_receipt(state, &receipt);
                }
                return iced::exit();
            }
            IcedNormalizedInput::Window(IcedWindowInput::Resized { width, height }) => {
                state.input.set_geometry(IcedGeometryContext::logical(
                    f64::from(*width),
                    f64::from(*height),
                    1.0,
                ));
                state.chrome_fixture =
                    iced_chrome_fixture(u16::try_from(*width / 8).unwrap_or(u16::MAX));
            }
            IcedNormalizedInput::Key(key) => {
                let Some(stroke) = key.stroke.as_ref() else {
                    continue;
                };
                match state.catalog_input.push_stroke(stroke) {
                    ratcore::action_registry::CatalogInputOutcome::Invoked {
                        action_id, ..
                    } => match action_id.as_str() {
                        ACTION_WORKSPACE_SAVE => {
                            state.workspace_saved = true;
                            state
                                .shell
                                .record_diagnostics(&["workspace-save-accepted".to_string()]);
                        }
                        ACTION_WORKSPACE_RUN_TESTS => {
                            return Task::done(Message::RunPositiveFixture);
                        }
                        _ => {}
                    },
                    ratcore::action_registry::CatalogInputOutcome::Stale(reason) => {
                        state
                            .shell
                            .record_diagnostics(&[format!("input-stale:{reason}")]);
                    }
                    _ => {}
                }
            }
            IcedNormalizedInput::Text(_)
            | IcedNormalizedInput::Pointer(_)
            | IcedNormalizedInput::Window(_) => {}
        }
    }
    Task::none()
}

fn view(state: &ShowcaseState) -> Element<'_, Message> {
    let selected_theme = &state.theme_fixture.themes[0];

    let body = column![
        text("Rats · Iced native").size(28),
        text(format!(
            "target={} · iced={} · backend={}",
            iced_showcase::TARGET_TRIPLE,
            iced_showcase::ICED_VERSION,
            iced_showcase::iced_backend()
        )),
        text(format!("motion-policy={:?}", state.motion)),
        views::theme_tokens(&state.theme_fixture),
        views::chrome_shell(&state.chrome_fixture, &Message::NoOp),
        views::dialog_basic(&state.dialog_fixture, selected_theme, Message::Dialog),
        text(format!("dialog-outcome={}", state.dialog_outcome)),
        gallery::adapter_gallery(selected_theme, &Message::NoOp),
        views::workspace_shell(
            state.shell.model.accepted_transitions,
            &state.workspace_fixture
        ),
    ]
    .spacing(selected_theme.gap)
    .padding(selected_theme.padding)
    .max_width(1100);

    #[cfg(feature = "splat-gpu")]
    let body = match state.splat.as_ref() {
        Some(splat) => match splat.lock() {
            Ok(splat) => {
                let body = body.push(splat.view::<Message>());
                body
            }
            Err(_) => body,
        },
        None => body,
    };

    views::themed_frame(selected_theme, scrollable(body))
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_rebinding_retires_the_old_chord() {
        use ratcore::action_registry::{
            CatalogInputOutcome, parse_key_sequence, parse_logical_stroke,
        };
        let mut input = showcase_catalog_input().expect("iced catalog");
        let binding = input
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == ACTION_WORKSPACE_SAVE)
            .expect("save binding")
            .id
            .clone();
        let outcome = input.rebind(
            &binding,
            parse_key_sequence("g s").expect("two-stroke sequence"),
        );
        assert!(outcome.accepted, "{:?}", outcome.diagnostics);

        assert_eq!(
            input.push_stroke(&parse_logical_stroke("Ctrl+s").expect("old chord")),
            CatalogInputOutcome::Unbound
        );
        assert!(matches!(
            input.push_stroke(&parse_logical_stroke("g").expect("g")),
            CatalogInputOutcome::Pending(_)
        ));
        let invoked = input.push_stroke(&parse_logical_stroke("s").expect("s"));
        assert!(matches!(
            invoked,
            CatalogInputOutcome::Invoked { ref action_id, .. }
                if action_id.as_str() == ACTION_WORKSPACE_SAVE
        ));
    }

    #[test]
    fn a_reduced_motion_observation_selects_the_snap_policy() {
        assert_eq!(
            policy_for_reduced_motion(true),
            AnimationReducedMotionPolicy::Snap
        );
        assert_eq!(
            policy_for_reduced_motion(false),
            AnimationReducedMotionPolicy::FullMotion
        );
    }
}
