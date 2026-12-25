use dioxus::prelude::*;
use dioxus_components::status_bar::StatusSectionAlign;
use dioxus_components::StatusBar;

#[component]
pub fn Demo() -> Element {
    let mut branch = use_signal(|| "main".to_string());
    let mut encoding = use_signal(|| "UTF-8".to_string());
    let mut line = use_signal(|| 42u32);
    let mut errors = use_signal(|| 0u32);

    rsx! {
        div {
            class: "w-full overflow-hidden rounded-xl border border-border bg-surface",
            style: "max-width: 42rem;",

            // Mini Editor Header
            div {
                class: "border-b border-border bg-surface-subtle px-4 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-xs font-medium text-foreground", "src/main.rs" }
                div { style: "display: flex; align-items: center; gap: 0.4rem;",
                    button {
                        r#type: "button",
                        class: "rounded border border-border bg-surface px-2 py-0.5 font-mono text-xs text-foreground hover:bg-surface-hover",
                        style: "cursor: pointer;",
                        onclick: move |_| {
                            let next = if branch() == "main" {
                                "feat/ui-polish"
                            } else {
                                "main"
                            };
                            branch.set(next.to_string());
                        },
                        "Switch Branch"
                    }
                    button {
                        r#type: "button",
                        class: "rounded border border-border bg-surface px-2 py-0.5 font-mono text-xs text-foreground hover:bg-surface-hover",
                        style: "cursor: pointer;",
                        onclick: move |_| {
                            errors.set(if errors() == 0 { 2 } else { 0 });
                        },
                        if errors() == 0 { "Simulate Errors" } else { "Clear Errors" }
                    }
                }
            }

            // Code Viewport
            div {
                class: "border-b border-border px-4 py-4 font-mono text-xs text-foreground-muted",
                style: "display: flex; flex-direction: column; gap: 0.25rem;",
                span { "fn main() {{" }
                span { style: "padding-left: 1rem;", "dioxus::launch(App);" }
                span { "}}" }
            }

            // StatusBar (preserves [data-status-bar] containing "Branch: main" and "UTF-8" initially)
            StatusBar::Root {
                StatusBar::Section { align: StatusSectionAlign::Start,
                    StatusBar::Item { "Branch: {branch}" }
                    StatusBar::Item { "{errors} Errors" }
                }
                StatusBar::Separator {}
                StatusBar::Section { align: StatusSectionAlign::End,
                    StatusBar::Item {
                        onclick: move |_| line.set(if line() == 42 { 108 } else { 42 }),
                        "Ln {line}, Col 8"
                    }
                    StatusBar::Item {
                        onclick: move |_| {
                            let next = if encoding() == "UTF-8" { "UTF-16" } else { "UTF-8" };
                            encoding.set(next.to_string());
                        },
                        "{encoding}"
                    }
                }
            }
        }
    }
}
