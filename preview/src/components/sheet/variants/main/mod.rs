use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::Sheet;
use dioxus_components::sheet::SheetSide;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut side = use_signal(|| SheetSide::Right);
    let mut saved = use_signal(|| false);

    let open_sheet = move |s: SheetSide| {
        move |_| {
            saved.set(false);
            side.set(s);
            open.set(true);
        }
    };

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            div { class: "flex flex-wrap items-center justify-center gap-2.5",
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Top), "Top" }
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Right), "Right" }
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Bottom), "Bottom" }
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Left), "Left" }
            }
            div { class: "flex min-h-6 items-center justify-center",
                if saved() {
                    span { class: "text-xs font-medium text-[var(--secondary-success-color)]", "Profile changes saved." }
                } else {
                    span { class: "text-xs text-foreground-subtle", "Open sheet from any viewport edge." }
                }
            }
        }
        Sheet::Root { open: open(), on_open_change: move |v| open.set(v), "data-side": side().as_str(),
            Sheet::Header {
                Sheet::Title { "Edit profile" }
                Sheet::Description {
                    "Update your public handle and display name. Press Escape or click outside to dismiss."
                }
            }

            div { class: "grid flex-1 auto-rows-min gap-5 px-4",
                div { class: "flex items-center gap-3 rounded-lg border border-border bg-surface p-3",
                    div { class: "flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-surface-elevated text-xs font-semibold text-foreground",
                        "DX"
                    }
                    div { class: "flex flex-col",
                        span { class: "text-sm font-medium text-foreground", "Dioxus Workspace" }
                        span { class: "text-xs text-foreground-subtle", "Maintainer · Pro Plan" }
                    }
                }
                div { class: "grid gap-2",
                    Label { html_for: "sheet-demo-name", "Name" }
                    Input {
                        id: "sheet-demo-name",
                        initial_value: "Dioxus",
                    }
                }
                div { class: "grid gap-2",
                    Label { html_for: "sheet-demo-username", "Username" }
                    Input {
                        id: "sheet-demo-username",
                        initial_value: "@dioxus",
                    }
                }
            }

            Sheet::Footer {
                Button {
                    onclick: move |_| {
                        saved.set(true);
                        open.set(false);
                    },
                    "Save changes"
                }
                Sheet::Close {
                    as: |attributes| rsx! {
                        Button { variant: ButtonVariant::Outline, attributes, "Cancel" }
                    },
                }
            }
            Sheet::ContentClose {}
        }
    }
}
