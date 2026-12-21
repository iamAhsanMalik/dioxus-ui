use dioxus::prelude::*;
use dioxus_components::switch::*;
use dioxus_icons::lucide::{Moon, Sun};

#[component]
pub fn Demo() -> Element {
    let mut dark_preview = use_signal(|| true);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 30rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1rem;",
                Switch { size: SwitchSize::Sm, variant: SwitchVariant::Success, default_checked: true, label: Some("Auto SSL".to_string()) }
                Switch { size: SwitchSize::Md, variant: SwitchVariant::Info, default_checked: true, label_on: Some("ON".to_string()), label_off: Some("OFF".to_string()), label: Some("Track labels".to_string()) }
                Switch { size: SwitchSize::Md, loading: true, default_checked: true, label: Some("Syncing...".to_string()) }
            }
            Switch {
                checked: dark_preview(),
                on_checked_change: move |v| dark_preview.set(v),
                size: SwitchSize::Lg,
                label_position: SwitchLabelPosition::Left,
                thumb_icon_on: Some(rsx! { Moon { size: "12" } }),
                thumb_icon_off: Some(rsx! { Sun { size: "12" } }),
                label: Some("Theme Preview".to_string()),
                description: Some("Thumb icon slots switch automatically between Sun and Moon.".to_string()),
            }
        }
    }
}
