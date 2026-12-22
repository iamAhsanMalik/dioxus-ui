use dioxus::prelude::*;
use dioxus_components::kbd::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; align-items: flex-start;",
            div { style: "display: flex; align-items: center; gap: 0.85rem;",
                KbdGroup { size: KbdSize::Sm, separator: Some("+".to_string()),
                    Kbd { size: KbdSize::Sm, "Ctrl" }
                    Kbd { size: KbdSize::Sm, "K" }
                }
                KbdGroup { size: KbdSize::Md, separator: Some("+".to_string()),
                    Kbd { size: KbdSize::Md, "⌘" }
                    Kbd { size: KbdSize::Md, "Shift" }
                    Kbd { size: KbdSize::Md, "Z" }
                }
                KbdGroup { size: KbdSize::Lg,
                    Kbd { size: KbdSize::Lg, "Esc" }
                }
            }
        }
    }
}
