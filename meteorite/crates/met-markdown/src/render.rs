//! Markdown Dioxus component — renders parsed blocks as themed HTML.

use dioxus::prelude::*;

use crate::parse::Block;
use crate::parse::Inline;
use crate::parse::parse_markdown;

#[derive(Props, Clone, PartialEq)]
pub struct MarkdownProps {
    /// Raw markdown string to render.
    pub content: String,
    /// Extra CSS class on the root element.
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Markdown(props: MarkdownProps) -> Element {
    // `content` is a plain prop, not a signal: `use_memo` alone would parse the first value
    // and never again, so the prop is made a reactive dependency.
    let blocks = use_memo(use_reactive((&props.content,), |(content,)| parse_markdown(&content)));

    let class = format!("met-markdown {}", props.class);

    rsx! {
        div { class: "{class}",
            for block in blocks.read().iter() {
                { render_block(block) }
            }
        }
    }
}

fn render_block(block: &Block) -> Element {
    match block {
        Block::Heading { level, inlines } => {
            let tag_class = format!("met-md-h{}", level);
            rsx! {
                div { class: "{tag_class}",
                    for inline in inlines.iter() {
                        { render_inline(inline) }
                    }
                }
            }
        }
        Block::Paragraph { inlines } => {
            rsx! {
                p { class: "met-md-p",
                    for inline in inlines.iter() {
                        { render_inline(inline) }
                    }
                }
            }
        }
        Block::CodeBlock { language, code } => {
            let lang_class = language.as_ref().map(|l| format!("language-{l}")).unwrap_or_default();
            let code = code.clone();
            rsx! {
                pre { class: "met-md-pre",
                    code { class: "{lang_class}", "{code}" }
                }
            }
        }
        Block::Blockquote { blocks } => {
            rsx! {
                blockquote { class: "met-md-blockquote",
                    for b in blocks.iter() {
                        { render_block(b) }
                    }
                }
            }
        }
        Block::UnorderedList { items } => {
            rsx! {
                ul { class: "met-md-ul",
                    for item in items.iter() {
                        li {
                            for inline in item.iter() {
                                { render_inline(inline) }
                            }
                        }
                    }
                }
            }
        }
        Block::OrderedList { start, items } => {
            rsx! {
                ol { class: "met-md-ol", start: "{start}",
                    for item in items.iter() {
                        li {
                            for inline in item.iter() {
                                { render_inline(inline) }
                            }
                        }
                    }
                }
            }
        }
        Block::HorizontalRule => {
            rsx! {
                hr { class: "met-md-hr" }
            }
        }
    }
}

fn render_inline(inline: &Inline) -> Element {
    match inline {
        Inline::Text(t) => {
            let t = t.clone();
            rsx! { span { "{t}" } }
        }
        Inline::Bold(children) => {
            rsx! {
                strong {
                    for child in children.iter() {
                        { render_inline(child) }
                    }
                }
            }
        }
        Inline::Italic(children) => {
            rsx! {
                em {
                    for child in children.iter() {
                        { render_inline(child) }
                    }
                }
            }
        }
        Inline::BoldItalic(children) => {
            rsx! {
                strong {
                    em {
                        for child in children.iter() {
                            { render_inline(child) }
                        }
                    }
                }
            }
        }
        Inline::Code(code) => {
            let code = code.clone();
            rsx! { code { class: "met-md-code", "{code}" } }
        }
        Inline::Link { text, url } => {
            let text = text.clone();
            let url = url.clone();
            rsx! {
                a { class: "met-md-link", href: "{url}", target: "_blank", rel: "noopener", "{text}" }
            }
        }
        Inline::Image { alt, url } => {
            let alt = alt.clone();
            let url = url.clone();
            rsx! {
                img { class: "met-md-img", src: "{url}", alt: "{alt}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static CONTENT: std::cell::RefCell<Option<Signal<String>>> = const { std::cell::RefCell::new(None) };
    }

    fn harness() -> Element {
        let content = use_signal(|| "first".to_string());
        CONTENT.with(|slot| *slot.borrow_mut() = Some(content));
        rsx! { Markdown { content: content() } }
    }

    #[test]
    fn a_changed_content_prop_is_rendered() {
        let mut dom = VirtualDom::new(harness);
        dom.rebuild_in_place();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }
        let mut content = CONTENT.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || content.set("second".to_string()));
        let mut edits = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }

        assert!(edits.contains("second"), "the old markdown stayed on screen: {edits}");
    }
}
