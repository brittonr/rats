//! Minimal synchronous binding between a Dioxus signal and a pure command reducer.
//!
//! The binding intentionally does not define a framework-wide model trait. Each
//! feature supplies its own typed message, output, diagnostic, and update function.

use dioxus::prelude::ReadSignal;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::Signal;
use dioxus::prelude::WritableExt;
use dioxus::prelude::use_signal;

/// Result returned by a feature update function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandModelTransition<Model, Output, Diagnostic> {
    next_model: Option<Model>,
    output: Option<Output>,
    diagnostics: Vec<Diagnostic>,
}

impl<Model, Output, Diagnostic> CommandModelTransition<Model, Output, Diagnostic> {
    /// Accepts a command and commits `next_model` synchronously.
    pub fn accepted(next_model: Model, output: Option<Output>, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            next_model: Some(next_model),
            output,
            diagnostics,
        }
    }

    /// Rejects a command while preserving the current signal value.
    pub fn preserved(output: Option<Output>, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            next_model: None,
            output,
            diagnostics,
        }
    }

    /// Returns the model to commit, or `None` when state must be preserved.
    pub fn next_model(&self) -> Option<&Model> {
        self.next_model.as_ref()
    }

    /// Consumes the transition and returns the model to commit.
    pub fn into_next_model(self) -> Option<Model> {
        self.next_model
    }

    /// Returns the optional effect request.
    pub fn output(&self) -> Option<&Output> {
        self.output.as_ref()
    }

    /// Returns typed diagnostics from the feature update function.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

/// Observable result of one synchronous dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDispatchResult<Output, Diagnostic> {
    /// Whether the command committed a new model value.
    pub committed: bool,
    /// Optional renderer/application effect request.
    pub output: Option<Output>,
    /// Typed feature diagnostics returned by the update function.
    pub diagnostics: Vec<Diagnostic>,
}

/// Read/dispatch handle returned by [`use_command_model`].
pub struct CommandModelBinding<Model: 'static, Message, Output, Diagnostic> {
    state: Signal<Model>,
    update: fn(&Model, Message) -> CommandModelTransition<Model, Output, Diagnostic>,
}

impl<Model: 'static, Message, Output, Diagnostic> Copy for CommandModelBinding<Model, Message, Output, Diagnostic> {}

impl<Model: 'static, Message, Output, Diagnostic> Clone for CommandModelBinding<Model, Message, Output, Diagnostic> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Model: 'static, Message, Output, Diagnostic> CommandModelBinding<Model, Message, Output, Diagnostic> {
    /// Returns read-only reactive access to the authoritative model.
    pub fn state(self) -> ReadSignal<Model> {
        self.state.into()
    }

    /// Applies one typed command and commits accepted state before returning.
    ///
    /// Rejected transitions have no mutable signal access and therefore preserve
    /// the exact previous state while still returning outputs and diagnostics.
    pub fn dispatch(mut self, message: Message) -> CommandDispatchResult<Output, Diagnostic> {
        let transition = {
            let current = self.state.peek();
            (self.update)(&current, message)
        };
        let committed = transition.next_model.is_some();
        if let Some(next_model) = transition.next_model {
            self.state.set(next_model);
        }
        CommandDispatchResult {
            committed,
            output: transition.output,
            diagnostics: transition.diagnostics,
        }
    }
}

/// Binds one Dioxus signal to a feature-owned synchronous update function.
///
/// The explicit initializer runs once for each mounted hook instance. Effects
/// are deliberately not executed by this hook. Callers interpret the
/// returned output only after the accepted model has been committed.
#[must_use]
pub fn use_command_model<Model, Message, Output, Diagnostic>(
    initialize: impl FnOnce() -> Model + 'static,
    update: fn(&Model, Message) -> CommandModelTransition<Model, Output, Diagnostic>,
) -> CommandModelBinding<Model, Message, Output, Diagnostic>
where
    Model: 'static,
{
    let state = use_signal(initialize);
    CommandModelBinding { state, update }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::dioxus_core::Runtime;
    use dioxus::prelude::*;

    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestMessage {
        Increment,
        Reject,
        Reenter,
    }

    type TestBinding = CommandModelBinding<u32, TestMessage, &'static str, &'static str>;

    thread_local! {
        static CURRENT_BINDING: RefCell<Option<TestBinding>> = const { RefCell::new(None) };
        static CURRENT_RUNTIME: RefCell<Option<Rc<Runtime>>> = const { RefCell::new(None) };
        static CURRENT_SCOPE: RefCell<Option<ScopeId>> = const { RefCell::new(None) };
        static RENDERS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
        static UPDATE_CALLS: RefCell<usize> = const { RefCell::new(0) };
        static INITIALIZATIONS: RefCell<usize> = const { RefCell::new(0) };
        static CONTEXT_EVIDENCE: RefCell<Option<(bool, u32)>> = const { RefCell::new(None) };
    }

    fn update(model: &u32, message: TestMessage) -> CommandModelTransition<u32, &'static str, &'static str> {
        UPDATE_CALLS.with(|calls| {
            let next = calls.borrow().saturating_add(1);
            *calls.borrow_mut() = next;
        });
        match message {
            TestMessage::Increment => {
                CommandModelTransition::accepted(model.saturating_add(1), Some("incremented"), Vec::new())
            }
            TestMessage::Reject => CommandModelTransition::preserved(None, vec!["rejected"]),
            TestMessage::Reenter => {
                CURRENT_BINDING.with(|slot| {
                    let binding = slot.borrow().expect("binding rendered");
                    let _ = binding.dispatch(TestMessage::Increment);
                });
                CommandModelTransition::accepted(model.saturating_add(1), None, Vec::new())
            }
        }
    }

    fn context_component() -> Element {
        let binding = use_command_model(|| 7_u32, update);
        let absent_before_provision = try_consume_context::<TestBinding>().is_none();
        provide_context(binding);
        let explicit = consume_context::<TestBinding>();
        let value = *explicit.state().read();
        CONTEXT_EVIDENCE.with(|evidence| evidence.replace(Some((absent_before_provision, value))));
        rsx! { span { "context" } }
    }

    fn test_component() -> Element {
        let binding = use_command_model(
            || {
                INITIALIZATIONS.with(|count| {
                    let next = count.borrow().saturating_add(1);
                    *count.borrow_mut() = next;
                });
                0_u32
            },
            update,
        );
        let value = *binding.state().read();
        CURRENT_BINDING.with(|slot| slot.replace(Some(binding)));
        let runtime = Runtime::current();
        CURRENT_SCOPE.with(|slot| slot.replace(Some(runtime.current_scope_id())));
        CURRENT_RUNTIME.with(|slot| slot.replace(Some(runtime)));
        RENDERS.with(|renders| renders.borrow_mut().push(value));
        rsx! { span { "{value}" } }
    }

    #[test]
    fn context_is_absent_by_default_and_can_be_provided_explicitly() {
        CONTEXT_EVIDENCE.with(|evidence| evidence.replace(None));
        let mut dom = VirtualDom::new(context_component);

        dom.rebuild_in_place();

        assert_eq!(CONTEXT_EVIDENCE.with(|evidence| *evidence.borrow()), Some((true, 7)));
    }

    #[test]
    fn accepted_dispatch_commits_synchronously_and_schedules_rerender() {
        RENDERS.with(|renders| renders.borrow_mut().clear());
        UPDATE_CALLS.with(|calls| *calls.borrow_mut() = 0);
        INITIALIZATIONS.with(|count| *count.borrow_mut() = 0);
        let mut dom = VirtualDom::new(test_component);
        dom.rebuild_in_place();
        let binding = CURRENT_BINDING.with(|slot| slot.borrow().expect("binding rendered"));
        let runtime = CURRENT_RUNTIME.with(|slot| slot.borrow().as_ref().expect("runtime rendered").clone());
        let scope = CURRENT_SCOPE.with(|slot| slot.borrow().expect("scope rendered"));

        let result = runtime.in_scope(scope, || binding.dispatch(TestMessage::Increment));
        assert!(result.committed);
        assert_eq!(result.output, Some("incremented"));
        runtime.in_scope(scope, || assert_eq!(*binding.state().peek(), 1));
        assert_eq!(UPDATE_CALLS.with(|calls| *calls.borrow()), 1);

        let second = runtime.in_scope(scope, || binding.dispatch(TestMessage::Increment));
        assert!(second.committed);
        runtime.in_scope(scope, || assert_eq!(*binding.state().peek(), 2));
        assert_eq!(UPDATE_CALLS.with(|calls| *calls.borrow()), 2);

        let _ = dom.render_immediate_to_vec();
        assert_eq!(RENDERS.with(|renders| renders.borrow().clone()), vec![0, 2]);
        assert_eq!(INITIALIZATIONS.with(|count| *count.borrow()), 1);
    }

    #[test]
    fn reentrant_dispatch_is_explicitly_unsupported() {
        use std::panic::AssertUnwindSafe;
        use std::panic::catch_unwind;

        let mut dom = VirtualDom::new(test_component);
        dom.rebuild_in_place();
        let binding = CURRENT_BINDING.with(|slot| slot.borrow().expect("binding rendered"));
        let runtime = CURRENT_RUNTIME.with(|slot| slot.borrow().as_ref().expect("runtime rendered").clone());
        let scope = CURRENT_SCOPE.with(|slot| slot.borrow().expect("scope rendered"));

        let panic =
            catch_unwind(AssertUnwindSafe(|| runtime.in_scope(scope, || binding.dispatch(TestMessage::Reenter))));

        assert!(panic.is_err());
        runtime.in_scope(scope, || assert_eq!(*binding.state().peek(), 0));
    }

    #[test]
    fn rejected_dispatch_returns_diagnostics_without_writing_signal() {
        UPDATE_CALLS.with(|calls| *calls.borrow_mut() = 0);
        INITIALIZATIONS.with(|count| *count.borrow_mut() = 0);
        RENDERS.with(|renders| renders.borrow_mut().clear());
        let mut dom = VirtualDom::new(test_component);
        dom.rebuild_in_place();
        let binding = CURRENT_BINDING.with(|slot| slot.borrow().expect("binding rendered"));
        let runtime = CURRENT_RUNTIME.with(|slot| slot.borrow().as_ref().expect("runtime rendered").clone());
        let scope = CURRENT_SCOPE.with(|slot| slot.borrow().expect("scope rendered"));
        let before = runtime.in_scope(scope, || *binding.state().peek());

        let result = runtime.in_scope(scope, || binding.dispatch(TestMessage::Reject));

        assert!(!result.committed);
        assert_eq!(result.diagnostics, vec!["rejected"]);
        assert_eq!(UPDATE_CALLS.with(|calls| *calls.borrow()), 1);
        runtime.in_scope(scope, || assert_eq!(*binding.state().peek(), before));
        let _ = dom.render_immediate_to_vec();
        assert_eq!(RENDERS.with(|renders| renders.borrow().clone()), vec![0]);
    }

    struct ModelWithoutConvenienceBounds(u32);

    fn no_bounds_update(
        model: &ModelWithoutConvenienceBounds,
        (): (),
    ) -> CommandModelTransition<ModelWithoutConvenienceBounds, (), ()> {
        CommandModelTransition::accepted(ModelWithoutConvenienceBounds(model.0 + 1), None, vec![])
    }

    fn no_bounds_component() -> Element {
        let _binding = use_command_model(|| ModelWithoutConvenienceBounds(0), no_bounds_update);
        rsx! { span { "no bounds" } }
    }

    #[test]
    fn hook_api_does_not_require_default_clone_or_partial_eq() {
        let _component = no_bounds_component as fn() -> Element;
    }
}
