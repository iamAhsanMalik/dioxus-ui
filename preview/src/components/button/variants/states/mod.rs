use dioxus::prelude::*;
use dioxus_components::button::*;
use dioxus_icons::lucide::{ArrowUpRight, Check, Plus};

#[component]
pub fn Demo() -> Element {
    let mut saving = use_signal(|| false);
    let mut saved = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; width: 100%; max-width: 34rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.6rem;",
                Button {
                    variant: ButtonVariant::Primary,
                    style: "min-width: 10.5rem;",
                    loading: saving(),
                    loading_text: "Deploying...".to_string(),
                    onclick: move |_| {
                        let next = !saving();
                        saving.set(next);
                        if !next {
                            saved.set(true);
                        }
                    },
                    if saved() {
                        Check { size: "15" }
                        "Deployed"
                    } else {
                        "Toggle Loading"
                    }
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    loading: true,
                    loading_text: "Syncing".to_string(),
                    spinner_position: SpinnerPosition::Right,
                    "Sync"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    disabled: true,
                    "Disabled"
                }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.6rem;",
                Button { variant: ButtonVariant::Primary, pill: true,
                    Plus { size: "15" }
                    "Pill Primary"
                }
                Button { variant: ButtonVariant::Outline, pill: true,
                    "Pill Outline"
                    ArrowUpRight { size: "15" }
                }
                Button { variant: ButtonVariant::Ghost, pill: true, "Pill Ghost" }
            }
            Button {
                variant: ButtonVariant::Primary,
                full_width: true,
                "Full Width Action Button"
            }
        }
    }
}
