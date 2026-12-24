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

#[component]
pub fn Demo() -> Element {
    let mut show_toc = use_signal(|| true);

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-3",
            div { class: "flex items-center justify-end",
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
            Markdown::Root {
                content: SAMPLE_RFC.to_string(),
                show_toc: show_toc(),
            }
        }
    }
}
