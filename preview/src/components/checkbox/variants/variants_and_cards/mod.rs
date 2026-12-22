use dioxus::prelude::*;
use dioxus_components::checkbox::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 30rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1rem;",
                Checkbox { size: CheckboxSize::Sm, variant: CheckboxVariant::Default, default_checked: CheckboxState::Checked, label: Some("Default Sm".to_string()) }
                Checkbox { size: CheckboxSize::Md, variant: CheckboxVariant::Success, default_checked: CheckboxState::Checked, label: Some("Success".to_string()) }
                Checkbox { size: CheckboxSize::Md, variant: CheckboxVariant::Warning, default_checked: CheckboxState::Indeterminate, label: Some("Indeterminate".to_string()) }
                Checkbox { size: CheckboxSize::Lg, variant: CheckboxVariant::Danger, invalid: true, label: Some("Invalid".to_string()) }
            }
            Checkbox {
                card: true,
                default_checked: CheckboxState::Checked,
                label: Some("Enable Zero-JS Edge Publishing".to_string()),
                description: Some("Compiles every page into pure semantic HTML + tree-shaken CSS with 0 KB framework JS.".to_string()),
            }
        }
    }
}
