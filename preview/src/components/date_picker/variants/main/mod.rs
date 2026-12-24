use dioxus::prelude::*;
use dioxus_components::DatePicker;
use time::Date;

#[component]
pub fn Demo() -> Element {
    let mut selected_date = use_signal(|| None::<Date>);

    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2.5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-medium text-foreground", "Release date" }
                span { class: "text-xs text-foreground-subtle",
                    "Enter a date directly or open the calendar popover."
                }
            }
            DatePicker::Root {
                selected_date: selected_date(),
                on_value_change: move |v| {
                    selected_date.set(v);
                },
            }
            div { class: "flex min-h-5 items-center",
                if let Some(d) = selected_date() {
                    span { class: "text-xs text-foreground-muted", "Scheduled for {d}" }
                } else {
                    span { class: "text-xs text-foreground-subtle", "No release date selected." }
                }
            }
        }
    }
}
