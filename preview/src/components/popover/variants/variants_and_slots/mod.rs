use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::popover::*;

#[component]
pub fn Demo() -> Element {
    let mut loading = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem;",
            PopoverRoot {
                PopoverTrigger {
                    Button { variant: ButtonVariant::Outline, "Elevated + Arrow + Slots" }
                }
                PopoverContent {
                    variant: PopoverVariant::Elevated,
                    size: PopoverSize::Md,
                    arrow: true,
                    loading: loading(),
                    loading_text: Some("Syncing variables...".to_string()),
                    PopoverHeader {
                        strong { "Variable Binding" }
                        PopoverClose {}
                    }
                    PopoverBody {
                        "Bind {{site.name}} or {{page.promo_code}} directly into any text prop."
                    }
                    PopoverFooter { align: PopoverFooterAlign::Between,
                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Xs, onclick: move |_| loading.toggle(),
                            if loading() { "Stop Loading" } else { "Preview Loading" }
                        }
                        PopoverClose {
                            Button { variant: ButtonVariant::Primary, size: ButtonSize::Xs, "Insert" }
                        }
                    }
                }
            }

            PopoverRoot {
                PopoverTrigger {
                    Button { variant: ButtonVariant::Secondary, "Glass Popover" }
                }
                PopoverContent {
                    variant: PopoverVariant::Glass,
                    size: PopoverSize::Sm,
                    arrow: true,
                    PopoverBody { "Translucent glass surface with subtle border blur." }
                }
            }
        }
    }
}
