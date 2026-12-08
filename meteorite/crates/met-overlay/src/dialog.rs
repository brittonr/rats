//! Themed dialog wrapping `dioxus_primitives::dialog`.
//!
//! The primitive publishes `role="dialog"`, `aria-modal="true"`, and the
//! title/description references. It also installs a focus trap whose keydown
//! listener sits on the dialog content, so it only works while focus is
//! already inside, and its Escape listener is one document listener per open
//! content: two simultaneously open dialogs both close on one Escape. The
//! Meteorite wrapper adds the missing modal guarantees itself instead of
//! editing the dependency:
//!
//! - one document-level capture listener scoped to the instance stack, which
//!   handles Tab/Shift+Tab over every focusable descendant (wrapping in both
//!   directions) and redirects focus back inside when it has escaped;
//! - Escape stops propagation before the primitive's document listener, so
//!   only the top open instance closes and sibling instances stay open;
//! - the element focused at open time is recorded and focused again on close;
//! - reopening the same instance replaces its stack entry instead of stacking
//!   a second trap.
//!
//! Focus management requires controlled `open` (`Some(..)`); an uncontrolled
//! dialog with only `default_open` keeps the primitive's own behavior and is
//! outside this wrapper's focus contract.

use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use dioxus::prelude::*;
pub use dioxus_primitives::dialog::DialogContent;
pub use dioxus_primitives::dialog::DialogDescription;
pub use dioxus_primitives::dialog::DialogTitle;

static NEXT_DIALOG_INSTANCE: AtomicUsize = AtomicUsize::new(0);

#[derive(Props, Clone, PartialEq)]
pub struct DialogProps {
    /// Controlled open state
    pub open: ReadSignal<Option<bool>>,
    /// Default open state
    #[props(default)]
    pub default_open: bool,
    /// Called when open state changes
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Whether to trap focus (default true)
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub is_modal: ReadSignal<bool>,
    /// Stable overlay root id. A scoped instance id is generated when omitted.
    #[props(default)]
    pub id: Option<String>,
    #[props(default)]
    pub class: String,
    pub children: Element,
}

#[component]
pub fn Dialog(props: DialogProps) -> Element {
    let instance = use_hook(|| dialog_instance_id(NEXT_DIALOG_INSTANCE.fetch_add(1, Ordering::Relaxed)));
    let dialog_id = props.id.clone().unwrap_or_else(|| instance.clone());
    // `open: signal()` (a plain bool) is the documented primitive call shape,
    // but its props conversion creates a fresh signal per render, which the
    // primitive's control memo never observes. Mirror the incoming value into
    // one stable signal so controlled dialogs actually open and close.
    let mut controlled = use_signal(|| props.open.cloned());
    let incoming = props.open.cloned();
    use_effect(use_reactive((&incoming,), move |(incoming,)| {
        if controlled.peek().clone() != incoming {
            controlled.set(incoming);
        }
    }));

    #[cfg(target_arch = "wasm32")]
    {
        let open = controlled.cloned().unwrap_or(props.default_open);
        let instance = dialog_id.clone();
        let on_open_change = props.on_open_change;
        use_effect(use_reactive((&open,), move |(open,)| {
            manage_dialog_focus(&instance, open, on_open_change);
        }));
    }

    rsx! {
        dioxus_primitives::dialog::DialogRoot {
            id: Some(dialog_id),
            class: "met-dialog {props.class}",
            open: controlled,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            is_modal: props.is_modal,
            {props.children}
        }
    }
}

/// An always-enabled dismiss control for a Meteorite [`Dialog`].
///
/// It closes through the primitive context, so a controlled caller receives
/// `on_open_change(false)` on the same path as Escape and the backdrop. The
/// rendered button never carries `disabled` or `aria-disabled`.
#[derive(Props, Clone, PartialEq)]
pub struct DialogDismissProps {
    /// Accessible name of the dismiss control.
    #[props(default = "Close dialog".to_string())]
    pub label: String,
    /// Optional stable test id for mounted evidence.
    #[props(default)]
    pub testid: Option<&'static str>,
    #[props(default)]
    pub class: String,
    /// Called before the dialog is asked to close.
    #[props(default)]
    pub on_dismiss: EventHandler<()>,
    pub children: Element,
}

#[component]
pub fn DialogDismiss(props: DialogDismissProps) -> Element {
    let context = use_context::<dioxus_primitives::dialog::DialogCtx>();
    rsx! {
        button {
            r#type: "button",
            class: "met-dialog-dismiss {props.class}",
            "data-testid": props.testid.unwrap_or_default(),
            aria_label: props.label.clone(),
            onclick: move |_| {
                props.on_dismiss.call(());
                context.set_open(false);
            },
            {props.children}
        }
    }
}

fn dialog_instance_id(raw: usize) -> String {
    format!("met-dialog-instance-{raw}")
}

#[cfg(target_arch = "wasm32")]
fn manage_dialog_focus(instance: &str, open: bool, on_open_change: Callback<bool>) {
    if open {
        let script = dialog_open_eval(instance);
        spawn(async move {
            let mut eval = dioxus::document::eval(&script);
            while let Ok(message) = eval.recv::<String>().await {
                match message.as_str() {
                    "escape" => {
                        on_open_change.call(false);
                        break;
                    }
                    "missing" => break,
                    _ => {}
                }
            }
        });
    } else {
        let _ = dioxus::document::eval(&dialog_close_eval(instance));
    }
}

/// Registers one open dialog instance on the shared document-level runtime.
///
/// The active element is captured synchronously, before the awaited DOM probe,
/// so the invoker (not the dialog's first control) becomes the return target.
#[cfg(any(target_arch = "wasm32", test))]
fn dialog_open_eval(instance: &str) -> String {
    dialog_script(DIALOG_OPEN_SCRIPT, instance)
}

/// Removes the instance from the runtime, releases its listener entry, and
/// returns focus to the element that was active when it opened.
#[cfg(any(target_arch = "wasm32", test))]
fn dialog_close_eval(instance: &str) -> String {
    dialog_script(DIALOG_CLOSE_SCRIPT, instance)
}

#[cfg(any(target_arch = "wasm32", test))]
fn dialog_script(template: &str, instance: &str) -> String {
    template.replace("__MET_DIALOG_INSTANCE__", instance)
}

const DIALOG_OPEN_SCRIPT: &str = r#"(async () => {
  const id = "__MET_DIALOG_INSTANCE__";
  const invoker = document.activeElement;
  window.__metDialogRuntime = window.__metDialogRuntime || (() => {
    const stack = [];
    const focusables = (container) => Array.from(container.querySelectorAll("a[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex='-1'])"))
      .filter((element) => element.tabIndex >= 0 && !element.disabled && element.getClientRects().length > 0);
    const focusFirst = (entry) => {
      const items = focusables(entry.content);
      const target = items[0] || entry.content;
      if (target === entry.content && !entry.content.hasAttribute("tabindex")) {
        entry.content.setAttribute("tabindex", "-1");
      }
      target.focus();
    };
    const top = () => stack[stack.length - 1];
    const onKeyDown = (event) => {
      const entry = top();
      if (!entry) return;
      const inside = entry.content.contains(event.target);
      if (event.key === "Tab") {
        event.preventDefault();
        event.stopPropagation();
        if (!inside) { focusFirst(entry); return; }
        const items = focusables(entry.content);
        if (!items.length) { focusFirst(entry); return; }
        const index = items.indexOf(document.activeElement);
        const next = event.shiftKey
          ? (index <= 0 ? items.length - 1 : index - 1)
          : (index === -1 || index === items.length - 1 ? 0 : index + 1);
        items[next].focus();
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        entry.notify("escape");
      }
    };
    document.addEventListener("keydown", onKeyDown, true);
    return { stack, focusables, focusFirst, top };
  })();
  const runtime = window.__metDialogRuntime;
  const find = async () => {
    for (let attempt = 0; attempt < 240; attempt += 1) {
      const root = document.getElementById(id);
      const content = root && root.querySelector('[role="dialog"][aria-modal="true"]');
      if (content) return { root: root, content: content };
      await new Promise((resolve) => requestAnimationFrame(resolve));
    }
    return null;
  };
  find().then((found) => {
    if (!found) { dioxus.send("missing"); return; }
    for (let index = runtime.stack.length - 1; index >= 0; index -= 1) {
      if (runtime.stack[index].id === id) runtime.stack.splice(index, 1);
    }
    const entry = {
      id: id,
      root: found.root,
      content: found.content,
      restore: invoker,
      notify: (message) => dioxus.send(message),
    };
    runtime.stack.push(entry);
    runtime.focusFirst(entry);
    dioxus.send("ready");
  });
  await dioxus.recv();
})()"#;

const DIALOG_CLOSE_SCRIPT: &str = r#"(() => {
  const id = "__MET_DIALOG_INSTANCE__";
  const runtime = window.__metDialogRuntime;
  if (!runtime) return;
  for (let index = runtime.stack.length - 1; index >= 0; index -= 1) {
    const entry = runtime.stack[index];
    if (entry.id !== id) continue;
    runtime.stack.splice(index, 1);
    if (typeof entry.notify === "function") {
      try { entry.notify("closed"); } catch (error) {}
    }
    if (entry.restore && entry.restore.isConnected && typeof entry.restore.focus === "function") {
      entry.restore.focus();
    }
    return;
  }
})()"#;

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::AttributeValue;
    use dioxus::core::ElementId;
    use dioxus::core::Mutation;
    use dioxus::core::Mutations;
    use dioxus::core::Template;
    use dioxus::core::TemplateAttribute;
    use dioxus::core::TemplateNode;
    use dioxus::core::WriteMutations;

    fn opened_dialog() -> Element {
        rsx! {
            Dialog {
                default_open: true,
                DialogContent {
                    DialogTitle { "Confirm action" }
                    DialogDescription { "This action cannot be undone." }
                    button { "Cancel" }
                    button { "Confirm" }
                }
            }
        }
    }

    fn two_dialogs() -> Element {
        rsx! {
            Dialog {
                id: "met-dialog-first",
                default_open: true,
                DialogContent {
                    DialogTitle { "First dialog" }
                    DialogDescription { "First description." }
                    button { "First cancel" }
                }
            }
            Dialog {
                id: "met-dialog-second",
                default_open: true,
                DialogContent {
                    DialogTitle { "Second dialog" }
                    DialogDescription { "Second description." }
                    button { "Second cancel" }
                }
            }
        }
    }

    fn custom_class_dialog() -> Element {
        rsx! {
            Dialog {
                id: "custom-dialog-root",
                class: "consumer-overlay",
                default_open: true,
                DialogContent { DialogTitle { "Custom class dialog" } }
            }
        }
    }

    fn dismissable_dialog() -> Element {
        rsx! {
            Dialog {
                default_open: true,
                DialogContent {
                    DialogTitle { "Delete record" }
                    DialogDescription { "Deletion cannot be undone." }
                    button { "Delete" }
                    DialogDismiss {
                        label: "Dismiss delete dialog",
                        testid: "delete-dismiss",
                        "x"
                    }
                }
            }
        }
    }

    #[derive(Default)]
    struct Recording {
        mutations: Mutations,
        loads: Vec<(Template, usize, ElementId)>,
        assigns: Vec<(Vec<u8>, ElementId, Template, usize)>,
        current: Option<(Template, usize)>,
    }

    impl WriteMutations for Recording {
        fn append_children(&mut self, id: ElementId, m: usize) {
            self.mutations.append_children(id, m);
        }

        fn assign_node_id(&mut self, path: &'static [u8], id: ElementId) {
            if let Some((template, root)) = self.current {
                self.assigns.push((path.to_vec(), id, template, root));
            }
            self.mutations.assign_node_id(path, id);
        }

        fn create_placeholder(&mut self, id: ElementId) {
            self.mutations.create_placeholder(id);
        }

        fn create_text_node(&mut self, value: &str, id: ElementId) {
            self.mutations.create_text_node(value, id);
        }

        fn load_template(&mut self, template: Template, index: usize, id: ElementId) {
            self.current = Some((template, index));
            self.loads.push((template, index, id));
            self.mutations.load_template(template, index, id);
        }

        fn replace_node_with(&mut self, id: ElementId, m: usize) {
            self.mutations.replace_node_with(id, m);
        }

        fn replace_placeholder_with_nodes(&mut self, path: &'static [u8], m: usize) {
            self.mutations.replace_placeholder_with_nodes(path, m);
        }

        fn insert_nodes_after(&mut self, id: ElementId, m: usize) {
            self.mutations.insert_nodes_after(id, m);
        }

        fn insert_nodes_before(&mut self, id: ElementId, m: usize) {
            self.mutations.insert_nodes_before(id, m);
        }

        fn set_attribute(
            &mut self,
            name: &'static str,
            ns: Option<&'static str>,
            value: &AttributeValue,
            id: ElementId,
        ) {
            self.mutations.set_attribute(name, ns, value, id);
        }

        fn set_node_text(&mut self, value: &str, id: ElementId) {
            self.mutations.set_node_text(value, id);
        }

        fn create_event_listener(&mut self, name: &'static str, id: ElementId) {
            self.mutations.create_event_listener(name, id);
        }

        fn remove_event_listener(&mut self, name: &'static str, id: ElementId) {
            self.mutations.remove_event_listener(name, id);
        }

        fn remove_node(&mut self, id: ElementId) {
            self.mutations.remove_node(id);
        }

        fn push_root(&mut self, id: ElementId) {
            self.mutations.push_root(id);
        }
    }

    fn rendered(fixture: fn() -> Element) -> Recording {
        let mut dom = VirtualDom::new(fixture);
        let mut recording = Recording::default();
        dom.rebuild(&mut recording);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut context);
            dom.render_immediate(&mut recording);
        }
        recording
    }

    fn element_with_attribute(
        edits: &[Mutation],
        name: &str,
        text: &str,
    ) -> Option<ElementId> {
        edits.iter().find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: attribute,
                value: AttributeValue::Text(value),
                id,
                ..
            } if *attribute == name && value == text => Some(*id),
            _ => None,
        })
    }

    fn attribute_text<'a>(
        edits: &'a [Mutation],
        target: ElementId,
        name: &str,
    ) -> Option<&'a str> {
        edits.iter().find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: attribute,
                value: AttributeValue::Text(value),
                id,
                ..
            } if *attribute == name && *id == target => Some(value.as_str()),
            _ => None,
        })
    }

    fn element_with_attribute_present(edits: &[Mutation], name: &str) -> Option<ElementId> {
        edits.iter().find_map(|edit| match edit {
            Mutation::SetAttribute {
                name: attribute,
                id,
                ..
            } if *attribute == name => Some(*id),
            _ => None,
        })
    }

    fn elements_with_attribute_present(edits: &[Mutation], name: &str) -> Vec<ElementId> {
        edits
            .iter()
            .filter_map(|edit| match edit {
                Mutation::SetAttribute {
                    name: attribute,
                    id,
                    ..
                } if *attribute == name => Some(*id),
                _ => None,
            })
            .collect()
    }

    fn element_node<'a>(recording: &'a Recording, id: ElementId) -> Option<&'a TemplateNode> {
        if let Some((template, root, _)) = recording
            .loads
            .iter()
            .find(|(_, _, element)| *element == id)
        {
            return template.roots.get(*root);
        }
        let (path, _, template, root) = recording
            .assigns
            .iter()
            .find(|(_, element, _, _)| *element == id)?;
        let mut node = template.roots.get(*root)?;
        for index in path {
            let TemplateNode::Element { children, .. } = node else {
                return None;
            };
            node = children.get(*index as usize)?;
        }
        Some(node)
    }

    fn static_attribute<'a>(node: &'a TemplateNode, name: &str) -> Option<&'a str> {
        let TemplateNode::Element { attrs, .. } = node else {
            return None;
        };
        attrs.iter().find_map(|attribute| match attribute {
            TemplateAttribute::Static {
                name: attribute,
                value,
                ..
            } if *attribute == name => Some(*value),
            _ => None,
        })
    }

    fn template_texts(recording: &Recording) -> Vec<&'static str> {
        fn collect(node: &TemplateNode, texts: &mut Vec<&'static str>) {
            match node {
                TemplateNode::Element { children, .. } => {
                    for child in children.iter() {
                        collect(child, texts);
                    }
                }
                TemplateNode::Text { text } => texts.push(text),
                TemplateNode::Dynamic { .. } => {}
            }
        }
        let mut texts = Vec::new();
        for (template, _, _) in &recording.loads {
            for root in template.roots.iter() {
                collect(root, &mut texts);
            }
        }
        texts
    }

    #[test]
    fn the_rendered_content_is_a_named_modal_dialog_with_resolvable_references() {
        let recording = rendered(opened_dialog);
        let edits = &recording.mutations.edits;
        let content =
            element_with_attribute_present(edits, "aria-labelledby").expect("dialog content");
        let node = element_node(&recording, content).expect("content template node");
        assert_eq!(
            static_attribute(node, "role"),
            Some("dialog"),
            "the rendered content must carry role=dialog, not only the attribute name"
        );
        assert_eq!(
            static_attribute(node, "aria-modal"),
            Some("true"),
            "the wrapper must render a modal dialog, not only carry the attribute name"
        );
        let label = attribute_text(edits, content, "aria-labelledby").expect("labelledby");
        let description = attribute_text(edits, content, "aria-describedby").expect("describedby");
        assert_ne!(label, description);
        let label_element =
            element_with_attribute(edits, "id", label).expect("the title id must resolve");
        let description_element = element_with_attribute(edits, "id", description)
            .expect("the description id must resolve");
        assert_ne!(label_element, content);
        assert_ne!(description_element, content);
        let texts = template_texts(&recording);
        assert!(
            texts.contains(&"Confirm action"),
            "the accessible name must render visible title text"
        );
        assert!(
            texts.contains(&"This action cannot be undone."),
            "the accessible description must render visible description text"
        );
    }

    #[test]
    fn sibling_instances_publish_distinct_roots_and_label_references() {
        let recording = rendered(two_dialogs);
        let edits = &recording.mutations.edits;
        let first_overlay =
            element_with_attribute(edits, "id", "met-dialog-first").expect("first root id");
        let second_overlay =
            element_with_attribute(edits, "id", "met-dialog-second").expect("second root id");
        assert_ne!(first_overlay, second_overlay);

        let contents = elements_with_attribute_present(edits, "aria-labelledby");
        assert_eq!(contents.len(), 2, "both open instances must publish content");
        assert_ne!(contents[0], contents[1]);
        for content in &contents {
            let node = element_node(&recording, *content).expect("content template node");
            assert_eq!(static_attribute(node, "role"), Some("dialog"));
            assert_eq!(static_attribute(node, "aria-modal"), Some("true"));
        }
        let first_label = attribute_text(edits, contents[0], "aria-labelledby").unwrap();
        let second_label = attribute_text(edits, contents[1], "aria-labelledby").unwrap();
        assert_ne!(first_label, second_label);
        assert!(element_with_attribute(edits, "id", first_label).is_some());
        assert!(element_with_attribute(edits, "id", second_label).is_some());

        let first_instance = dialog_instance_id(1);
        let second_instance = dialog_instance_id(2);
        assert_ne!(first_instance, second_instance);
        assert_ne!(
            dialog_open_eval(&first_instance),
            dialog_open_eval(&second_instance)
        );
    }

    #[test]
    fn the_overlay_keeps_the_custom_class_and_scoped_root_id() {
        let recording = rendered(custom_class_dialog);
        let edits = &recording.mutations.edits;
        let overlay = element_with_attribute(edits, "id", "custom-dialog-root").expect("root id");
        assert_eq!(
            attribute_text(edits, overlay, "class"),
            Some("met-dialog consumer-overlay")
        );
        assert!(
            !format!("{edits:?}").contains("met-dialog-instance-"),
            "an explicit root id must replace the generated instance id"
        );
    }

    #[test]
    fn the_dismiss_control_is_an_enabled_named_button() {
        let recording = rendered(dismissable_dialog);
        let edits = &recording.mutations.edits;
        let dismiss = element_with_attribute(edits, "aria-label", "Dismiss delete dialog")
            .expect("dismiss control name");
        let node = element_node(&recording, dismiss).expect("dismiss template node");
        assert_eq!(static_attribute(node, "type"), Some("button"));
        assert_eq!(attribute_text(edits, dismiss, "disabled"), None);
        assert_eq!(attribute_text(edits, dismiss, "aria-disabled"), None);
        let class = attribute_text(edits, dismiss, "class").expect("dismiss class");
        assert!(class.contains("met-dialog-dismiss"), "{class}");
        assert_eq!(
            attribute_text(edits, dismiss, "data-testid"),
            Some("delete-dismiss")
        );
    }

    #[test]
    fn the_wrapper_scope_traps_tab_escape_and_focus_return_per_instance() {
        let instance = dialog_instance_id(4);
        let open = dialog_open_eval(&instance);
        let close = dialog_close_eval(&instance);

        for fact in [
            "const id = \"met-dialog-instance-4\";",
            "const invoker = document.activeElement;",
            "window.__metDialogRuntime = window.__metDialogRuntime ||",
            "const runtime = window.__metDialogRuntime;",
            "document.addEventListener(\"keydown\", onKeyDown, true);",
            "if (!inside) { focusFirst(entry); return; }",
            "event.key === \"Tab\"",
            "event.shiftKey",
            "items.length - 1",
            "index === items.length - 1 ? 0 : index + 1",
            "items[next].focus();",
            "event.key === \"Escape\"",
            "entry.notify(\"escape\")",
            "runtime.stack.splice(index, 1);",
            "runtime.stack.push(entry);",
            "runtime.focusFirst(entry);",
            "restore: invoker",
        ] {
            assert!(open.contains(fact), "open script misses {fact}: {open}");
        }
        assert_eq!(
            open.matches("event.stopPropagation();").count(),
            2,
            "Tab and Escape must both stop before the primitive document listener"
        );
        assert!(
            open.find("runtime.stack.splice(index, 1);")
                < open.find("runtime.stack.push(entry);"),
            "reopening must replace the stack entry instead of stacking a second trap"
        );

        for fact in [
            "runtime.stack.splice(index, 1);",
            "entry.notify(\"closed\")",
            "entry.restore.isConnected",
            "entry.restore.focus();",
        ] {
            assert!(close.contains(fact), "close script misses {fact}: {close}");
        }
        assert!(
            !close.contains(&dialog_instance_id(5)),
            "a close must never touch a sibling instance"
        );
    }
}
