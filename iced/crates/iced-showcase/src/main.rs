use std::path::{Path, PathBuf};

use iced::widget::{column, scrollable, text};
use iced::{Element, Event, Subscription, Task, event};

use iced_showcase::evidence::{
    iced_evidence_matrix, validate_iced_evidence, write_portable_evidence,
};
use iced_showcase::fixtures::{
    IcedChromeFixture, IcedDialogFixture, IcedThemeFixture, iced_chrome_fixture,
    iced_dialog_fixture, iced_theme_fixture, iced_workspace_fixture,
};
use iced_showcase::runtime::{IcedShellMessage, IcedShellState};
use iced_showcase::smoke::{
    NativeSmokeReceipt, read_native_smoke_receipt, validate_native_smoke_receipt,
    write_native_smoke_receipt,
};
use iced_showcase::views;
use iced_widgets::dialog::IcedDialogEvent;
use iced_widgets::input::{
    IcedGeometryContext, IcedInputAdapter, IcedNormalizedInput, IcedWindowInput,
};

const DEFAULT_WIDTH: f32 = 900.0;
const DEFAULT_HEIGHT: f32 = 650.0;

#[derive(Debug, Clone)]
enum Message {
    Native(Event),
    Frame,
    RunPositiveFixture,
    Dialog(IcedDialogEvent),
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
    smoke_receipt: Option<PathBuf>,
    initial_render_seen: bool,
    interaction_accepted: bool,
}

impl ShowcaseState {
    fn new(smoke_receipt: Option<PathBuf>) -> Result<Self, String> {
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
            smoke_receipt,
            initial_render_seen: false,
            interaction_accepted: false,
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
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        let receipt = NativeSmokeReceipt::failed(
            "display-preflight",
            "no X11 DISPLAY or Wayland display was supplied",
        );
        write_native_smoke_receipt(&receipt_path, &receipt)?;
        return Err("native smoke display preflight failed".to_string());
    }
    match run_application(Some(receipt_path.clone())) {
        Ok(()) => {
            let receipt = read_native_smoke_receipt(&receipt_path)?;
            if receipt == NativeSmokeReceipt::passed() {
                Ok(())
            } else {
                Err("native smoke exited without an accepted pass receipt".to_string())
            }
        }
        Err(error) => {
            let receipt = NativeSmokeReceipt::failed(
                "backend-initialization",
                "Iced native window or renderer initialization failed",
            );
            write_native_smoke_receipt(receipt_path, &receipt)?;
            Err(error)
        }
    }
}

fn run_application(smoke_receipt: Option<PathBuf>) -> Result<(), String> {
    let state = ShowcaseState::new(smoke_receipt)?;
    iced::application(move || (state.clone(), Task::none()), update, view)
        .title("Rats Iced")
        .subscription(subscription)
        .theme(views::shell_theme())
        .window_size((DEFAULT_WIDTH, DEFAULT_HEIGHT))
        .exit_on_close_request(false)
        .run()
        .map_err(|_| "Iced application runtime failed".to_string())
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
        Message::RunPositiveFixture => {
            let output = state.shell.update(&IcedShellMessage::RunWorkspaceFixture(
                "workspace-shell.positive".to_string(),
            ));
            state.interaction_accepted = output.accepted;
            Task::none()
        }
        Message::NoOp => {
            let _ = state.shell.update(&IcedShellMessage::NoOp);
            Task::none()
        }
        Message::Dialog(event) => {
            let outcome = state.dialog_fixture.apply(event);
            state.dialog_outcome = outcome.label();
            state.shell.diagnostics.extend(outcome.diagnostics);
            Task::none()
        }
        Message::Native(native) => match state.input.normalize_event(native) {
            Ok(inputs) => handle_native_inputs(state, &inputs),
            Err(issue) => {
                state
                    .shell
                    .diagnostics
                    .push(format!("native-input:{:?}", issue.code));
                Task::none()
            }
        },
    }
}

fn handle_frame(state: &mut ShowcaseState) -> Task<Message> {
    if !state.initial_render_seen {
        state.initial_render_seen = true;
        return Task::done(Message::RunPositiveFixture);
    }
    if state.is_smoke() && state.interaction_accepted {
        if let Some(path) = &state.smoke_receipt
            && write_native_smoke_receipt(path, &NativeSmokeReceipt::passed()).is_err()
        {
            state
                .shell
                .diagnostics
                .push("native-receipt-write-failed".to_string());
        }
        return iced::exit();
    }
    Task::none()
}

fn handle_native_inputs(
    state: &mut ShowcaseState,
    inputs: &[IcedNormalizedInput],
) -> Task<Message> {
    for input in inputs {
        match input {
            IcedNormalizedInput::Window(IcedWindowInput::RedrawRequested) => {}
            IcedNormalizedInput::Window(IcedWindowInput::CloseRequested) => {
                if state.is_smoke()
                    && let Some(path) = &state.smoke_receipt
                {
                    let _ = write_native_smoke_receipt(
                        path,
                        &NativeSmokeReceipt::failed(
                            "close-before-complete",
                            "native close arrived before bounded smoke completion",
                        ),
                    );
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
            IcedNormalizedInput::Key(_)
            | IcedNormalizedInput::Text(_)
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
            iced_showcase::ICED_BACKEND
        )),
        views::theme_tokens(&state.theme_fixture),
        views::chrome_shell(&state.chrome_fixture, &Message::NoOp),
        views::dialog_basic(&state.dialog_fixture, selected_theme, Message::Dialog),
        text(format!("dialog-outcome={}", state.dialog_outcome)),
        views::workspace_shell(
            state.shell.model.accepted_transitions,
            &state.workspace_fixture
        ),
    ]
    .spacing(selected_theme.gap)
    .padding(selected_theme.padding)
    .max_width(1100);

    views::themed_frame(selected_theme, scrollable(body))
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
