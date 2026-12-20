use dioxus::prelude::*;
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

#[component]
pub fn Demo() -> Element {
    let mut show_toc = use_signal(|| true);

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between gap-2",
                div { class: "flex flex-col gap-0.5",
                    span { class: "text-sm font-semibold text-foreground", "Technical Document Renderer" }
                    span { class: "text-xs text-foreground-subtle",
                        "Includes callouts, task lists, code copy button, and safe anchor links."
                    }
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                    onclick: move |_| show_toc.toggle(),
                    if show_toc() { "Hide TOC" } else { "Show TOC" }
                }
            }
            Markdown::Root {
                content: SAMPLE_RFC.to_string(),
                show_toc: show_toc(),
            }
        }
    }
}
