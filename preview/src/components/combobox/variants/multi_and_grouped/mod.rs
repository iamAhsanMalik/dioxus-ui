use dioxus::prelude::*;
use dioxus_components::combobox::{ComboboxActionVariant, ComboboxSize, ComboboxVariant};
use dioxus_components::Combobox;

#[component]
pub fn Demo() -> Element {
    let mut query = use_signal(String::new);
    let mut open = use_signal(|| Some(false));
    let mut selected_tags = use_signal(|| vec!["Rust".to_string(), "Dioxus".to_string()]);
    let mut current_value = use_signal(|| Some("dioxus".to_string()));
    let mut created_items = use_signal(Vec::<String>::new);

    let clear_all = move |_| {
        selected_tags.write().clear();
        current_value.set(None);
        query.set(String::new());
    };

    let mut add_tag = move |label: String| {
        if !selected_tags.read().iter().any(|t| t == &label) {
            selected_tags.write().push(label);
        }
    };

    let languages: &[(&str, &str, &str, &str)] = &[
        ("rust", "Rust", "Systems", "Safe & fast"),
        ("typescript", "TypeScript", "Web", "Typed JS"),
        ("python", "Python", "Data", "ML & scripting"),
    ];
    let frameworks: &[(&str, &str, &str, &str)] = &[
        ("dioxus", "Dioxus", "Fullstack", "Rust UI"),
        ("nextjs", "Next.js", "SSR", "React meta"),
        ("astro", "Astro", "Content", "Zero-JS islands"),
    ];

    let active_tags = selected_tags();
    let extra_items = created_items();
    let filter_label = if query().is_empty() {
        "all items".to_string()
    } else {
        query()
    };

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            style: "min-height: 360px;",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Multi-Tag & Grouped Combobox" }
                span { class: "font-mono text-xs text-foreground-muted",
                    "{active_tags.len()} selected"
                }
            }

            Combobox::Root::<String> {
                value: Some(current_value.into()),
                open,
                query: Some(query()),
                on_query_change: move |next| query.set(next),
                on_open_change: move |next| open.set(Some(next)),
                on_value_change: move |next: Option<String>| {
                    current_value.set(next.clone());
                    if let Some(val) = next {
                        let label = languages
                            .iter()
                            .chain(frameworks.iter())
                            .find(|(v, _, _, _)| *v == val.as_str())
                            .map(|(_, l, _, _)| (*l).to_string())
                            .unwrap_or(val);
                        add_tag(label);
                    }
                },
                placeholder: "Add stack items...",
                aria_label: "Technology stack",
                list_aria_label: "Grouped technologies",
                size: ComboboxSize::Md,
                variant: ComboboxVariant::Outline,
                clearable: true,
                on_clear: clear_all,
                shortcut_key: "⌘K".to_string(),
                full_width: true,
                helper_text: "Pick multiple items across groups or clear all with ×.".to_string(),
                tags: rsx! {
                    for tag in active_tags.iter().cloned() {
                        {
                            let tag_to_remove = tag.clone();
                            rsx! {
                                Combobox::ComboboxTag {
                                    key: "tag-{tag}",
                                    label: tag,
                                    removable: true,
                                    on_remove: move |_| {
                                        selected_tags.write().retain(|t| t != &tag_to_remove);
                                    },
                                }
                            }
                        }
                    }
                },
                header: rsx! {
                    span { class: "text-xs font-medium text-foreground-subtle",
                        "Filter: {filter_label}"
                    }
                },
                footer: rsx! {
                    Combobox::ComboboxFooter {
                        Combobox::ComboboxCreateOption {
                            label: "Add custom tag".to_string(),
                            on_create: move |_| {
                                let name = {
                                    let q = query.read().trim().to_string();
                                    if q.is_empty() {
                                        format!("Custom {}", created_items.read().len() + 1)
                                    } else {
                                        q
                                    }
                                };
                                created_items.write().push(name.clone());
                                add_tag(name);
                                query.set(String::new());
                            },
                        }
                        Combobox::ComboboxFooterRow {
                            Combobox::ComboboxActionButton {
                                variant: ComboboxActionVariant::Ghost,
                                onclick: clear_all,
                                "Clear all"
                            }
                            Combobox::ComboboxActionButton {
                                variant: ComboboxActionVariant::Primary,
                                onclick: move |_| open.set(Some(false)),
                                "Done"
                            }
                        }
                    }
                },
                Combobox::Empty { "No matching technology found." }
                Combobox::ComboboxGroup {
                    Combobox::ComboboxGroupLabel { "Languages" }
                    for (idx, (val, label, badge, desc)) in languages.iter().enumerate() {
                        Combobox::Option::<String> {
                            index: idx,
                            value: (*val).to_string(),
                            text_value: (*label).to_string(),
                            subtitle_badge: (*badge).to_string(),
                            description: (*desc).to_string(),
                            {*label}
                        }
                    }
                }
                Combobox::ComboboxSeparator {}
                Combobox::ComboboxGroup {
                    Combobox::ComboboxGroupLabel { "Frameworks" }
                    for (idx, (val, label, badge, desc)) in frameworks.iter().enumerate() {
                        Combobox::Option::<String> {
                            index: languages.len() + idx,
                            value: (*val).to_string(),
                            text_value: (*label).to_string(),
                            badge: (*badge).to_string(),
                            description: (*desc).to_string(),
                            {*label}
                        }
                    }
                }
                if !extra_items.is_empty() {
                    Combobox::ComboboxSeparator {}
                    Combobox::ComboboxGroup {
                        Combobox::ComboboxGroupLabel { "Custom" }
                        for (idx, item) in extra_items.iter().enumerate() {
                            Combobox::Option::<String> {
                                index: languages.len() + frameworks.len() + idx,
                                value: item.clone(),
                                text_value: item.clone(),
                                {item.clone()}
                            }
                        }
                    }
                }
            }

            div { class: "flex flex-col gap-2 border-t border-border pt-3",
                span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                    "Sizes & States"
                }
                div { class: "flex flex-col gap-2",
                    Combobox::Root::<String> {
                        size: ComboboxSize::Sm,
                        variant: ComboboxVariant::Filled,
                        placeholder: "Compact filled (Sm)...",
                        aria_label: "Compact filled combobox",
                        full_width: true,
                        Combobox::Option::<String> { index: 0usize, value: "alpha".to_string(), "Alpha" }
                    }
                    Combobox::Root::<String> {
                        size: ComboboxSize::Lg,
                        invalid: true,
                        error_message: "Please select at least one environment.".to_string(),
                        placeholder: "Invalid state (Lg)...",
                        aria_label: "Invalid combobox",
                        full_width: true,
                        Combobox::Option::<String> { index: 0usize, value: "prod".to_string(), "Production" }
                    }
                }
            }
        }
    }
}
