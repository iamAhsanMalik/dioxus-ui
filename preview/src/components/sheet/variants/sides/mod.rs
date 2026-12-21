use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::sheet::*;

#[component]
pub fn Demo() -> Element {
    let mut active_side = use_signal(|| Option::<SheetSide>::None);

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.55rem;",
            for (label, side) in [
                ("Left", SheetSide::Left),
                ("Right", SheetSide::Right),
                ("Top", SheetSide::Top),
                ("Bottom", SheetSide::Bottom),
            ] {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| active_side.set(Some(side)),
                    "{label} Sheet"
                }
            }

            Sheet {
                open: active_side().is_some(),
                on_open_change: move |v: bool| {
                    if !v {
                        active_side.set(None);
                    }
                },
                side: active_side().unwrap_or(SheetSide::Right),
                SheetContentClose {}
                SheetHeader {
                    SheetTitle { "Multi-Side Sheet" }
                    SheetDescription { "Slides cleanly from Top, Right, Bottom, or Left." }
                }
                div { style: "padding: 0.75rem 0; font-size: 0.88rem; color: var(--secondary-color-4);",
                    "Composed with SheetHeader, SheetTitle, SheetDescription, SheetContentClose, and SheetFooter."
                }
                SheetFooter {
                    Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, onclick: move |_| active_side.set(None), "Done" }
                }
            }
        }
    }
}
