//! Headless, zero-dependency Markdown parser and renderer primitive (`Markdown::Root`,
//! `parse_markdown_blocks`, `extract_toc`, `parse_inline_spans`) with GitHub-style callouts,
//! task lists, fenced code blocks, auto-slugified heading anchors, and safe URL sanitization.

use dioxus_core::prelude::*;

/// Semantic kind for GitHub-style Markdown callouts (`> [!NOTE]`, `> [!TIP]`, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownCalloutKind {
    /// Informational note.
    Note,
    /// Helpful tip.
    Tip,
    /// Warning callout.
    Warning,
    /// High-severity caution callout.
    Caution,
}

impl MarkdownCalloutKind {
    /// Stable lowercase identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Warning => "warning",
            Self::Caution => "caution",
        }
    }

    /// Display heading label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "Note",
            Self::Tip => "Tip",
            Self::Warning => "Warning",
            Self::Caution => "Caution",
        }
    }
}

/// Block-level AST node produced by [`parse_markdown_blocks`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    /// Heading (`h1`..`h6`) with auto-slugified anchor `id`.
    Heading {
        /// Heading level (`1..=6`).
        level: u8,
        /// Slugified HTML id for anchor links / TOC.
        id: String,
        /// Raw heading text.
        text: String,
    },
    /// Standard text paragraph.
    Paragraph(String),
    /// Fenced code block (` ```lang `).
    CodeBlock {
        /// Optional language tag (e.g. `"rust"`).
        lang: Option<String>,
        /// Verbatim code content.
        code: String,
    },
    /// Standard blockquote.
    Blockquote(String),
    /// GitHub-style semantic callout.
    Callout {
        /// Callout severity/intent.
        kind: MarkdownCalloutKind,
        /// Callout body text.
        body: String,
    },
    /// Unordered bullet list.
    UnorderedList(Vec<String>),
    /// Ordered numbered list.
    OrderedList(Vec<String>),
    /// Interactive-looking task list (`- [x]` / `- [ ]`).
    TaskList(Vec<(bool, String)>),
    /// Horizontal divider (`---`).
    HorizontalRule,
}

/// Table-of-contents entry extracted from Markdown headings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocItem {
    /// Heading level (`1..=6`).
    pub level: u8,
    /// Slugified anchor id.
    pub id: String,
    /// Heading display text.
    pub text: String,
}

/// Inline span token produced by [`parse_inline_spans`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    /// Plain text.
    Text(String),
    /// Bold text (`**...**`).
    Strong(String),
    /// Italic text (`*...*`).
    Emphasis(String),
    /// Strikethrough text (`~~...~~`).
    Strikethrough(String),
    /// Inline code (`` `...` ``).
    Code(String),
    /// Safe image (`![alt](src)`).
    Image {
        /// Alternative text.
        alt: String,
        /// Sanitized image URL.
        src: String,
    },
    /// Safe hyperlink (`[label](href)`).
    Link {
        /// Link label text.
        label: String,
        /// Sanitized href (`https://`, `http://`, `/`, `#`, or `mailto:`).
        href: String,
    },
}

/// Convert heading text into a lowercase URL-safe anchor slug.
pub fn slugify_heading(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Sanitize a Markdown link or image URL (blocks `javascript:`, `data:`, `vbscript:`, and protocol-relative `//`).
pub fn is_safe_markdown_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.chars().any(|c| c.is_control())
        || trimmed.starts_with("//")
        || trimmed.starts_with("/\\")
    {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with("https://")
        || lower.starts_with("http://")
        || trimmed.starts_with('/')
        || trimmed.starts_with('#')
        || lower.starts_with("mailto:")
}

fn is_external_markdown_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

/// Parse Markdown source into a sequence of typed [`MarkdownBlock`]s.
pub fn parse_markdown_blocks(input: &str) -> Vec<MarkdownBlock> {
    let lines: Vec<&str> = input.lines().collect();
    let mut blocks = Vec::new();
    let mut seen_slugs: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut heading_count: usize = 0;
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang = rest.trim();
            let lang_opt = if lang.is_empty() {
                None
            } else {
                Some(lang.to_string())
            };
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1; // skip closing ```
            }
            blocks.push(MarkdownBlock::CodeBlock {
                lang: lang_opt,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Horizontal rule
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(MarkdownBlock::HorizontalRule);
            i += 1;
            continue;
        }

        // Headings (# .. ######)
        if trimmed.starts_with('#') {
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&hashes) {
                if let Some(rest) = trimmed.get(hashes..).and_then(|r| r.strip_prefix(' ')) {
                    let text = rest.trim().to_string();
                    heading_count += 1;
                    let raw_slug = slugify_heading(&text);
                    let base = if raw_slug.is_empty() {
                        format!("section-{heading_count}")
                    } else {
                        raw_slug
                    };
                    let count = seen_slugs.entry(base.clone()).or_insert(0);
                    *count += 1;
                    let id = if *count == 1 {
                        base
                    } else {
                        format!("{base}-{count}")
                    };
                    blocks.push(MarkdownBlock::Heading {
                        level: hashes as u8,
                        id,
                        text,
                    });
                    i += 1;
                    continue;
                }
            }
        }

        // Blockquote or GitHub Callout
        if trimmed.starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(after) = t.strip_prefix('>') {
                    quote_lines.push(after.trim());
                    i += 1;
                } else {
                    break;
                }
            }
            if let Some(first) = quote_lines.first().copied() {
                let kind = match first {
                    "[!NOTE]" => Some(MarkdownCalloutKind::Note),
                    "[!TIP]" => Some(MarkdownCalloutKind::Tip),
                    "[!WARNING]" => Some(MarkdownCalloutKind::Warning),
                    "[!CAUTION]" => Some(MarkdownCalloutKind::Caution),
                    _ => None,
                };
                if let Some(k) = kind {
                    let body = quote_lines[1..].join(" ").trim().to_string();
                    blocks.push(MarkdownBlock::Callout { kind: k, body });
                } else {
                    blocks.push(MarkdownBlock::Blockquote(quote_lines.join(" ")));
                }
            }
            continue;
        }

        // Task list (- [ ] / - [x])
        if trimmed.starts_with("- [ ] ")
            || trimmed.starts_with("- [x] ")
            || trimmed.starts_with("- [X] ")
        {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix("- [ ] ") {
                    items.push((false, rest.trim().to_string()));
                    i += 1;
                } else if let Some(rest) = t
                    .strip_prefix("- [x] ")
                    .or_else(|| t.strip_prefix("- [X] "))
                {
                    items.push((true, rest.trim().to_string()));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(MarkdownBlock::TaskList(items));
            continue;
        }

        // Unordered list
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
                    items.push(rest.trim().to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(MarkdownBlock::UnorderedList(items));
            continue;
        }

        // Ordered list (e.g. "1. Item")
        if let Some((num_part, rest)) = trimmed.split_once(". ") {
            if !num_part.is_empty() && num_part.chars().all(|c| c.is_ascii_digit()) {
                let mut items = vec![rest.trim().to_string()];
                i += 1;
                while i < lines.len() {
                    let t = lines[i].trim();
                    if let Some((n, r)) = t.split_once(". ") {
                        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
                            items.push(r.trim().to_string());
                            i += 1;
                            continue;
                        }
                    }
                    break;
                }
                blocks.push(MarkdownBlock::OrderedList(items));
                continue;
            }
        }

        // Paragraph (collect consecutive non-empty plain lines)
        let mut para = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim();
            if t.is_empty()
                || t.starts_with("```")
                || t.starts_with('#')
                || t.starts_with('>')
                || t.starts_with("- ")
                || t.starts_with("* ")
                || t == "---"
                || t == "***"
                || t == "___"
            {
                break;
            }
            para.push(t);
            i += 1;
        }
        if !para.is_empty() {
            blocks.push(MarkdownBlock::Paragraph(para.join(" ")));
        }
    }

    blocks
}

/// Extract a flat Table of Contents from parsed Markdown headings.
pub fn extract_toc(input: &str) -> Vec<TocItem> {
    parse_markdown_blocks(input)
        .into_iter()
        .filter_map(|b| match b {
            MarkdownBlock::Heading { level, id, text } => Some(TocItem { level, id, text }),
            _ => None,
        })
        .collect()
}

/// Parse inline Markdown spans (`**bold**`, `*italic*`, `~~strike~~`, `` `code` ``, `![alt](src)`, `[label](url)`).
pub fn parse_inline_spans(input: &str) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut rest = input;
    let mut plain = String::new();

    let flush_plain = |buf: &mut String, out: &mut Vec<InlineSpan>| {
        if !buf.is_empty() {
            out.push(InlineSpan::Text(std::mem::take(buf)));
        }
    };

    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('`') {
            if let Some(end) = after.find('`') {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::Code(after[..end].to_string()));
                rest = &after[end + 1..];
                continue;
            }
        }
        if let Some(after) = rest.strip_prefix("~~") {
            if let Some(end) = after.find("~~") {
                if end > 0 {
                    flush_plain(&mut plain, &mut spans);
                    spans.push(InlineSpan::Strikethrough(after[..end].to_string()));
                    rest = &after[end + 2..];
                    continue;
                }
            }
        }
        if let Some(after) = rest.strip_prefix("**") {
            if let Some(end) = after.find("**") {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::Strong(after[..end].to_string()));
                rest = &after[end + 2..];
                continue;
            }
        }
        if let Some(after) = rest.strip_prefix('*') {
            if let Some(end) = after.find('*') {
                if end > 0 {
                    flush_plain(&mut plain, &mut spans);
                    spans.push(InlineSpan::Emphasis(after[..end].to_string()));
                    rest = &after[end + 1..];
                    continue;
                }
            }
        }
        if let Some(after) = rest.strip_prefix("![") {
            if let Some(mid) = after.find("](") {
                let alt = &after[..mid];
                let after_mid = &after[mid + 2..];
                if let Some(end) = after_mid.find(')') {
                    let src = &after_mid[..end];
                    if is_safe_markdown_url(src) {
                        flush_plain(&mut plain, &mut spans);
                        spans.push(InlineSpan::Image {
                            alt: alt.to_string(),
                            src: src.to_string(),
                        });
                        rest = &after_mid[end + 1..];
                        continue;
                    }
                }
            }
        }
        if let Some(after) = rest.strip_prefix('[') {
            if let Some(mid) = after.find("](") {
                let label = &after[..mid];
                let after_mid = &after[mid + 2..];
                if let Some(end) = after_mid.find(')') {
                    let href = &after_mid[..end];
                    if is_safe_markdown_url(href) {
                        flush_plain(&mut plain, &mut spans);
                        spans.push(InlineSpan::Link {
                            label: label.to_string(),
                            href: href.to_string(),
                        });
                        rest = &after_mid[end + 1..];
                        continue;
                    }
                }
            }
        }

        let mut chars = rest.chars();
        if let Some(ch) = chars.next() {
            plain.push(ch);
            rest = chars.as_str();
        }
    }

    flush_plain(&mut plain, &mut spans);
    spans
}

fn copy_code_to_clipboard(text: &str) {
    let script = format!(
        "if (navigator && navigator.clipboard && navigator.clipboard.writeText) {{ navigator.clipboard.writeText({text:?}).catch(function(){{}}); }}"
    );
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        if let Ok(func) = js_sys::Function::new_no_args(&script).call0(&wasm_bindgen::JsValue::NULL)
        {
            let _ = func;
        }
    }
    #[cfg(all(
        not(all(target_arch = "wasm32", target_os = "unknown")),
        any(feature = "desktop", feature = "mobile")
    ))]
    {
        let _ = dioxus_document::eval(&script);
    }
    #[cfg(all(
        not(all(target_arch = "wasm32", target_os = "unknown")),
        not(any(feature = "desktop", feature = "mobile"))
    ))]
    {
        let _ = script;
    }
}

#[component]
fn CopyCodeButton(code: String) -> Element {
    let mut copied = use_signal(|| false);
    rsx! {
        button {
            r#type: "button",
            "data-slot": "markdown-copy-btn",
            "data-copied": if copied() { "true" } else { "false" },
            aria_label: if copied() { "Code copied" } else { "Copy code" },
            onclick: move |_| {
                copy_code_to_clipboard(&code);
                copied.set(true);
            },
            if copied() { "Copied" } else { "Copy" }
        }
    }
}

fn render_inline(text: &str) -> Element {
    let spans = parse_inline_spans(text);
    rsx! {
        for span in spans {
            match span {
                InlineSpan::Text(t) => rsx! { "{t}" },
                InlineSpan::Strong(t) => rsx! { strong { "{t}" } },
                InlineSpan::Emphasis(t) => rsx! { em { "{t}" } },
                InlineSpan::Strikethrough(t) => rsx! { del { "{t}" } },
                InlineSpan::Code(t) => rsx! { code { "{t}" } },
                InlineSpan::Image { alt, src } => rsx! {
                    img { src, alt, loading: "lazy", "data-slot": "markdown-image" }
                },
                InlineSpan::Link { label, href } => {
                    if is_external_markdown_url(&href) {
                        rsx! {
                            a { href, target: "_blank", rel: "noopener noreferrer", "{label}" }
                        }
                    } else {
                        rsx! {
                            a { href, "{label}" }
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Raw Markdown source text.
    pub content: String,
    /// Optional Table of Contents rendering above content (default `false`).
    #[props(default = false)]
    pub show_toc: bool,
    /// Additional HTML attributes applied to the root article element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Headless semantic Markdown renderer (`<article data-slot="markdown">`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let blocks = parse_markdown_blocks(&props.content);
    let toc: Vec<TocItem> = if props.show_toc {
        blocks
            .iter()
            .filter_map(|b| match b {
                MarkdownBlock::Heading { level, id, text } => Some(TocItem {
                    level: *level,
                    id: id.clone(),
                    text: text.clone(),
                }),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };

    rsx! {
        article {
            "data-slot": "markdown",
            ..props.attributes,
            if props.show_toc && !toc.is_empty() {
                nav { aria_label: "Table of contents", "data-slot": "markdown-toc",
                    ul {
                        for item in toc {
                            li { "data-level": "{item.level}",
                                a { href: "#{item.id}", "{item.text}" }
                            }
                        }
                    }
                }
            }
            for block in blocks {
                match block {
                    MarkdownBlock::Heading { level, id, text } => match level {
                        1 => rsx! { h1 { id, {render_inline(&text)} } },
                        2 => rsx! { h2 { id, {render_inline(&text)} } },
                        3 => rsx! { h3 { id, {render_inline(&text)} } },
                        4 => rsx! { h4 { id, {render_inline(&text)} } },
                        5 => rsx! { h5 { id, {render_inline(&text)} } },
                        _ => rsx! { h6 { id, {render_inline(&text)} } },
                    },
                    MarkdownBlock::Paragraph(text) => rsx! { p { {render_inline(&text)} } },
                    MarkdownBlock::CodeBlock { lang, code } => rsx! {
                        div {
                            "data-slot": "markdown-code-container",
                            CopyCodeButton { code: code.clone() }
                            pre {
                                "data-slot": "markdown-code-block",
                                "data-lang": lang.unwrap_or_else(|| "text".to_string()),
                                code { "{code}" }
                            }
                        }
                    },
                    MarkdownBlock::Blockquote(text) => rsx! {
                        blockquote { {render_inline(&text)} }
                    },
                    MarkdownBlock::Callout { kind, body } => rsx! {
                        aside {
                            "data-slot": "markdown-callout",
                            "data-callout": kind.as_str(),
                            strong { "{kind.label()}" }
                            p { {render_inline(&body)} }
                        }
                    },
                    MarkdownBlock::UnorderedList(items) => rsx! {
                        ul {
                            for item in items {
                                li { {render_inline(&item)} }
                            }
                        }
                    },
                    MarkdownBlock::OrderedList(items) => rsx! {
                        ol {
                            for item in items {
                                li { {render_inline(&item)} }
                            }
                        }
                    },
                    MarkdownBlock::TaskList(items) => rsx! {
                        ul { "data-slot": "markdown-task-list",
                            for (done, label) in items {
                                li { "data-checked": if done { "true" } else { "false" },
                                    input { r#type: "checkbox", checked: done, disabled: true }
                                    span { {render_inline(&label)} }
                                }
                            }
                        }
                    },
                    MarkdownBlock::HorizontalRule => rsx! { hr {} },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_parser_extracts_toc_callouts_tasks_and_blocks_xss() {
        const MD: &str = "# Hello World\n\n## Hello World\n\n## Hello World\n\n## مرحبا\n\n> [!TIP]\n> Use `dioxus-ui`!\n\n- [x] Done\n- [ ] Next\n\n~~old~~ ![logo](/logo.png) [Bad](javascript:alert(1)) [Proto](//evil.com) [Anchor](#hello-world) [Good](https://dioxuslabs.com)\n\n```rust\nfn main() {}\n```\n";
        let toc = extract_toc(MD);
        assert_eq!(toc.len(), 4);
        assert_eq!(toc[0].id, "hello-world");
        assert_eq!(toc[1].id, "hello-world-2");
        assert_eq!(toc[2].id, "hello-world-3");
        assert_eq!(toc[3].id, "section-4");

        assert!(!is_safe_markdown_url("//evil.com"));
        assert!(!is_safe_markdown_url("javascript:alert(1)"));

        let mut dom = VirtualDom::new(|| {
            rsx! { Root { content: MD.to_string(), show_toc: true } }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-callout="tip""#));
        assert!(html.contains(r#"data-slot="markdown-task-list""#));
        assert!(html.contains(r#"data-slot="markdown-copy-btn""#));
        assert!(html.contains(r#"<del>old</del>"#));
        assert!(html.contains(r#"src="/logo.png""#));
        assert!(html.contains(r#"href="https://dioxuslabs.com""#));
        assert!(html.contains(r#"target="_blank""#));
        assert!(html.contains(r##"href="#hello-world""##));
        assert!(!html.contains(r#"href="javascript:"#));
        assert!(!html.contains(r#"href="//evil.com""#));
    }
}
