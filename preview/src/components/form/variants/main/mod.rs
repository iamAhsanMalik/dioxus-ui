use dioxus::prelude::*;
use dioxus_primitives::Checkbox;

use super::super::component::Styles;

#[component]
pub fn Demo() -> Element {
    let mut submitted = use_signal(|| false);

    rsx! {
        form {
            class: Styles::dx_form_example,
            onsubmit: move |e| {
                tracing::info!("{:?}", e.values());
                submitted.set(true);
            },
            Checkbox::Root {
                id: "tos-check",
                class: Styles::dx_tos_check,
                name: "tos-check",
                Checkbox::Indicator { "✓" }
            }
            label { r#for: "tos-check", "I agree to the terms presented." }
            br {}
            button { r#type: "submit", "Submit" }
            if submitted() {
                p { "Form submitted." }
            }
        }
    }
}
