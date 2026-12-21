use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::drawer::*;

#[component]
pub fn Demo() -> Element {
    let mut open_right = use_signal(|| false);
    let mut open_bottom = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.65rem;",
            Button { variant: ButtonVariant::Primary, onclick: move |_| open_right.set(true), "Floating Right Drawer" }
            Button { variant: ButtonVariant::Outline, onclick: move |_| open_bottom.set(true), "Bottom Sheet Drawer" }

            Drawer {
                open: open_right(),
                on_open_change: move |v| open_right.set(v),
                side: DrawerSide::Right,
                size: DrawerSize::Lg,
                variant: DrawerVariant::Floating,
                blur_backdrop: true,
                maximizable: true,
                progress: Some(72.0),
                DrawerBackdrop {}
                DrawerContent {
                    DrawerHeader {
                        DrawerTitle { "AI Diff Staging Drawer" }
                        DrawerDescription { "Floating right drawer with backdrop blur, maximize toggle, and progress bar." }
                    }
                    DrawerBody {
                        "Review staged block changes before accepting them into DocumentTree V2."
                    }
                    DrawerFooter { align: DrawerFooterAlign::Between,
                        DrawerClose { "Dismiss" }
                        Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, onclick: move |_| open_right.set(false), "Accept Diff" }
                    }
                }
            }

            Drawer {
                open: open_bottom(),
                on_open_change: move |v| open_bottom.set(v),
                side: DrawerSide::Bottom,
                size: DrawerSize::Md,
                DrawerBackdrop {}
                DrawerContent {
                    DrawerHandle {}
                    DrawerHeader {
                        DrawerTitle { "Quick Block Actions" }
                        DrawerDescription { "Touch-friendly bottom drawer with drag handle." }
                    }
                    DrawerBody { "Swipe or tap Close to dismiss." }
                    DrawerFooter { align: DrawerFooterAlign::Stretch,
                        DrawerClose { "Close Drawer" }
                    }
                }
            }
        }
    }
}
