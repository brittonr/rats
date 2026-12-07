//! One authoritative showcase model and the messages that change it.

/// One authoritative model for the showcase's interactive sections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AppModel {
    pub(crate) runtime_pointer: u32,
    pub(crate) runtime_keyboard: u32,
    pub(crate) runtime_tab: String,
    pub(crate) runtime_dialog_open: bool,
    pub(crate) runtime_rejected: u32,
    pub(crate) runtime_command: String,
    pub(crate) button_clicks: u32,
    pub(crate) chrome_intent: String,
    pub(crate) text_input: String,
    pub(crate) name: String,
    pub(crate) email: String,
    pub(crate) reduced_motion: bool,
    pub(crate) viewport_width: u32,
    pub(crate) viewport_height: u32,
}

impl Default for AppModel {
    fn default() -> Self {
        Self {
            runtime_pointer: 0,
            runtime_keyboard: 0,
            runtime_tab: "overview".to_string(),
            runtime_dialog_open: false,
            runtime_rejected: 0,
            runtime_command: "none".to_string(),
            button_clicks: 0,
            chrome_intent: "none".to_string(),
            text_input: "Hello".to_string(),
            name: String::new(),
            email: "bad-email".to_string(),
            reduced_motion: false,
            viewport_width: 0,
            viewport_height: 0,
        }
    }
}

/// One message per showcase interaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AppMessage {
    PointerPressed,
    EnterPressed,
    TabSelected(String),
    DialogOpened(bool),
    RejectedAction,
    CatalogActionInvoked(String),
    CatalogInputStale(String),
    ButtonClicked,
    ChromeIntent(String),
    TextInputChanged(String),
    NameChanged(String),
    EmailChanged(String),
    ReducedMotion(bool),
    ViewportChanged { width: u32, height: u32 },
}

impl AppModel {
    /// Applies one message. Only its own section changes.
    pub(crate) fn apply(&mut self, message: AppMessage) {
        match message {
            AppMessage::PointerPressed => {
                self.runtime_pointer = self.runtime_pointer.saturating_add(1);
            }
            AppMessage::EnterPressed => {
                self.runtime_keyboard = self.runtime_keyboard.saturating_add(1);
            }
            AppMessage::TabSelected(tab) => self.runtime_tab = tab,
            AppMessage::DialogOpened(open) => self.runtime_dialog_open = open,
            AppMessage::RejectedAction => {
                self.runtime_rejected = self.runtime_rejected.saturating_add(1);
            }
            AppMessage::CatalogActionInvoked(action) => {
                self.runtime_keyboard = self.runtime_keyboard.saturating_add(1);
                self.runtime_command = action;
            }
            AppMessage::CatalogInputStale(reason) => {
                self.runtime_rejected = self.runtime_rejected.saturating_add(1);
                self.runtime_command = format!("stale:{reason}");
            }
            AppMessage::ButtonClicked => {
                self.button_clicks = self.button_clicks.saturating_add(1);
            }
            AppMessage::ChromeIntent(intent) => self.chrome_intent = intent,
            AppMessage::TextInputChanged(value) => self.text_input = value,
            AppMessage::NameChanged(value) => self.name = value,
            AppMessage::EmailChanged(value) => self.email = value,
            AppMessage::ReducedMotion(reduced) => self.reduced_motion = reduced,
            AppMessage::ViewportChanged { width, height } => {
                self.viewport_width = width;
                self.viewport_height = height;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_showcase_model_starts_from_the_dom_contract_values() {
        let model = AppModel::default();

        assert_eq!(model.runtime_pointer, 0);
        assert_eq!(model.runtime_keyboard, 0);
        assert_eq!(model.runtime_tab, "overview");
        assert!(!model.runtime_dialog_open);
        assert_eq!(model.runtime_rejected, 0);
        assert_eq!(model.runtime_command, "none");
        assert_eq!(model.button_clicks, 0);
        assert_eq!(model.chrome_intent, "none");
        assert_eq!(model.text_input, "Hello");
        assert_eq!(model.name, "");
        assert_eq!(model.email, "bad-email");
        assert!(!model.reduced_motion);
        assert_eq!((model.viewport_width, model.viewport_height), (0, 0));
    }

    #[test]
    fn each_message_changes_only_its_own_section() {
        let mut model = AppModel::default();

        model.apply(AppMessage::PointerPressed);
        model.apply(AppMessage::PointerPressed);
        model.apply(AppMessage::EnterPressed);
        assert_eq!(model.runtime_pointer, 2);
        assert_eq!(model.runtime_keyboard, 1);
        assert_eq!(model.button_clicks, 0);

        model.apply(AppMessage::TabSelected("details".to_string()));
        model.apply(AppMessage::DialogOpened(true));
        assert_eq!(model.runtime_tab, "details");
        assert!(model.runtime_dialog_open);

        model.apply(AppMessage::ButtonClicked);
        model.apply(AppMessage::CatalogActionInvoked("workspace.save".to_string()));
        model.apply(AppMessage::CatalogInputStale("old generation".to_string()));
        model.apply(AppMessage::ChromeIntent("toolbar.open".to_string()));
        model.apply(AppMessage::TextInputChanged("typed".to_string()));
        model.apply(AppMessage::NameChanged("Ada".to_string()));
        model.apply(AppMessage::EmailChanged("ada@example.org".to_string()));
        model.apply(AppMessage::ReducedMotion(true));
        model.apply(AppMessage::ViewportChanged {
            width: 800,
            height: 600,
        });
        assert_eq!(model.button_clicks, 1);
        assert_eq!(model.runtime_keyboard, 2);
        assert_eq!(model.runtime_rejected, 1);
        assert_eq!(model.runtime_command, "stale:old generation");
        assert_eq!(model.chrome_intent, "toolbar.open");
        assert_eq!(model.text_input, "typed");
        assert_eq!(model.name, "Ada");
        assert_eq!(model.email, "ada@example.org");
        assert!(model.reduced_motion);
        assert_eq!((model.viewport_width, model.viewport_height), (800, 600));
        assert_eq!(model.runtime_pointer, 2, "another section changed");
        assert_eq!(model.runtime_tab, "details", "another section changed");
    }
}
