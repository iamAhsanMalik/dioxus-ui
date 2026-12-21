use dioxus::prelude::*;
use dioxus_components::search_field::*;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "None".to_string());
    let scopes = vec!["All".to_string(), "Components".to_string(), "Primitives".to_string()];

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; width: 100%; max-width: 28rem;",
            SearchField {
                variant: SearchFieldVariant::Filled,
                size: SearchFieldSize::Md,
                on_select: move |v| selected.set(v),
                SearchFieldControl {
                    SearchFieldScopeCombobox { scopes, style: ScopeStyle::Pill }
                    SearchFieldInput { placeholder: "Search docs or blocks...".to_string() }
                    SearchFieldShortcut { "⌘K" }
                    SearchFieldClear {}
                }
                SearchFieldDropdown {
                    SearchFieldGroup {
                        SearchFieldGroupLabel { "Quick Matches" }
                        SearchFieldOption { value: "button".to_string(), "Button — States & SplitButton" }
                        SearchFieldOption { value: "card".to_string(), "Card — Slots & Interactive" }
                        SearchFieldOption { value: "data_grid".to_string(), "DataGrid — Virtualized" }
                    }
                    SearchFieldEmpty { "No matching items." }
                }
            }
            span { style: "font-size: 0.8rem; color: var(--secondary-color-5);", "Selected: {selected}" }
        }
    }
}
