use dioxus::prelude::*;
use dioxus_components::input::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 30rem;",
            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 0.65rem;",
                Input { variant: InputVariant::Default, placeholder: "Default variant" }
                Input { variant: InputVariant::Outline, placeholder: "Outline variant" }
                Input { variant: InputVariant::Filled, placeholder: "Filled variant" }
                Input { variant: InputVariant::Ghost, placeholder: "Ghost variant" }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.55rem;",
                Input { size: InputSize::Sm, placeholder: "Small input (Sm)" }
                Input { size: InputSize::Md, placeholder: "Medium input (Md)" }
                Input { size: InputSize::Lg, placeholder: "Large input (Lg)" }
            }
            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 0.65rem;",
                Input { invalid: true, value: "invalid@", placeholder: "Invalid state" }
                Input { read_only: true, value: "ahsan.selfima.com" }
            }
        }
    }
}
