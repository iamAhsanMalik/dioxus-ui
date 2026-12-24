use dioxus::prelude::*;
use dioxus_components::TagGroup;
use dioxus_components::tag_group::RemoveButton;

#[component]
pub fn Demo() -> Element {
    let labels = ["bug", "feature", "core", "desktop", "example", "duplicate"];
    let tags = labels.iter().enumerate().map(|(index, &t)| {
        rsx! {
            TagGroup::Item { index, value: t,
                "{t}"
                RemoveButton {}
            }
        }
    });

    let mut value = use_signal(|| Some("core".to_string()));

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            TagGroup::Root {
                value: Some(value.into()),
                on_value_change: move |v| value.set(v),
                allow_empty_selection: false,
                TagGroup::Label { "Labels" }
                TagGroup::List {
                    TagGroup::Empty { "No tags" }
                    {tags}
                }
            }
            p { class: "m-0 h-5 font-mono text-xs text-foreground-muted",
                "Selected: "
                {value().unwrap_or_else(|| "none".to_string())}
            }
        }
    }
}
