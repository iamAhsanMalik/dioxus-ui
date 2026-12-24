use dioxus::prelude::*;
use dioxus_components::list::matches_list_query;
use dioxus_components::List;

struct Entry {
    value: &'static str,
    title: &'static str,
    role: &'static str,
    keywords: &'static str,
    disabled: bool,
}

const ENGINEERS: [Entry; 3] = [
    Entry {
        value: "aria-chen",
        title: "Aria Chen",
        role: "Staff UI Engineer",
        keywords: "accessibility aria rust frontend",
        disabled: false,
    },
    Entry {
        value: "devon-patel",
        title: "Devon Patel",
        role: "Runtime Engineer",
        keywords: "wasm signals performance",
        disabled: false,
    },
    Entry {
        value: "maya-okafor",
        title: "Maya Okafor",
        role: "Design Systems (OOO)",
        keywords: "tokens css themes offline",
        disabled: true,
    },
];

const CHANNELS: [Entry; 2] = [
    Entry {
        value: "chan-a11y",
        title: "#accessibility",
        role: "128 members",
        keywords: "wcag axe playwright audit",
        disabled: false,
    },
    Entry {
        value: "chan-releases",
        title: "#releases",
        role: "42 members",
        keywords: "changelog deploy semver",
        disabled: false,
    },
];

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "aria-chen".to_string());
    let mut query = use_signal(String::new);

    let eng_matches = ENGINEERS
        .iter()
        .filter(|e| matches_list_query(&query(), &format!("{} {}", e.value, e.keywords)))
        .count();
    let chan_matches = CHANNELS
        .iter()
        .filter(|c| matches_list_query(&query(), &format!("{} {}", c.value, c.keywords)))
        .count();

    let selected_meta = ENGINEERS
        .iter()
        .chain(CHANNELS.iter())
        .find(|item| item.value == selected())
        .map(|item| (item.title, item.role))
        .unwrap_or(("None", "Select an item"));

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex flex-wrap items-start justify-between gap-2",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Selection & Metadata" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Sectioned listbox with metadata rows, disabled item, and Empty state."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{eng_matches + chan_matches} visible"
                }
            }

            List::Root {
                id: "w3-list-root",
                default_value: Some("aria-chen".to_string()),
                on_select: move |val: String| selected.set(val),
                List::Search {
                    id: "w3-list-search",
                    placeholder: "Search people or channels...".to_string(),
                    aria_label: "Filter team members and channels".to_string(),
                    oninput: move |evt: FormEvent| query.set(evt.value()),
                }
                List::Content {
                    aria_label: "Directory items".to_string(),
                    if eng_matches > 0 {
                        List::Section { id: "w3-list-engineers".to_string(),
                            List::SectionHeader { "People" }
                            for entry in ENGINEERS {
                                List::Item {
                                    key: "{entry.value}",
                                    value: entry.value.to_string(),
                                    keywords: entry.keywords.to_string(),
                                    disabled: entry.disabled,
                                    div { class: "flex w-full items-center justify-between gap-2",
                                        span { class: "font-medium", "{entry.title}" }
                                        span { class: "text-[11px] text-foreground-muted", "{entry.role}" }
                                    }
                                }
                            }
                            List::SectionFooter { "{eng_matches} matching people" }
                        }
                    }
                    if chan_matches > 0 {
                        List::Section { id: "w3-list-channels".to_string(),
                            List::SectionHeader { "Channels" }
                            for entry in CHANNELS {
                                List::Item {
                                    key: "{entry.value}",
                                    value: entry.value.to_string(),
                                    keywords: entry.keywords.to_string(),
                                    disabled: entry.disabled,
                                    div { class: "flex w-full items-center justify-between gap-2",
                                        span { class: "font-medium", "{entry.title}" }
                                        span { class: "text-[11px] text-foreground-muted", "{entry.role}" }
                                    }
                                }
                            }
                            List::SectionFooter { "{chan_matches} matching channels" }
                        }
                    }
                    if eng_matches == 0 && chan_matches == 0 {
                        List::Empty {
                            "No directory entries match \"{query()}\"."
                        }
                    }
                }
            }

            div { class: "mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2.5 text-xs",
                p {
                    id: "w3-list-selected",
                    class: "font-mono text-foreground-muted",
                    "Selected: {selected_meta.0} ({selected_meta.1})"
                }
            }
        }
    }
}
