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
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Issue Labels" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Select or remove tags using click, Space, or Delete."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    {value().unwrap_or_else(|| "none".to_string())}
                }
            }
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
        }
    }
}
