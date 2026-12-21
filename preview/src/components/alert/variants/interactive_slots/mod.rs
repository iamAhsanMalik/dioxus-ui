use dioxus::prelude::*;
use dioxus_components::alert::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut visible = use_signal(|| true);
    let mut status = use_signal(|| "Pending review");

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.85rem; width: 100%; max-width: 34rem;",
            if visible() {
                Alert {
                    variant: AlertVariant::Warning,
                    appearance: AlertAppearance::LeftAccent,
                    dismissible: true,
                    on_dismiss: move |_| visible.set(false),
                    AlertTitle { "Custom domain DNS propagation ({status})" }
                    AlertDescription { "Your CNAME record is ready to verify on Cloudflare Edge." }
                    AlertActions {
                        Button { variant: ButtonVariant::Primary, size: ButtonSize::Xs, onclick: move |_| status.set("Verified"), "Verify Now" }
                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Xs, onclick: move |_| visible.set(false), "Dismiss" }
                    }
                }
            } else {
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| visible.set(true), "Restore Dismissible Alert" }
            }
            Alert {
                variant: AlertVariant::Info,
                appearance: AlertAppearance::Soft,
                compact: true,
                AlertTitle { "Compact single-line alert for tight toolbars." }
            }
        }
    }
}
