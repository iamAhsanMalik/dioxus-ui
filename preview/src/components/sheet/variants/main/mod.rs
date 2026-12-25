use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::sheet::SheetSide;
use dioxus_components::Sheet;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut side = use_signal(|| SheetSide::Right);
    let mut saved = use_signal(|| false);
    let mut display_name = use_signal(|| "Dioxus".to_string());
    let mut username = use_signal(|| "@dioxus".to_string());

    let initials: String = display_name()
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let badge_text = if initials.is_empty() { "DX".to_string() } else { initials };

    let open_sheet = move |s: SheetSide| {
        move |_| {
            saved.set(false);
            side.set(s);
            open.set(true);
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; align-items: center; gap: 0.75rem;",
                    div {
                        style: "width: 2.25rem; height: 2.25rem; border-radius: 9999px; background: #4f46e5; color: #ffffff; font-size: 0.75rem; font-weight: 700; display: flex; align-items: center; justify-content: center; flex-shrink: 0;",
                        "{badge_text}"
                    }
                    div { style: "display: flex; flex-direction: column; gap: 0.05rem;",
                        span { class: "text-sm font-semibold text-foreground", "{display_name()}" }
                        span { class: "font-mono text-xs text-foreground-muted", "{username()}" }
                    }
                }
                span { class: "text-xs text-foreground-subtle", "Edge: {side().as_str()}" }
            }

            // Preserves exact Playwright sheet.spec.ts buttons: Top, Right, Bottom, Left
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 0.5rem;",
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Top), "Top" }
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Right), "Right" }
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Bottom), "Bottom" }
                Button { variant: ButtonVariant::Outline, onclick: open_sheet(SheetSide::Left), "Left" }
            }

            div { class: "flex min-h-6 items-center justify-center",
                if saved() {
                    span { class: "text-xs font-medium text-[var(--secondary-success-color)]",
                        "Profile changes saved."
                    }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Open sheet from any viewport edge to edit profile."
                    }
                }
            }
        }

        // Preserves exact Playwright sheet.spec.ts focus order:
        // #sheet-demo-name -> #sheet-demo-username -> Save changes -> Cancel -> ContentClose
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
                        "{badge_text}"
                    }
                    div { class: "flex flex-col",
                        span { class: "text-sm font-medium text-foreground", "{display_name()}" }
                        span { class: "text-xs text-foreground-subtle", "Maintainer · Pro Plan" }
                    }
                }
                div { class: "grid gap-2",
                    Label { html_for: "sheet-demo-name", "Name" }
                    Input {
                        id: "sheet-demo-name",
                        value: display_name(),
                        oninput: move |e: FormEvent| display_name.set(e.value()),
                    }
                }
                div { class: "grid gap-2",
                    Label { html_for: "sheet-demo-username", "Username" }
                    Input {
                        id: "sheet-demo-username",
                        value: username(),
                        oninput: move |e: FormEvent| username.set(e.value()),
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
