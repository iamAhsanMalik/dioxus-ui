use dioxus::prelude::*;
use dioxus_components::tag_group::RemoveButton;
use dioxus_components::TagGroup;

const ALL_LABELS: &[&str] = &["bug", "feature", "core", "desktop", "docs", "performance"];

const ISSUES: &[(&str, &str, &str)] = &[
    ("#184", "Fix QR overlay alignment when barcode is enabled", "bug"),
    ("#192", "Add floating countdown badge to QrCode::Timer", "feature"),
    ("#201", "Prevent closed Combobox popup from inflating height", "core"),
    ("#208", "Keyboard focus ring parity on macOS desktop builds", "desktop"),
    ("#214", "Add interactive live playground examples for Toast", "docs"),
    ("#219", "Eliminate CLS on SplitButton menu disclosure", "performance"),
];

#[component]
pub fn Demo() -> Element {
    let mut visible_labels = use_signal(|| {
        ALL_LABELS
            .iter()
            .map(|s| (*s).to_string())
            .collect::<Vec<_>>()
    });
    let mut selected = use_signal(|| Some("core".to_string()));

    let filtered_issues: Vec<(&str, &str, &str)> = ISSUES
        .iter()
        .copied()
        .filter(|(_, _, tag)| match selected().as_deref() {
            Some(active) => *tag == active,
            None => true,
        })
        .collect();

    let tags = visible_labels().into_iter().enumerate().map(|(index, label)| {
        let label_for_remove = label.clone();
        rsx! {
            TagGroup::Item {
                key: "{label}",
                index,
                value: label.clone(),
                "{label}"
                RemoveButton {
                    onclick: move |evt: MouseEvent| {
                        evt.stop_propagation();
                        visible_labels.write().retain(|item| item != &label_for_remove);
                        if selected().as_deref() == Some(label_for_remove.as_str()) {
                            let next = visible_labels().first().cloned();
                            selected.set(next);
                        }
                    },
                }
            }
        }
    });

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 36rem; display: flex; flex-direction: column; gap: 1rem;",

            // Header
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Issue Label Filter" }
                    span { class: "text-xs text-foreground-subtle",
                        "Select a label to filter issues or dismiss chips to customize your view."
                    }
                }
                if visible_labels().len() < ALL_LABELS.len() {
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle text-xs font-medium text-foreground hover:bg-surface-hover",
                        style: "padding: 0.25rem 0.6rem; cursor: pointer; white-space: nowrap;",
                        onclick: move |_| {
                            visible_labels.set(ALL_LABELS.iter().map(|s| (*s).to_string()).collect());
                            if selected().is_none() {
                                selected.set(Some("core".to_string()));
                            }
                        },
                        "Reset Labels"
                    }
                }
            }

            // Interactive TagGroup
            TagGroup::Root {
                value: Some(selected.into()),
                on_value_change: move |v| selected.set(v),
                allow_empty_selection: true,
                TagGroup::Label { "Active Labels" }
                TagGroup::List {
                    TagGroup::Empty { "All labels dismissed — click Reset Labels to restore." }
                    {tags}
                }
            }

            // Live filtered issue preview (fixed min-height for zero CLS)
            div {
                class: "rounded-lg border border-border bg-surface-subtle",
                style: "min-height: 6.5rem; display: flex; flex-direction: column; justify-content: center; padding: 0.5rem 0.75rem; gap: 0.45rem;",
                if filtered_issues.is_empty() {
                    span { class: "text-xs text-foreground-muted", "No issues match the selected label." }
                } else {
                    for (id, title, tag) in filtered_issues.into_iter().take(3) {
                        div {
                            key: "{id}",
                            style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; font-size: 0.75rem;",
                            div { style: "display: flex; align-items: center; gap: 0.5rem; min-width: 0;",
                                span { class: "font-mono text-foreground-muted", "{id}" }
                                span {
                                    class: "font-medium text-foreground",
                                    style: "white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                                    "{title}"
                                }
                            }
                            span {
                                class: "font-mono text-foreground-subtle",
                                style: "padding: 0.1rem 0.45rem; border-radius: 9999px; border: 1px solid var(--border, #334155); font-size: 0.68rem; white-space: nowrap;",
                                "{tag}"
                            }
                        }
                    }
                }
            }

            // Status footer
            p {
                class: "m-0 font-mono text-xs text-foreground-muted",
                style: "min-height: 1.25rem;",
                "Active filter: "
                {selected().unwrap_or_else(|| "all issues".to_string())}
            }
        }
    }
}
