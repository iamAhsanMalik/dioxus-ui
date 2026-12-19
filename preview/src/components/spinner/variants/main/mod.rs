use dioxus::prelude::*;
use dioxus_components::spinner::{Spinner, SpinnerSize};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4",
                h3 { class: "text-sm font-semibold text-foreground", "Activity Spinners" }
                p { class: "mt-0.5 text-xs text-foreground-muted",
                    "Accessible status indicators across three standard sizes."
                }
            }
            div { class: "grid grid-cols-3 gap-3",
                div { class: "flex flex-col items-center justify-center gap-2.5 rounded-lg border border-border bg-surface-subtle py-4",
                    Spinner { size: SpinnerSize::Sm, label: "Loading small" }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Small" }
                }
                div { class: "flex flex-col items-center justify-center gap-2.5 rounded-lg border border-border bg-surface-subtle py-4",
                    Spinner { size: SpinnerSize::Md, label: "Syncing workspace" }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Medium" }
                }
                div { class: "flex flex-col items-center justify-center gap-2.5 rounded-lg border border-border bg-surface-subtle py-4",
                    Spinner { size: SpinnerSize::Lg, label: "Loading large" }
                    span { class: "text-[11px] font-medium text-foreground-muted", "Large" }
                }
            }
            div { class: "mt-4 flex items-center justify-between border-t border-border pt-3 text-xs text-foreground-muted",
                span { "Workspace sync status" }
                span { class: "font-medium text-foreground", "Live" }
            }
        }
    }
}
