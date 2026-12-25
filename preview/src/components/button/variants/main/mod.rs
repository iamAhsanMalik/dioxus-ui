use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut last_clicked = use_signal(|| None::<&'static str>);
    let mut clicks = use_signal(|| 0usize);
    let mut size = use_signal(|| ButtonSize::Default);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    let mut trigger = move |name: &'static str| {
        last_clicked.set(Some(name));
        clicks += 1;
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 34rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Button Variants" }
                    span { class: "text-xs text-foreground-subtle",
                        "Six semantic variants with live size preview."
                    }
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    for (label, opt) in [
                        ("Sm", ButtonSize::Sm),
                        ("Md", ButtonSize::Default),
                        ("Lg", ButtonSize::Lg),
                    ] {
                        button {
                            r#type: "button",
                            style: pill_style(size() == opt),
                            onclick: move |_| size.set(opt),
                            "{label}"
                        }
                    }
                }
            }

            // Preserves all Playwright button.spec.ts exact labels and click handlers
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 0.6rem;",
                Button { size: size(), onclick: move |_| trigger("Primary"), "Primary" }
                Button {
                    size: size(),
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| trigger("Secondary"),
                    "Secondary"
                }
                Button {
                    size: size(),
                    variant: ButtonVariant::Destructive,
                    onclick: move |_| trigger("Destructive"),
                    "Destructive"
                }
                Button {
                    size: size(),
                    variant: ButtonVariant::Outline,
                    onclick: move |_| trigger("Outline"),
                    "Outline"
                }
                Button {
                    size: size(),
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| trigger("Ghost"),
                    "Ghost"
                }
                Button {
                    size: size(),
                    variant: ButtonVariant::Link,
                    onclick: move |_| trigger("Link"),
                    "Link"
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3.5 py-2",
                style: "min-height: 2.3rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                if let Some(label) = last_clicked() {
                    span { class: "text-xs font-medium text-foreground", "Clicked: {label}" }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Click any button variant to inspect interaction state."
                    }
                }
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    "{clicks()} clicks"
                }
            }
        }
    }
}
