use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::dialog::{
    DialogBackdropBlur, DialogFooterAlign, DialogPlacement, DialogSize,
};
use dioxus_components::Dialog;

#[component]
pub fn Demo() -> Element {
    let mut open_sheet = use_signal(|| false);
    let mut open_top = use_signal(|| false);
    let mut open_lg = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.65rem;",
            Button { variant: ButtonVariant::Outline, onclick: move |_| open_lg.set(true), "Large + Blur" }
            Button { variant: ButtonVariant::Outline, onclick: move |_| open_top.set(true), "Top Placement" }
            Button { variant: ButtonVariant::Primary, onclick: move |_| open_sheet.set(true), "Bottom Sheet" }

            Dialog::Root {
                open: open_lg(),
                on_open_change: move |v| open_lg.set(v),
                size: DialogSize::Lg,
                backdrop_blur: DialogBackdropBlur::Md,
                show_close_button: true,
                Dialog::Header {
                    Dialog::Title { "Large Blurred Dialog" }
                    Dialog::Description { "Uses DialogSize::Lg with DialogBackdropBlur::Md." }
                }
                Dialog::Body { "Ideal for rich multi-column pickers, visual layout matrices, or data source bindings." }
                Dialog::Footer { align: DialogFooterAlign::End,
                    Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, onclick: move |_| open_lg.set(false), "Done" }
                }
            }

            Dialog::Root {
                open: open_top(),
                on_open_change: move |v| open_top.set(v),
                size: DialogSize::Sm,
                placement: DialogPlacement::Top,
                show_close_button: true,
                Dialog::Header {
                    Dialog::Title { "Top-Anchored Dialog" }
                    Dialog::Description { "Anchored near the top edge like a command or quick-jump modal." }
                }
                Dialog::Footer { align: DialogFooterAlign::End,
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| open_top.set(false), "Close" }
                }
            }

            Dialog::Root {
                open: open_sheet(),
                on_open_change: move |v| open_sheet.set(v),
                placement: DialogPlacement::BottomSheet,
                show_close_button: true,
                Dialog::Header {
                    Dialog::Title { "Mobile Bottom Sheet" }
                    Dialog::Description { "Rises from the bottom viewport edge for touch-friendly flows." }
                }
                Dialog::Body { "Works seamlessly on mobile viewports without extra wrapper components." }
                Dialog::Footer { align: DialogFooterAlign::Stretch,
                    Button { variant: ButtonVariant::Primary, onclick: move |_| open_sheet.set(false), "Continue" }
                }
            }
        }
    }
}
