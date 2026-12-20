//! Headless Markdown / rich-text viewer primitive (`TextView::Root`, `Content`, `CodeBlock`)
//! with a pure-Rust XSS-safe block parser and zero `document::eval`.

use dioxus_core::prelude::*;

/// Parsed structural block produced by [`parse_markdown_blocks`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextBlock {
    /// Heading level (`1..=3`) and text.
    Heading {
        /// Heading level (1, 2, or 3).
        level: u8,
        /// Heading text content.
        text: String,
    },
    /// Paragraph text.
    Paragraph(String),
    /// Blockquote text.
    Quote(String),
    /// Unordered list items.
    List(Vec<String>),
    /// Fenced code block with optional language tag.
    Code {
        /// Optional language identifier (e.g., `"rust"`).
        language: String,
        /// Raw code body.
        code: String,
    },
}

/// Parses a subset of Markdown into safe [`TextBlock`] nodes without HTML injection.
pub fn parse_markdown_blocks(source: &str) -> Vec<TextBlock> {
    let mut blocks = Vec::new();
    let mut lines = source.lines().peekable();

    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("```") {
            let language = rest.trim().to_string();
            let mut code_lines = Vec::new();
            for next in lines.by_ref() {
                if next.trim().starts_with("```") {
                    break;
                }
                code_lines.push(next);
            }
            blocks.push(TextBlock::Code {
                language,
                code: code_lines.join("\n"),
            });
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            blocks.push(TextBlock::Heading {
                level: 3,
                text: rest.trim().to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(TextBlock::Heading {
                level: 2,
                text: rest.trim().to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            blocks.push(TextBlock::Heading {
                level: 1,
                text: rest.trim().to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(TextBlock::Quote(rest.trim().to_string()));
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let mut items = vec![trimmed[2..].trim().to_string()];
            while let Some(next) = lines.peek() {
                let nt = next.trim();
                if nt.starts_with("- ") || nt.starts_with("* ") {
                    items.push(nt[2..].trim().to_string());
                    lines.next();
                } else {
                    break;
                }
            }
            blocks.push(TextBlock::List(items));
        } else {
            let mut para_lines = vec![trimmed.to_string()];
            while let Some(next) = lines.peek() {
                let nt = next.trim();
                if nt.is_empty()
                    || nt.starts_with("```")
                    || nt.starts_with("### ")
                    || nt.starts_with("## ")
                    || nt.starts_with("# ")
                    || nt.starts_with("> ")
                    || nt.starts_with("- ")
                    || nt.starts_with("* ")
                {
                    break;
                }
                para_lines.push(nt.to_string());
                lines.next();
            }
            blocks.push(TextBlock::Paragraph(para_lines.join(" ")));
        }
    }

    blocks
}

#[derive(Clone, Copy)]
struct TextViewContext {
    source: ReadSignal<String>,
    on_copy_code: Callback<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Markdown or plain-text source string.
    pub source: ReadSignal<String>,

    /// Optional callback invoked when a code block's Copy button is clicked.
    #[props(default)]
    pub on_copy_code: Callback<String>,

    /// Additional HTML attributes applied to the root `<article>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom children; if omitted, renders [`Content`] automatically.
    #[props(default)]
    pub children: Element,
}

/// Root Markdown / rich-text viewer (`<article>`).
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::TextView;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         TextView::Root {
///             source: "# Release Notes\n\n- Zero document::eval\n\n```rust\nlet fast = true;\n```".to_string(),
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    use_context_provider(|| TextViewContext {
        source: props.source,
        on_copy_code: props.on_copy_code,
    });
    let has_custom = props.children != VNode::empty();

    rsx! {
        article {
            "data-text-view-root": "",
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                Content {}
            }
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes applied to the rendered blocks container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Renders parsed Markdown [`TextBlock`] nodes from the parent [`Root`].
#[component]
pub fn Content(props: ContentProps) -> Element {
    let ctx: TextViewContext = use_context();
    let blocks = parse_markdown_blocks(&(ctx.source)());

    rsx! {
        div {
            "data-text-view-content": "",
            ..props.attributes,
            for (idx, block) in blocks.into_iter().enumerate() {
                match block {
                    TextBlock::Heading { level: 1, text } => rsx! {
                        h1 { key: "b-{idx}", "data-text-view-block": "h1", "{text}" }
                    },
                    TextBlock::Heading { level: 2, text } => rsx! {
                        h2 { key: "b-{idx}", "data-text-view-block": "h2", "{text}" }
                    },
                    TextBlock::Heading { text, .. } => rsx! {
                        h3 { key: "b-{idx}", "data-text-view-block": "h3", "{text}" }
                    },
                    TextBlock::Paragraph(text) => rsx! {
                        p { key: "b-{idx}", "data-text-view-block": "p", "{text}" }
                    },
                    TextBlock::Quote(text) => rsx! {
                        blockquote { key: "b-{idx}", "data-text-view-block": "quote", "{text}" }
                    },
                    TextBlock::List(items) => rsx! {
                        ul { key: "b-{idx}", "data-text-view-block": "list",
                            for (ii, item) in items.into_iter().enumerate() {
                                li { key: "li-{idx}-{ii}", "{item}" }
                            }
                        }
                    },
                    TextBlock::Code { language, code } => rsx! {
                        CodeBlock { key: "b-{idx}", language, code }
                    },
                }
            }
        }
    }
}

/// Props for [`CodeBlock`].
#[derive(Props, Clone, PartialEq)]
pub struct CodeBlockProps {
    /// Language label (e.g., `"rust"`).
    #[props(default)]
    pub language: String,

    /// Raw code string.
    pub code: String,

    /// Additional HTML attributes applied to the code block container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Fenced code block surface with language label and copy action.
#[component]
pub fn CodeBlock(props: CodeBlockProps) -> Element {
    let ctx = try_use_context::<TextViewContext>();
    let code_for_copy = props.code.clone();
    let lang = if props.language.is_empty() {
        "text".to_string()
    } else {
        props.language.clone()
    };

    let mut copied = use_signal(|| false);
    let mut last_code = use_signal(|| props.code.clone());
    if *last_code.peek() != props.code {
        last_code.set(props.code.clone());
        copied.set(false);
    }
    let is_copied = copied();
    let copy_label = if is_copied { "Copied" } else { "Copy" };
    let copy_aria = if is_copied {
        "Code copied"
    } else {
        "Copy code"
    };

    rsx! {
        div {
            "data-text-view-code-block": "",
            "data-language": "{lang}",
            ..props.attributes,
            div { "data-text-view-code-header": "",
                span { "data-text-view-lang": "", "{lang}" }
                button {
                    r#type: "button",
                    aria_label: "{copy_aria}",
                    "data-text-view-copy": "",
                    "data-copied": is_copied.then_some(""),
                    onclick: move |_| {
                        if let Some(c) = ctx {
                            c.on_copy_code.call(code_for_copy.clone());
                        }
                        copied.set(true);
                    },
                    "{copy_label}"
                }
            }
            pre {
                code { "{props.code}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_markdown_blocks, TextBlock};

    #[test]
    fn markdown_parser_extracts_headings_lists_quotes_and_code() {
        let md = "# Title\n\nIntro\n\n> Note\n\n- A\n- B\n\n```rust\nfn main() {}\n```";
        let blocks = parse_markdown_blocks(md);
        assert_eq!(blocks.len(), 5);
        assert!(matches!(blocks[0], TextBlock::Heading { level: 1, .. }));
        assert!(matches!(blocks[1], TextBlock::Paragraph(_)));
        assert!(matches!(blocks[2], TextBlock::Quote(_)));
        assert!(matches!(blocks[3], TextBlock::List(ref l) if l.len() == 2));
        assert!(matches!(blocks[4], TextBlock::Code { ref language, .. } if language == "rust"));
    }
}
