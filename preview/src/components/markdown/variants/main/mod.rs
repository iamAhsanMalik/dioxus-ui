use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::Markdown;

const SAMPLE_RFC: &str = r##"# Release 0.8 Migration Notes

> [!TIP]
> All compound namespaces now share unified `--dx-radius-*`, `--dx-space-*`, and `--dx-z-*` tokens.

## Checklist

- [x] Migrate `Key::Named(NamedKey::Enter)` handlers
- [x] Enforce 44px coarse pointer targets across interactive controls
- [ ] Run Playwright E2E suite before tagging

## Breaking Fixes

Legacy ~~`onpointerdown`~~ triggers on toolbar and media controls now use `onclick` for full keyboard parity.

```rust
use dioxus::prelude::*;
use dioxus_components::Markdown;

#[component]
fn Docs() -> Element {
    rsx! { Markdown::Root { content: "# Ready".into(), show_toc: true } }
}
```

See the [Dioxus documentation](https://dioxuslabs.com) or jump back to [Checklist](#checklist).
"##;

const API_REFERENCE: &str = r###"# Markdown Component Reference

> [!NOTE]
> Renders headings, task lists, callouts, tables, and fenced code blocks without runtime `eval`.

## Supported Syntax

- [x] GitHub-flavored callouts (`TIP`, `NOTE`, `WARNING`)
- [x] Auto-generated Table of Contents (`show_toc`)
- [x] Fenced code blocks with copy actions

## Quick Example

```rust
Markdown::Root {
    content: "## Hello".to_string(),
    show_toc: true,
}
```
"###;

#[component]
pub fn Demo() -> Element {
    let mut show_toc = use_signal(|| true);
    let mut doc_idx = use_signal(|| 0usize);
    let content = if doc_idx() == 0 {
        SAMPLE_RFC
    } else {
        API_REFERENCE
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; align-items: center; gap: 0.375rem;",
                    button {
                        r#type: "button",
                        class: if doc_idx() == 0 { "rounded-md border border-border bg-foreground px-2.5 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted" },
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| doc_idx.set(0),
                        "Migration RFC"
                    }
                    button {
                        r#type: "button",
                        class: if doc_idx() == 1 { "rounded-md border border-border bg-foreground px-2.5 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted" },
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| doc_idx.set(1),
                        "API Reference"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                        style: "white-space: nowrap;",
                        "GFM · Zero-eval"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| show_toc.toggle(),
                        if show_toc() {
                            "Hide TOC"
                        } else {
                            "Show TOC"
                        }
                    }
                }
            }
            Markdown::Root {
                content: content.to_string(),
                show_toc: show_toc(),
            }
        }
    }
}
