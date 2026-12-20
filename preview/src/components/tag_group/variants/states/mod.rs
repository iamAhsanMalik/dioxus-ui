use dioxus::prelude::*;

use dioxus_components::TagGroup;
use dioxus_components::tag_group::RemoveButton;

#[component]
pub fn Demo() -> Element {
    let mut nonselectable_value = use_signal(|| Some("alpha".to_string()));

    let mut mixed_values = use_signal(|| vec!["bug".to_string(), "desktop".to_string()]);
    let mixed_values_signal = use_memo(move || Some(mixed_values()));

    rsx! {
        div {
            TagGroup::Root {
                "data-testid": "tag-group-disabled",
                disabled: true,
                TagGroup::Label { "Group disabled" }
                TagGroup::List {
                    TagGroup::Empty { "No tags" }
                    TagGroup::Item { index: 0usize, value: "locked", "locked" RemoveButton {} }
                    TagGroup::Item { index: 1usize, value: "archived", "archived" RemoveButton {} }
                }
            }

            TagGroup::Root {
                "data-testid": "tag-group-nonselectable",
                value: Some(nonselectable_value.into()),
                on_value_change: move |value| nonselectable_value.set(value),
                selectable: false,
                TagGroup::Label { "Non-selectable removable" }
                TagGroup::List {
                    TagGroup::Empty { "No tags" }
                    TagGroup::Item { index: 0usize, value: "alpha", "alpha" RemoveButton {} }
                    TagGroup::Item { index: 1usize, value: "beta", "beta" RemoveButton {} }
                    TagGroup::Item { index: 2usize, value: "gamma", "gamma" RemoveButton {} }
                }
            }

            TagGroup::Multi {
                "data-testid": "tag-group-mixed-removable",
                values: mixed_values_signal,
                on_values_change: move |values| mixed_values.set(values),
                TagGroup::Label { "Mixed removable" }
                TagGroup::List {
                    TagGroup::Empty { "No tags" }
                    TagGroup::Item { index: 0usize, value: "bug", "bug" RemoveButton {} }
                    TagGroup::Item { index: 1usize, value: "core", "core" RemoveButton {} }
                    TagGroup::Item { index: 2usize, value: "desktop", "desktop" }
                    TagGroup::Item { index: 3usize, value: "feature", disabled: true, "feature" RemoveButton {} }
                }
            }
        }
    }
}
