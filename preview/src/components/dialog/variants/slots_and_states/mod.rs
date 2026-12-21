use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::dialog::{DialogFooterAlign, DialogSize};
use dioxus_components::Dialog;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let mut progress = use_signal(|| 64.0f64);

    rsx! {
        div {
            Button { variant: ButtonVariant::Primary, onclick: move |_| open.set(true), "Open Maximizable & Progress Dialog" }
            Dialog::Root {
                open: open(),
                on_open_change: move |v| open.set(v),
                size: DialogSize::Md,
                show_close_button: true,
                maximizable: true,
                loading: loading(),
                loading_text: Some("Compiling Zero-JS bundle...".to_string()),
                progress: Some(progress()),
                Dialog::Header {
                    Dialog::Title { "Deploy Site to Edge" }
                    Dialog::Description { "Uses Dialog::Header, Dialog::Body, Dialog::Footer, maximizable, progress, and loading overlay." }
                }
                Dialog::Body {
                    div { style: "display: flex; flex-direction: column; gap: 0.65rem;",
                        span { "Build progress: {progress():.0}%" }
                        div { style: "display: flex; gap: 0.5rem;",
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Xs, onclick: move |_| progress.set((progress() + 18.0).min(100.0)), "+18% Progress" }
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Xs, onclick: move |_| loading.toggle(),
                                if loading() { "Clear Loading" } else { "Toggle Loading" }
                            }
                        }
                    }
                }
                Dialog::Footer { align: DialogFooterAlign::Between,
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: move |_| open.set(false), "Cancel" }
                    Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, onclick: move |_| open.set(false), "Finish" }
                }
            }
        }
    }
}
