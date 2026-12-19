use dioxus::prelude::*;
use dioxus_components::toggle::Toggle;

#[component]
pub fn Demo() -> Element {
    let mut bold = use_signal(|| false);

    rsx! {
        div { class: "flex items-center gap-4 rounded-xl border border-border bg-surface-subtle px-5 py-4",
            Toggle {
                width: "2rem",
                height: "2rem",
                pressed: bold(),
                on_pressed_change: move |v| bold.set(v),
                em { "B" }
            }
            span {
                class: if bold() { "text-sm font-bold text-foreground" } else { "text-sm text-foreground-muted" },
                "Press Space or click to toggle bold"
            }
        }
    }
}
