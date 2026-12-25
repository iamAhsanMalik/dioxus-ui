use dioxus::prelude::*;
use dioxus_components::Calendar;
use time::{macros::date, Date};

#[component]
pub fn Demo() -> Element {
    let mut selected_date = use_signal(|| None::<Date>);
    let mut view_date = use_signal(|| date!(2026 - 05 - 15));

    let label = selected_date()
        .map(|d| format!("Selected: {d}"))
        .unwrap_or_else(|| "Select a date".to_string());

    let pill_style = "padding: 0.18rem 0.5rem; border-radius: 0.4rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;";

    rsx! {
        div {
            class: "rounded-xl border border-border bg-surface p-4",
            style: "display: flex; flex-direction: column; align-items: center; gap: 0.75rem;",

            // Preserves Playwright calendar.spec.ts: Calendar::Root buttons (.first()=prev, .nth(1)=next) and selects MUST come first, and total frame height <= 560px
            Calendar::Root {
                selected_date: selected_date(),
                on_date_change: move |date| {
                    selected_date.set(date);
                },
                view_date: view_date(),
                on_view_change: move |new_view: Date| {
                    view_date.set(new_view);
                },
                min_date: date!(1995 - 07 - 21),
                max_date: date!(2035 - 09 - 11),
            }

            div {
                class: "w-full rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                p { class: "m-0 font-mono text-xs tabular-nums text-foreground-muted",
                    "{label}"
                }
                div { style: "display: inline-flex; gap: 0.3rem;",
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| {
                            let d = date!(2026 - 05 - 15);
                            view_date.set(d);
                            selected_date.set(Some(d));
                        },
                        "May 15"
                    }
                    if selected_date().is_some() {
                        button {
                            r#type: "button",
                            style: pill_style,
                            onclick: move |_| selected_date.set(None),
                            "Clear"
                        }
                    }
                }
            }
        }
    }
}
