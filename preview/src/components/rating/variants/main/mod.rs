use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::Rating;

const FEEDBACK_TAGS: &[&str] = &["Fast setup", "Clean docs", "Zero CLS", "Great keyboard UX"];

#[component]
pub fn Demo() -> Element {
    let mut value = use_signal(|| 3.0_f64);
    let mut selected_tag = use_signal(|| Some("Clean docs".to_string()));
    let mut submitted = use_signal(|| false);

    let sentiment = match value().round() as i32 {
        1 => "Needs work",
        2 => "Fair",
        3 => "Good experience",
        4 => "Great polish",
        _ => "Outstanding!",
    };

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; flex-direction: column; gap: 0.15rem;",
                span { class: "text-sm font-semibold text-foreground", "Rate your developer experience" }
                span { class: "text-xs text-foreground-subtle",
                    "Click a star or use ArrowLeft / ArrowRight to adjust."
                }
            }

            // Star Rating (preserves 5 radio items, initial value 3.0, and [data-rating-demo-value])
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: flex; flex-direction: column; align-items: center; gap: 0.55rem;",
                Rating::Root {
                    value: value(),
                    on_value_change: move |v| {
                        submitted.set(false);
                        value.set(v);
                    },
                    Rating::Item { value: 1.0 }
                    Rating::Item { value: 2.0 }
                    Rating::Item { value: 3.0 }
                    Rating::Item { value: 4.0 }
                    Rating::Item { value: 5.0 }
                }
                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                    span { class: "text-xs font-semibold text-foreground", "{sentiment}" }
                    span { class: "text-xs text-foreground-muted", "·" }
                    p {
                        class: "m-0 font-mono text-xs tabular-nums text-foreground-muted",
                        "data-rating-demo-value": "{value()}",
                        "Rating: {value()}"
                    }
                }
            }

            // Highlight tag selector
            div { style: "display: flex; flex-wrap: wrap; gap: 0.35rem;",
                for tag in FEEDBACK_TAGS.iter().copied() {
                    button {
                        r#type: "button",
                        style: pill_style(selected_tag().as_deref() == Some(tag)),
                        onclick: move |_| {
                            submitted.set(false);
                            selected_tag.set(Some(tag.to_string()));
                        },
                        "{tag}"
                    }
                }
            }

            // Footer action + fixed-height status (zero CLS)
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; min-height: 2rem;",
                span {
                    class: "text-xs text-foreground-muted",
                    if submitted() {
                        "✓ Feedback recorded ({value()}/5)"
                    } else {
                        "Ready to submit"
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Sm,
                    onclick: move |_| submitted.set(true),
                    if submitted() { "Submitted ✓" } else { "Submit Review" }
                }
            }
        }
    }
}
