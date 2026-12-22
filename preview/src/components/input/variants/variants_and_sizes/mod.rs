use dioxus::prelude::*;
use dioxus_components::input::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 30rem;",
            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 0.65rem;",
                Input { variant: InputVariant::Default, placeholder: "Default variant", aria_label: "Default variant input" }
                Input { variant: InputVariant::Outline, placeholder: "Outline variant", aria_label: "Outline variant input" }
                Input { variant: InputVariant::Filled, placeholder: "Filled variant", aria_label: "Filled variant input" }
                Input { variant: InputVariant::Ghost, placeholder: "Ghost variant", aria_label: "Ghost variant input" }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.55rem;",
                Input { size: InputSize::Sm, placeholder: "Small input (Sm)", aria_label: "Small input" }
                Input { size: InputSize::Md, placeholder: "Medium input (Md)", aria_label: "Medium input" }
                Input { size: InputSize::Lg, placeholder: "Large input (Lg)", aria_label: "Large input" }
            }
            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 0.65rem;",
                Input { invalid: true, value: "invalid@", placeholder: "Invalid state", aria_label: "Invalid email input" }
                Input { read_only: true, value: "ahsan.selfima.com", aria_label: "Read-only domain" }
            }
        }
    }
}
