use dioxus::prelude::*;
use dioxus_components::marker::MarkerVariant;
use dioxus_components::Marker;

#[derive(Clone, Copy, PartialEq, Eq)]
enum MarkerFilter {
    All,
    Citations,
    Alerts,
}

struct Annotation {
    id: &'static str,
    badge: &'static str,
    label: &'static str,
    variant: MarkerVariant,
    index: Option<usize>,
    interactive: bool,
    group: MarkerFilter,
    note: &'static str,
}

const ANNOTATIONS: [Annotation; 6] = [
    Annotation {
        id: "citation-1",
        badge: "1",
        label: "RFC-084",
        variant: MarkerVariant::Citation,
        index: Some(1),
        interactive: true,
        group: MarkerFilter::Citations,
        note: "Primary design spec covering keyboard navigation and focus restoration.",
    },
    Annotation {
        id: "highlight-1",
        badge: "H",
        label: "Zero-eval",
        variant: MarkerVariant::Highlight,
        index: Some(2),
        interactive: true,
        group: MarkerFilter::Citations,
        note: "Highlighted architectural constraint enforced across all Dioxus primitives.",
    },
    Annotation {
        id: "info-1",
        badge: "i",
        label: "SSR Ready",
        variant: MarkerVariant::Info,
        index: None,
        interactive: false,
        group: MarkerFilter::Citations,
        note: "Static informational pill rendered as a non-interactive span.",
    },
    Annotation {
        id: "success-1",
        badge: "OK",
        label: "WCAG AA",
        variant: MarkerVariant::Success,
        index: None,
        interactive: true,
        group: MarkerFilter::Alerts,
        note: "Verified contrast, landmark labeling, and accessible name parity.",
    },
    Annotation {
        id: "warning-1",
        badge: "!",
        label: "Draft API",
        variant: MarkerVariant::Warning,
        index: Some(3),
        interactive: true,
        group: MarkerFilter::Alerts,
        note: "Signal ergonomics may tighten before the next minor release.",
    },
    Annotation {
        id: "error-1",
        badge: "x",
        label: "Deprecated",
        variant: MarkerVariant::Error,
        index: None,
        interactive: false,
        group: MarkerFilter::Alerts,
        note: "Legacy static marker flagging an outdated prop pattern.",
    },
];

#[component]
pub fn Demo() -> Element {
    let mut filter = use_signal(|| MarkerFilter::All);
    let mut selected_id = use_signal(|| "citation-1");

    let selected = ANNOTATIONS
        .iter()
        .find(|item| item.id == selected_id())
        .unwrap_or(&ANNOTATIONS[0]);

    let visible: Vec<&Annotation> = ANNOTATIONS
        .iter()
        .filter(|item| filter() == MarkerFilter::All || item.group == filter())
        .collect();

    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Highlights & Annotations" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "All six MarkerVariant styles with interactive citation pills and static badges."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{visible.len()} shown"
                }
            }

            div { class: "mb-3 flex flex-wrap gap-1.5",
                for (label, target) in [
                    ("All", MarkerFilter::All),
                    ("Citations", MarkerFilter::Citations),
                    ("Alerts", MarkerFilter::Alerts),
                ] {
                    button {
                        key: "{label}",
                        r#type: "button",
                        class: "rounded-md border border-border px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        style: if filter() == target {
                            "background-color: var(--dx-color-surface-subtle, rgba(128,128,128,0.14)); font-weight: 600;"
                        } else {
                            ""
                        },
                        onclick: move |_| filter.set(target),
                        "{label}"
                    }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                p { class: "mb-3 text-xs leading-relaxed text-foreground",
                    "The release pipeline validates accessibility and zero-eval rendering across every primitive before promotion."
                }
                div {
                    id: "w3-marker-group",
                    class: "flex flex-wrap items-center gap-2",
                    for item in visible {
                        Marker::Root {
                            key: "{item.id}",
                            variant: item.variant,
                            index: item.index,
                            interactive: item.interactive,
                            onclick: move |_| {
                                if item.interactive {
                                    selected_id.set(item.id);
                                }
                            },
                            Marker::Icon { "*" }
                            Marker::Badge { "{item.badge}" }
                            Marker::Label { "{item.label}" }
                        }
                    }
                }
            }

            div {
                id: "w3-marker-inspector",
                class: "mt-3 rounded-lg border border-border p-3 text-xs",
                p { class: "font-semibold text-foreground", "Selected: {selected.label}" }
                p { class: "mt-1 text-foreground-muted", "{selected.note}" }
            }
        }
    }
}
