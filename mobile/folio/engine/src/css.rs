//! The small part of publisher CSS a reflowing reader honours.
//!
//! Only properties that change meaning survive: emphasis, weight, monospace,
//! alignment, preformatted whitespace and hidden content. Sizes, colours, margins
//! and fonts are the reader's job.

use simplecss::{AttributeOperator, Declaration, PseudoClass, StyleSheet};

use crate::doc::Align;

/// One open element as the selector matcher sees it.
#[derive(Clone, Debug, Default)]
pub struct ElementInfo {
    pub name: String,
    pub id: String,
    pub class: String,
    pub epub_type: String,
}

/// Style deltas declared for one element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Declared {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub mono: Option<bool>,
    pub align: Option<Align>,
    pub pre: Option<bool>,
    pub hidden: bool,
}

impl Declared {
    fn apply(&mut self, declaration: &Declaration<'_>) {
        let value = declaration.value.trim().to_ascii_lowercase();
        let value = value.trim_end_matches("!important").trim();
        match declaration.name.to_ascii_lowercase().as_str() {
            "font-weight" => {
                self.bold = match value {
                    "bold" | "bolder" => Some(true),
                    "normal" | "lighter" => Some(false),
                    number => number.parse::<u16>().ok().map(|weight| weight >= 600),
                }
            }
            "font-style" => {
                self.italic = match value {
                    "italic" | "oblique" => Some(true),
                    "normal" => Some(false),
                    _ => self.italic,
                }
            }
            "font-family" if value.contains("monospace") => self.mono = Some(true),
            "text-align" => {
                self.align = match value {
                    "center" => Some(Align::Center),
                    "right" | "end" => Some(Align::End),
                    "left" | "start" => Some(Align::Start),
                    "justify" => Some(Align::Justify),
                    _ => self.align,
                }
            }
            "white-space" => {
                self.pre = match value {
                    "pre" | "pre-wrap" | "pre-line" | "break-spaces" => Some(true),
                    "normal" | "nowrap" => Some(false),
                    _ => self.pre,
                }
            }
            "display" if value == "none" => self.hidden = true,
            "visibility" if value == "hidden" || value == "collapse" => self.hidden = true,
            // Absolutely positioned boxes are margin decorations (print page numbers,
            // ornaments); in a reflowed column they would land mid-sentence.
            "position" if value == "absolute" || value == "fixed" => self.hidden = true,
            "font" => {
                if value.split_whitespace().any(|word| word == "italic" || word == "oblique") {
                    self.italic = Some(true);
                }
                if value.split_whitespace().any(|word| word == "bold") {
                    self.bold = Some(true);
                }
            }
            _ => {}
        }
    }
}

/// Publisher style sheets for one chapter.
pub struct Cascade<'a> {
    sheet: StyleSheet<'a>,
}

impl<'a> Cascade<'a> {
    pub fn new(sources: &'a [String]) -> Self {
        let mut sheet = StyleSheet::new();
        for source in sources {
            sheet.parse_more(source);
        }
        Self { sheet }
    }

    /// Declarations matching the last element of `stack`, in cascade order
    /// (rules by specificity, then the inline `style` attribute).
    pub fn declared(&self, stack: &[ElementInfo], inline_style: Option<&str>) -> Declared {
        let mut declared = Declared::default();
        if let Some(index) = stack.len().checked_sub(1) {
            let element = StackElement { stack, index };
            // `StyleSheet` keeps rules sorted by specificity, so later rules win.
            for rule in &self.sheet.rules {
                if rule.selector.matches(&element) {
                    for declaration in &rule.declarations {
                        declared.apply(declaration);
                    }
                }
            }
        }
        if let Some(style) = inline_style {
            for declaration in simplecss::DeclarationTokenizer::from(style) {
                declared.apply(&declaration);
            }
        }
        declared
    }
}

#[derive(Clone, Copy)]
struct StackElement<'s> {
    stack: &'s [ElementInfo],
    index: usize,
}

impl simplecss::Element for StackElement<'_> {
    fn parent_element(&self) -> Option<Self> {
        self.index.checked_sub(1).map(|index| Self { stack: self.stack, index })
    }

    // Sibling combinators are rare in book CSS and need a tree; they never match.
    fn prev_sibling_element(&self) -> Option<Self> {
        None
    }

    fn has_local_name(&self, name: &str) -> bool {
        self.stack[self.index].name.eq_ignore_ascii_case(name)
    }

    fn attribute_matches(&self, local_name: &str, operator: AttributeOperator<'_>) -> bool {
        let element = &self.stack[self.index];
        let value = match local_name {
            "class" => &element.class,
            "id" => &element.id,
            "type" | "epub:type" => &element.epub_type,
            _ => return false,
        };
        !value.is_empty() && operator.matches(value)
    }

    fn pseudo_class_matches(&self, class: PseudoClass<'_>) -> bool {
        matches!(class, PseudoClass::Link) && self.stack[self.index].name == "a"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(name: &str, class: &str) -> ElementInfo {
        ElementInfo { name: name.into(), class: class.into(), ..ElementInfo::default() }
    }

    #[test]
    fn class_descendant_and_inline_rules_cascade_in_order() {
        let sources = vec![
            ".italic { font-style: italic } \
             div.poem p { text-align: center } \
             p.noted { font-weight: 700 } \
             .pagenum { position: absolute; left: 92% } \
             span { font-style: normal }"
                .to_string(),
        ];
        let cascade = Cascade::new(&sources);

        let stack = [element("body", ""), element("div", "poem"), element("p", "noted")];
        let declared = cascade.declared(&stack, None);
        assert_eq!(declared.align, Some(Align::Center));
        assert_eq!(declared.bold, Some(true));

        // `.italic` has higher specificity than the `span` type selector.
        let stack = [element("p", ""), element("span", "italic")];
        assert_eq!(cascade.declared(&stack, None).italic, Some(true));

        let stack = [element("p", ""), element("span", "pagenum")];
        assert!(cascade.declared(&stack, None).hidden);

        // The inline style attribute wins over every sheet rule.
        let stack = [element("p", ""), element("span", "italic")];
        let declared = cascade.declared(&stack, Some("font-style: normal; white-space: pre"));
        assert_eq!(declared.italic, Some(false));
        assert_eq!(declared.pre, Some(true));
    }
}
