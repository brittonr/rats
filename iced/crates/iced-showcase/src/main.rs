use std::path::{Path, PathBuf};

use iced::widget::{Column, Row, button, column, container, scrollable, text};
use iced::{Background, Element, Event, Length, Subscription, Task, Theme, event};

use iced_showcase::evidence::{
    iced_evidence_matrix, validate_iced_evidence, write_portable_evidence,
};
use iced_showcase::fixtures::{
    IcedChromeFixture, IcedThemeFixture, iced_chrome_fixture, iced_theme_fixture,
    iced_workspace_fixture,
};
use iced_showcase::input::{
    IcedGeometryContext, IcedInputAdapter, IcedNormalizedInput, IcedWindowInput,
};
use iced_showcase::runtime::{PilotMessage, PilotShellState};
use iced_showcase::smoke::{
    NativeSmokeReceipt, read_native_smoke_receipt, validate_native_smoke_receipt,
    write_native_smoke_receipt,
};

const DEFAULT_WIDTH: f32 = 900.0;
const DEFAULT_HEIGHT: f32 = 650.0;

#[derive(Debug, Clone)]
enum Message {
    Native(Event),
    Frame,
    RunPositiveFixture,
    NoOp,
}

#[derive(Clone)]
struct ShowcaseState {
    theme_fixture: IcedThemeFixture,
    chrome_fixture: IcedChromeFixture,
    workspace_fixture: Vec<iced_showcase::replay::IcedReplayArtifact>,
    shell: PilotShellState,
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
            workspace_fixture: iced_workspace_fixture(),
            shell: PilotShellState::default(),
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
        .title("Rats Iced Native Pilot")
        .subscription(subscription)
        .theme(Theme::Dark)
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
            let output = state.shell.update(&PilotMessage::RunWorkspaceFixture(
                "workspace-shell.positive".to_string(),
            ));
            state.interaction_accepted = output.accepted;
            Task::none()
        }
        Message::NoOp => {
            let _ = state.shell.update(&PilotMessage::NoOp);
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
        if let Some(path) = &state.smoke_receipt {
            if write_native_smoke_receipt(path, &NativeSmokeReceipt::passed()).is_err() {
                state
                    .shell
                    .diagnostics
                    .push("native-receipt-write-failed".to_string());
            }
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
                if state.is_smoke() {
                    if let Some(path) = &state.smoke_receipt {
                        let _ = write_native_smoke_receipt(
                            path,
                            &NativeSmokeReceipt::failed(
                                "close-before-complete",
                                "native close arrived before bounded smoke completion",
                            ),
                        );
                    }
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
    let background = selected_theme.color("background").unwrap_or_default();
    let text_color = selected_theme.color("text").unwrap_or_default();
    let border = selected_theme.border;
    let shadow = selected_theme.raised_shadow;

    let body = column![
        text("Rats · experimental Iced native pilot").size(28),
        text(format!(
            "target={} · iced={} · backend={}",
            iced_showcase::TARGET_TRIPLE,
            iced_showcase::ICED_VERSION,
            iced_showcase::ICED_BACKEND
        )),
        theme_preview(&state.theme_fixture),
        chrome_preview(&state.chrome_fixture),
        workspace_preview(state),
    ]
    .spacing(selected_theme.gap)
    .padding(selected_theme.padding)
    .max_width(1100);

    container(scrollable(body))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(text_color),
            background: Some(Background::Color(background)),
            border,
            shadow,
            snap: false,
        })
        .into()
}

fn theme_preview(fixture: &IcedThemeFixture) -> Element<'_, Message> {
    let mut themes = Row::new().spacing(12);
    for theme in &fixture.themes {
        let background = theme.color("surface").unwrap_or_default();
        let text_color = theme.color("text").unwrap_or_default();
        let border = theme.border;
        let mut roles = Column::new()
            .push(text(format!("{} ({})", theme.name, theme.variant)).size(20))
            .spacing(4);
        for role in [
            "primary",
            "secondary",
            "success",
            "warning",
            "error",
            "text-muted",
        ] {
            let color = theme.color(role).unwrap_or_default();
            roles = roles.push(text(role).color(color));
        }
        roles = roles
            .push(text("focused").color(theme.interactions.focused))
            .push(text("disabled").color(theme.interactions.disabled));
        themes = themes.push(
            container(roles)
                .padding(theme.padding)
                .width(Length::FillPortion(1))
                .style(move |_| container::Style {
                    text_color: Some(text_color),
                    background: Some(Background::Color(background)),
                    border,
                    shadow: theme.raised_shadow,
                    snap: false,
                }),
        );
    }
    section("theme.tokens", themes.into())
}

fn chrome_preview(fixture: &IcedChromeFixture) -> Element<'_, Message> {
    let mut surfaces = Column::new().spacing(6);
    for surface in &fixture.surfaces {
        let mut items = Row::new().spacing(6).push(text(&surface.title));
        for item in &surface.items {
            let control =
                button(text(&item.label)).on_press_maybe(item.enabled.then_some(Message::NoOp));
            items = items.push(control);
        }
        surfaces = surfaces.push(items);
    }
    surfaces = surfaces.push(text(format!(
        "caller-slot={} · diagnostics={}",
        fixture.content_slot_id,
        fixture.diagnostics.len()
    )));
    section("chrome.shell", surfaces.into())
}

fn workspace_preview(state: &ShowcaseState) -> Element<'_, Message> {
    let mut cards = Row::new().spacing(12);
    for replay in &state.workspace_fixture {
        let focus = replay.state.get("focus_pane").map_or("-", String::as_str);
        let status = replay
            .state
            .get("workspace_status")
            .map_or("-", String::as_str);
        cards = cards.push(
            container(column![
                text(&replay.fixture_id).size(18),
                text(format!("focus={focus}")),
                text(format!("task-rollup={status}")),
                text(format!("effects={}", replay.effects.join(","))),
                text(format!("diagnostics={}", replay.diagnostics.join(","))),
                text(format!("semantic-blake3={}", replay.blake3)),
            ])
            .padding(8)
            .width(Length::FillPortion(1)),
        );
    }
    section(
        "workspace-shell replay",
        column![
            text(format!(
                "accepted-transitions={}",
                state.shell.model.accepted_transitions
            )),
            cards,
        ]
        .spacing(6)
        .into(),
    )
}

fn section<'a>(title: &'a str, content: Element<'a, Message>) -> Element<'a, Message> {
    container(column![text(title).size(22), content].spacing(6))
        .width(Length::Fill)
        .padding(8)
        .into()
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
