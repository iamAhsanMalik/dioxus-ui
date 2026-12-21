//! Headless code editor primitive (`Editor::Root`, `Toolbar`, `Body`, `Gutter`, `Input`,
//! `Status`) with line numbers, collapsible fold markers, Tab indentation, and zero
//! `document::eval`.

use std::collections::BTreeSet;

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Counts the number of display lines in `text` (minimum `1`).
pub fn count_lines(text: &str) -> usize {
    text.bytes().filter(|&b| b == b'\n').count() + 1
}

/// Computes `(line, col)` (1-based) for the end of `text`.
pub fn end_line_col(text: &str) -> (usize, usize) {
    let lines = count_lines(text);
    let col = text
        .rsplit('\n')
        .next()
        .map(|l| l.chars().count())
        .unwrap_or(0)
        + 1;
    (lines, col)
}

#[derive(Clone, Copy)]
struct EditorContext {
    value: Memo<String>,
    set_value: Callback<String>,
    language: ReadSignal<String>,
    read_only: ReadSignal<bool>,
    folded: Signal<BTreeSet<usize>>,
    active_line: Signal<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled code text value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,

    /// Initial code text when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Callback invoked whenever the code text changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Language identifier shown in [`Status`] and `data-language`.
    #[props(default = "rust".to_string())]
    pub language: ReadSignal<String>,

    /// When `true`, editing is disabled.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Accessible label for the editor workspace.
    #[props(default = "Code editor".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Editor subcomponents (`Toolbar`, `Body`, `Gutter`, `Input`, `Status`).
    pub children: Element,
}

/// Root code editor container managing code state, active line, and fold toggles.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Editor;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Editor::Root {
///             default_value: String::from("fn main() {\n    println!(\"hello\");\n}"),
///             language: "rust".to_string(),
///             Editor::Body {
///                 Editor::Gutter {}
///                 Editor::Input {}
///             }
///             Editor::Status {}
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) = use_controlled(
        props.value,
        props.default_value.clone(),
        props.on_value_change,
    );
    let folded = use_signal(BTreeSet::<usize>::new);
    let active_line = use_signal(|| 1usize);

    use_context_provider(|| EditorContext {
        value,
        set_value,
        language: props.language,
        read_only: props.read_only,
        folded,
        active_line,
    });

    rsx! {
        div {
            role: "region",
            aria_label: "{props.aria_label}",
            "data-editor-root": "",
            "data-language": "{(props.language)()}",
            "data-readonly": data_flag((props.read_only)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Toolbar`].
#[derive(Props, Clone, PartialEq)]
pub struct ToolbarProps {
    /// Additional HTML attributes applied to the toolbar.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Toolbar buttons and file title.
    pub children: Element,
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn move_toolbar_focus(direction: isize) {
    use wasm_bindgen::JsCast;
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(active) = doc.active_element() else {
        return;
    };
    let Ok(Some(toolbar)) = active.closest("[data-editor-toolbar]") else {
        return;
    };
    let Ok(nodes) =
        toolbar.query_selector_all("button:not([disabled]), [tabindex]:not([tabindex=\"-1\"])")
    else {
        return;
    };
    let mut items = Vec::new();
    for i in 0..nodes.length() {
        if let Some(el) = nodes
            .get(i)
            .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
        {
            items.push(el);
        }
    }
    if items.is_empty() {
        return;
    }
    let current = items
        .iter()
        .position(|el| el.is_same_node(Some(&active)))
        .unwrap_or(0);
    let next = (current as isize + direction).rem_euclid(items.len() as isize) as usize;
    let _ = items[next].focus();
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn move_toolbar_focus(_direction: isize) {}

/// Optional header toolbar above [`Body`].
#[component]
pub fn Toolbar(props: ToolbarProps) -> Element {
    rsx! {
        div {
            role: "toolbar",
            aria_label: "Editor toolbar",
            "data-editor-toolbar": "",
            onkeydown: move |evt| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => {
                        evt.prevent_default();
                        move_toolbar_focus(1);
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        evt.prevent_default();
                        move_toolbar_focus(-1);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Body`].
#[derive(Props, Clone, PartialEq)]
pub struct BodyProps {
    /// Additional HTML attributes applied to the editor body.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Typically [`Gutter`] and [`Input`].
    pub children: Element,
}

/// Flex row container pairing [`Gutter`] beside [`Input`].
#[component]
pub fn Body(props: BodyProps) -> Element {
    rsx! {
        div {
            "data-editor-body": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Gutter`].
#[derive(Props, Clone, PartialEq)]
pub struct GutterProps {
    /// Additional HTML attributes applied to the gutter column.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Line-number gutter with fold toggles on lines ending with `{`.
#[component]
pub fn Gutter(props: GutterProps) -> Element {
    let mut ctx: EditorContext = use_context();
    let code = (ctx.value)();
    let lines: Vec<String> = if code.is_empty() {
        vec![String::new()]
    } else {
        code.split('\n').map(str::to_string).collect()
    };
    let active = (ctx.active_line)();
    let folded_set = (ctx.folded)();

    rsx! {
        div {
            "data-editor-gutter": "",
            ..props.attributes,
            for (idx, line) in lines.iter().enumerate() {
                {
                    let ln = idx + 1;
                    let foldable = line.trim_end().ends_with('{');
                    let is_folded = folded_set.contains(&ln);
                    let is_active = active == ln;
                    rsx! {
                        div {
                            key: "ln-{ln}",
                            "data-editor-line-number": "{ln}",
                            "data-active": data_flag(is_active),
                            "data-folded": data_flag(is_folded),
                            span { "{ln}" }
                            if foldable {
                                button {
                                    r#type: "button",
                                    aria_label: format!("Toggle fold line {ln}"),
                                    aria_expanded: if is_folded { "false" } else { "true" },
                                    "data-editor-fold": "{ln}",
                                    onclick: move |_| {
                                        ctx.folded.with_mut(|set| {
                                            if !set.remove(&ln) {
                                                set.insert(ln);
                                            }
                                        });
                                    },
                                    if is_folded { "▸" } else { "▾" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Accessible label for the code `<textarea>`.
    #[props(default = "Code input".to_string())]
    pub aria_label: String,

    /// Number of spaces inserted on `Tab`. Defaults to `4`.
    #[props(default = 4)]
    pub tab_size: usize,

    /// Additional HTML attributes applied to `<textarea>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Editable monospace `<textarea>` synced with [`Root`].
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx: EditorContext = use_context();
    let read_only = (ctx.read_only)();
    let code = (ctx.value)();
    let tab_size = props.tab_size.max(1);
    let tab_spaces = " ".repeat(tab_size);

    rsx! {
        textarea {
            value: "{code}",
            readonly: read_only,
            spellcheck: "false",
            aria_label: "{props.aria_label}",
            "data-editor-input": "",
            oninput: move |evt| {
                let next = evt.value();
                let (ln, _) = end_line_col(&next);
                ctx.active_line.set(ln);
                ctx.set_value.call(next);
            },
            onkeydown: move |evt| {
                if read_only || evt.key() != Key::Named(NamedKey::Tab) {
                    return;
                }
                evt.prevent_default();
                let mut next = (ctx.value)();
                if evt.modifiers().shift() {
                    let line_start = next.rfind('\n').map(|i| i + 1).unwrap_or(0);
                    let leading = next[line_start..]
                        .bytes()
                        .take(tab_size)
                        .take_while(|&b| b == b' ')
                        .count();
                    if leading > 0 {
                        next.drain(line_start..line_start + leading);
                    }
                } else {
                    next.push_str(&tab_spaces);
                }
                let (ln, _) = end_line_col(&next);
                ctx.active_line.set(ln);
                ctx.set_value.call(next);
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Status`].
#[derive(Props, Clone, PartialEq)]
pub struct StatusProps {
    /// Additional HTML attributes applied to the status bar.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Footer status bar showing language, line/column, word/character count, and active fold count.
#[component]
pub fn Status(props: StatusProps) -> Element {
    let ctx: EditorContext = use_context();
    let code = (ctx.value)();
    let (lines, col) = end_line_col(&code);
    let chars = code.chars().count();
    let words = code.split_whitespace().count();
    let lang = (ctx.language)();
    let folded_count = (ctx.folded)().len();

    rsx! {
        div {
            "data-editor-status": "",
            "data-lines": "{lines}",
            "data-words": "{words}",
            "data-chars": "{chars}",
            "data-folded-count": "{folded_count}",
            ..props.attributes,
            span { "{lang}" }
            span { "Ln {lines}, Col {col}" }
            span { "{words} words, {chars} chars" }
            if folded_count > 0 {
                span { "{folded_count} folded" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{count_lines, end_line_col};

    #[test]
    fn line_and_column_counters_handle_empty_and_multiline() {
        assert_eq!(count_lines(""), 1);
        assert_eq!(count_lines("a\nb\nc"), 3);
        assert_eq!(end_line_col("fn main() {\n    let x = 1;"), (2, 15));
    }
}
