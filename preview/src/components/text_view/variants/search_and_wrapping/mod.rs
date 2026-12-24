use dioxus::prelude::*;
use dioxus_components::text_view::{parse_markdown_blocks, TextBlock};
use dioxus_components::TextView;

const PRESETS: [(&str, &str); 3] = [
    (
        "architecture",
        "# Rendering Pipeline\n\nZero-eval block parser built in pure Rust for Dioxus 0.8.\n\n> Every markdown node maps to a typed TextBlock enum variant without raw HTML injection.\n\n- Headings (H1 to H3)\n- Paragraphs and quotes\n- Unordered bullet lists\n- Fenced copyable code blocks\n\n```rust\nlet blocks = parse_markdown_blocks(source);\nassert!(!blocks.is_empty());\n```",
    ),
    (
        "api",
        "## TextView Props\n\nPass a reactive source string and optional copy callback.\n\n- source: ReadSignal<String>\n- on_copy_code: Callback<String>\n\n```rust\nTextView::Root {\n    source,\n    on_copy_code: move |code| copied.set(code),\n}\n```",
    ),
    (
        "wrapping",
        "### Long Line Wrapping\n\nThis paragraph verifies horizontal wrapping behavior when rendering dense telemetry logs, very long crate paths, and unbroken identifiers inside a constrained preview viewport.\n\n```text\nINFO dioxus_ui::renderer::pipeline target=wasm32-unknown-unknown module=text_view::search_and_wrapping status=ready duration_ms=14\n```",
    ),
];

fn block_matches(block: &TextBlock, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    match block {
        TextBlock::Heading { text, .. } => text.to_lowercase().contains(query),
        TextBlock::Paragraph(text) | TextBlock::Quote(text) => text.to_lowercase().contains(query),
        TextBlock::List(items) => items.iter().any(|item| item.to_lowercase().contains(query)),
        TextBlock::Code { language, code } => {
            language.to_lowercase().contains(query) || code.to_lowercase().contains(query)
        }
    }
}

fn block_to_markdown(block: &TextBlock) -> String {
    match block {
        TextBlock::Heading { level, text } => {
            format!("{} {}", "#".repeat((*level).max(1) as usize), text)
        }
        TextBlock::Paragraph(text) => text.clone(),
        TextBlock::Quote(text) => format!("> {text}"),
        TextBlock::List(items) => items
            .iter()
            .map(|item| format!("- {item}"))
            .collect::<Vec<_>>()
            .join("\n"),
        TextBlock::Code { language, code } => format!("```{language}\n{code}\n```"),
    }
}

#[component]
pub fn Demo() -> Element {
    let mut active_preset = use_signal(|| 0usize);
    let mut query = use_signal(String::new);
    let mut wrap_lines = use_signal(|| true);
    let mut copied_code = use_signal(String::new);

    let raw_source = PRESETS[active_preset()].1;
    let all_blocks = parse_markdown_blocks(raw_source);
    let needle = query().trim().to_lowercase();
    let matched_blocks: Vec<TextBlock> = all_blocks
        .iter()
        .filter(|block| block_matches(block, &needle))
        .cloned()
        .collect();
    let match_count = matched_blocks.len();
    let total_blocks = all_blocks.len();
    let filtered_source = if matched_blocks.is_empty() {
        String::new()
    } else {
        matched_blocks
            .iter()
            .map(block_to_markdown)
            .collect::<Vec<_>>()
            .join("\n\n")
    };

    let wrap_style = if wrap_lines() {
        "white-space: pre-wrap; overflow-wrap: anywhere;"
    } else {
        "white-space: pre; overflow-x: auto;"
    };

    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Search & Line Wrapping" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Filter parsed TextBlock entries, toggle wrapping, and copy code fences."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{match_count}/{total_blocks} blocks"
                }
            }

            div { class: "mb-3 flex flex-wrap items-center gap-2",
                label {
                    r#for: "w3-text-view-search",
                    class: "text-xs font-medium text-foreground-muted",
                    "Filter blocks"
                }
                input {
                    id: "w3-text-view-search",
                    r#type: "search",
                    value: "{query()}",
                    placeholder: "Search heading, rust, telemetry...",
                    class: "min-w-0 flex-1 rounded-md border border-border bg-surface-subtle px-2.5 py-1.5 text-xs text-foreground",
                    oninput: move |evt| query.set(evt.value()),
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1.5 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| wrap_lines.toggle(),
                    if wrap_lines() {
                        "Wrap: On"
                    } else {
                        "Wrap: Off"
                    }
                }
            }

            div { class: "mb-3 flex flex-wrap gap-1.5",
                for (idx, (label, _)) in [("Architecture", ""), ("API Notes", ""), ("Long Line", "")].iter().enumerate() {
                    button {
                        key: "preset-{idx}",
                        r#type: "button",
                        class: "rounded-md border border-border px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        style: if active_preset() == idx {
                            "background-color: var(--dx-color-surface-subtle, rgba(128,128,128,0.14)); font-weight: 600;"
                        } else {
                            ""
                        },
                        onclick: move |_| active_preset.set(idx),
                        "{label}"
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "{wrap_style}",
                if matched_blocks.is_empty() {
                    p { class: "text-xs text-foreground-muted",
                        "No blocks match \"{query()}\". Clear the filter to restore content."
                    }
                } else {
                    TextView::Root {
                        id: "w3-text-view-root",
                        source: filtered_source,
                        on_copy_code: move |code: String| copied_code.set(code),
                    }
                }
            }

            div { class: "mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2.5 text-xs",
                p {
                    id: "w3-text-view-copied",
                    class: "font-mono text-foreground-muted",
                    "data-text-view-wrap": if wrap_lines() { "on" } else { "off" },
                    if copied_code().is_empty() {
                        "Copied: none"
                    } else {
                        "Copied: {copied_code().lines().next().unwrap_or_default()}"
                    }
                }
                if !query().is_empty() {
                    button {
                        r#type: "button",
                        class: "text-xs font-medium text-foreground hover:underline",
                        onclick: move |_| query.set(String::new()),
                        "Clear search"
                    }
                }
            }
        }
    }
}
