use dioxus::prelude::*;
use dioxus_components::DatePicker;
use time::{Date, Month};

#[component]
pub fn Demo() -> Element {
    let mut selected_date = use_signal(|| None::<Date>);

    let pill_style = "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;";

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 24rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Release Date" }
                    span { class: "text-xs text-foreground-subtle",
                        "Type a date or open the calendar popover."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-subtle",
                    style: "padding: 0.15rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155);",
                    if selected_date().is_some() { "Scheduled" } else { "Unset" }
                }
            }

            // Preserves exact Playwright anchor: button "Show Calendar" + popover table days
            DatePicker::Root {
                selected_date: selected_date(),
                on_value_change: move |v| {
                    selected_date.set(v);
                },
            }

            div { style: "display: flex; align-items: center; gap: 0.35rem; flex-wrap: wrap;",
                button {
                    r#type: "button",
                    style: pill_style,
                    onclick: move |_| {
                        selected_date.set(Date::from_calendar_date(2026, Month::May, 15).ok());
                    },
                    "May 15"
                }
                button {
                    r#type: "button",
                    style: pill_style,
                    onclick: move |_| {
                        selected_date.set(Date::from_calendar_date(2026, Month::June, 1).ok());
                    },
                    "Jun 1"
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

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "min-height: 2rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                if let Some(d) = selected_date() {
                    span { class: "text-xs font-medium text-foreground", "Scheduled for {d}" }
                    span { class: "font-mono text-xs text-foreground-subtle", "{d.weekday()}" }
                } else {
                    span { class: "text-xs text-foreground-subtle", "No release date selected." }
                }
            }
        }
    }
}
