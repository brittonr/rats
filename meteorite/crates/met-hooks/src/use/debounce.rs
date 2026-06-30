use dioxus::prelude::*;

/// Returns a debounced signal.
///
/// `set` updates the pending value. The signal only propagates once
/// `flush` is called (typically on a timer from the caller's side).
pub fn signal<T: Clone + PartialEq + 'static>(initial: T) -> Handle<T> {
    let value = use_signal(|| initial.clone());
    let pending = use_signal(|| initial);

    Handle { value, pending }
}

/// Handle returned by the debounced signal hook.
#[derive(Clone, Copy)]
pub struct Handle<T: 'static> {
    pub value: Signal<T>,
    pending: Signal<T>,
}

impl<T: Clone + PartialEq + 'static> Handle<T> {
    /// Stage a new value without immediately propagating it.
    pub fn set(&mut self, new_val: T) {
        self.pending.set(new_val);
    }

    /// Propagate the pending value to the output signal.
    pub fn flush(&mut self) {
        let pending = self.pending.read().clone();
        let should_update = {
            let current = self.value.read();
            should_flush(&*current, &pending)
        };
        if should_update {
            self.value.set(pending);
        }
    }
}

fn should_flush<T: PartialEq>(current: &T, pending: &T) -> bool {
    current != pending
}

#[cfg(test)]
mod tests {
    #[test]
    fn should_flush_changed_value() {
        assert!(super::should_flush(&"old", &"new"));
    }

    #[test]
    fn should_not_flush_unchanged_value() {
        assert!(!super::should_flush(&"same", &"same"));
    }
}
