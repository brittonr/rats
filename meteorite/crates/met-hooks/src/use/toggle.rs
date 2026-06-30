use dioxus::prelude::*;

/// A boolean signal with a toggle callback.
pub fn signal(initial: bool) -> (Signal<bool>, impl Fn()) {
    let value = use_signal(|| initial);
    let toggle = move || {
        let is_enabled = *value.read();
        // Writing through a clone avoids &mut borrow on the closure.
        let mut writable = value;
        writable.set(next_value(is_enabled));
    };
    (value, toggle)
}

fn next_value(is_enabled: bool) -> bool {
    !is_enabled
}

#[cfg(test)]
mod tests {
    #[test]
    fn next_value_turns_true_off() {
        assert!(!super::next_value(true));
    }

    #[test]
    fn next_value_turns_false_on() {
        assert!(super::next_value(false));
    }
}
