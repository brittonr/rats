//! Iced update/subscription shell over the one Workbench model.

use std::path::PathBuf;

use iced::window;
use iced::{Event, Subscription, Task};
use rats_workbench::message::EffectOutcome;
use rats_workbench::model::AppModel;

use crate::surface::{dispatch, normalize_key_event};

/// Target triple compiled into this shell.
pub const TARGET_TRIPLE: &str = env!("ICED_WORKBENCH_TARGET_TRIPLE");

/// Iced messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// One platform event.
    Event(Event),
    /// One rendered frame.
    Frame,
    /// Explicit no-op.
    Noop,
}

/// Authoritative shell state: the model and smoke bookkeeping only.
#[derive(Debug, Clone)]
pub struct WorkbenchIced {
    model: AppModel,
    receipt_path: Option<PathBuf>,
    receipt_written: bool,
    frames: u64,
}

impl WorkbenchIced {
    /// Builds the interactive state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            model: AppModel::new(),
            receipt_path: None,
            receipt_written: false,
            frames: 0,
        }
    }

    /// Builds a bounded smoke state that writes a receipt on the first frame.
    #[must_use]
    pub fn smoke(receipt_path: PathBuf) -> Self {
        Self {
            receipt_path: Some(receipt_path),
            ..Self::new()
        }
    }

    /// Returns the model.
    #[must_use]
    pub fn model(&self) -> &AppModel {
        &self.model
    }

    /// Returns the immutable projection.
    #[must_use]
    pub fn workbench_view(&self) -> rats_workbench::projection::WorkbenchView {
        self.model.view()
    }

    /// Returns the semantic view.
    pub fn view(&self) -> iced::Element<'_, Message> {
        crate::view::view(self.model())
    }

    /// Applies one message.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Event(Event::Keyboard(event)) => {
                if let Some(input) = normalize_key_event(&event) {
                    let transition = dispatch(&mut self.model, input);
                    for effect in transition.effects {
                        let transition = dispatch(
                            &mut self.model,
                            rats_workbench::message::SurfaceInput::EffectCompleted {
                                effect,
                                outcome: EffectOutcome::Ok,
                            },
                        );
                        debug_assert!(transition.accepted);
                    }
                }
                Task::none()
            }
            Message::Event(Event::Window(window::Event::Resized(size))) => {
                let columns = size.width.round().clamp(1.0, f32::from(u16::MAX)) as u16;
                let rows = size.height.round().clamp(1.0, f32::from(u16::MAX)) as u16;
                let _ = dispatch(
                    &mut self.model,
                    rats_workbench::message::SurfaceInput::Resize { columns, rows },
                );
                Task::none()
            }
            Message::Event(_) => Task::none(),
            Message::Frame => {
                self.frames = self.frames.saturating_add(1);
                if self.receipt_path.is_some() && !self.receipt_written {
                    self.write_receipt();
                    self.receipt_written = true;
                    return iced::exit();
                }
                Task::none()
            }
            Message::Noop => Task::none(),
        }
    }

    /// Iced event subscription.
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::event::listen().map(Message::Event),
            window::frames().map(|_| Message::Frame),
        ])
    }

    fn write_receipt(&self) {
        let Some(path) = &self.receipt_path else {
            return;
        };
        let receipt = crate::surface::surface_receipt();
        let reference = crate::surface::model_reference();
        let text = format!(
            "schema=rats-workbench-smoke-v1\nsurface=iced-workbench\ntarget={TARGET_TRIPLE}\nbackend={}\nframe_observed=true\nframes={}\nsteps={}\nreceipt_match={}\nviewport={}x{}\n--- receipt ---\n{}",
            backend_label(),
            self.frames,
            receipt.steps.len(),
            receipt.render() == reference.render(),
            self.model.viewport().columns,
            self.model.viewport().rows,
            receipt.render()
        );
        let _ = std::fs::write(path, text);
    }
}

impl Default for WorkbenchIced {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the window backend selected by the session environment.
#[must_use]
pub fn backend_label() -> &'static str {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        "tiny-skia+wayland+winit"
    } else if std::env::var_os("DISPLAY").is_some() {
        "tiny-skia+x11+winit"
    } else {
        "tiny-skia+unknown-window-system"
    }
}

/// Returns the Iced theme matching the model preset.
#[must_use]
pub fn theme_for(state: &WorkbenchIced) -> iced::Theme {
    match state.model().theme() {
        rats_workbench::model::ThemeId::Dark => iced::Theme::Dark,
        rats_workbench::model::ThemeId::Light => iced::Theme::Light,
    }
}

/// Runs the application.
///
/// # Errors
///
/// Returns the platform runtime error.
pub fn run(smoke_receipt: Option<PathBuf>) -> iced::Result {
    let state = smoke_receipt.map_or_else(WorkbenchIced::new, WorkbenchIced::smoke);
    iced::application(
        move || state.clone(),
        WorkbenchIced::update,
        WorkbenchIced::view,
    )
    .title("Rats Workbench")
    .subscription(WorkbenchIced::subscription)
    .theme(theme_for)
    .window_size((1000.0, 700.0))
    .run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_label_is_explicit() {
        assert!(backend_label().starts_with("tiny-skia+"));
    }

    #[test]
    fn theme_follows_the_model_preset() {
        let model = AppModel::new();
        let state = WorkbenchIced {
            model,
            receipt_path: None,
            receipt_written: false,
            frames: 0,
        };
        assert!(matches!(theme_for(&state), iced::Theme::Dark));
    }

    #[test]
    fn platform_events_reach_the_one_model() {
        let mut state = WorkbenchIced::new();
        assert_eq!(
            state.model().view().focus,
            rats_workbench::model::PanelFocus::Table
        );
        let tab = iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
            modified_key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers: iced::keyboard::Modifiers::default(),
            repeat: false,
            text: None,
        });
        let _ = state.update(Message::Event(tab));
        assert_eq!(
            state.model().view().focus,
            rats_workbench::model::PanelFocus::Tree
        );

        let resize = iced::Event::Window(iced::window::Event::Resized(iced::Size::new(80.0, 24.0)));
        let _ = state.update(Message::Event(resize));
        assert_eq!(state.model().viewport().columns, 80);
        assert_eq!(state.model().viewport().rows, 24);
    }
}
