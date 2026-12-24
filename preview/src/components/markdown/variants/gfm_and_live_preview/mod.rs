use dioxus::prelude::*;
use dioxus_components::markdown::{extract_toc, MarkdownSize};
use dioxus_components::Markdown;

const DEFAULT_GFM: &str = r##"# GFM Live Preview

> [!NOTE]
> Edit the Markdown source on the left to update the rendered preview and TOC count.

> [!TIP]
> Supports **bold**, *italic*, ~~strikethrough~~, `inline code`, and [safe links](https://dioxuslabs.com).

## Release Tasks

- [x] Heading anchor slugs
- [x] Callout blocks (NOTE, TIP, WARNING, CAUTION)
- [ ] Publish Wave 3 showcase

## Example Snippet

```rust
use dioxus_components::markdown::{Markdown, MarkdownSize};

rsx! {
    Markdown { content: doc, size: MarkdownSize::Sm, show_toc: true }
}
```

---

> [!WARNING]
> Unsafe `javascript:` links are rejected automatically by `is_safe_markdown_url`.
"##;

#[component]
pub fn Demo() -> Element {
    let mut source = use_signal(|| DEFAULT_GFM.to_string());
    let mut show_toc = use_signal(|| true);
    let mut size = use_signal(|| MarkdownSize::Md);

    let toc_count = extract_toc(&source()).len();

    rsx! {
        div { class: "w-full max-w-3xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "GFM & Live Preview" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Split editor and rendered preview with callouts, task lists, TOC toggle, and scale."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{toc_count} headings"
                }
            }

            div { class: "mb-3 flex flex-wrap items-center gap-2",
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| show_toc.toggle(),
                    if show_toc() {
                        "Hide TOC"
                    } else {
                        "Show TOC"
                    }
                }
                for (label, target) in [
                    ("Small", MarkdownSize::Sm),
                    ("Medium", MarkdownSize::Md),
                    ("Large", MarkdownSize::Lg),
                ] {
                    button {
                        key: "{label}",
                        r#type: "button",
                        class: "rounded-md border border-border px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        style: if size() == target {
                            "background-color: var(--dx-color-surface-subtle, rgba(128,128,128,0.14)); font-weight: 600;"
                        } else {
                            ""
                        },
                        onclick: move |_| size.set(target),
                        "{label}"
                    }
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| source.set(DEFAULT_GFM.to_string()),
                    "Reset sample"
                }
            }

            div { class: "grid gap-3 md:grid-cols-2",
                div { class: "flex flex-col gap-1.5",
                    label {
                        r#for: "w3-markdown-editor",
                        class: "text-xs font-medium text-foreground-muted",
                        "Markdown source"
                    }
                    textarea {
                        id: "w3-markdown-editor",
                        rows: "14",
                        value: "{source()}",
                        class: "w-full rounded-lg border border-border bg-surface-subtle p-3 font-mono text-xs text-foreground",
                        oninput: move |evt| source.set(evt.value()),
                    }
                }
                div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                    Markdown::Root {
                        id: "w3-markdown-preview",
                        content: source(),
                        size: size(),
                        show_toc: show_toc(),
                    }
                }
            }
        }
    }
}
