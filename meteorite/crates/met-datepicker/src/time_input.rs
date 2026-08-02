//! Validated time input component (`HH:MM`).

use dioxus::prelude::*;
use ratcore::validated_values::ClockTime;

#[derive(Props, Clone, PartialEq)]
pub struct TimeInputProps {
    /// Current valid 24-hour time.
    #[props(default)]
    pub time: ClockTime,
    /// Called when a complete valid time changes.
    #[props(default)]
    pub on_change: Option<EventHandler<ClockTime>>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn TimeInput(props: TimeInputProps) -> Element {
    let mut time = use_signal(|| props.time);

    use_effect({
        let current = props.time;
        move || time.set(current)
    });

    let emit = {
        let on_change = props.on_change;
        move |candidate: ClockTime| {
            if let Some(ref handler) = on_change {
                handler.call(candidate);
            }
        }
    };

    let class = format!("met-time-input {}", props.class);
    let current = *time.read();

    rsx! {
        div { class: "{class}",
            input {
                class: "met-time-input-field met-time-input-hours",
                r#type: "number",
                min: "0",
                max: "23",
                value: "{current.hour():02}",
                oninput: move |evt: FormEvent| {
                    if let Ok(hour) = evt.value().parse::<u8>() {
                        let previous = *time.read();
                        if let Ok(candidate) = ClockTime::new(hour, previous.minute()) {
                            time.set(candidate);
                            emit(candidate);
                        }
                    }
                },
            }
            span { class: "met-time-input-sep", ":" }
            input {
                class: "met-time-input-field met-time-input-minutes",
                r#type: "number",
                min: "0",
                max: "59",
                value: "{current.minute():02}",
                oninput: move |evt: FormEvent| {
                    if let Ok(minute) = evt.value().parse::<u8>() {
                        let previous = *time.read();
                        if let Ok(candidate) = ClockTime::new(previous.hour(), minute) {
                            time.set(candidate);
                            emit(candidate);
                        }
                    }
                },
            }
        }
    }
}
