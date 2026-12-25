use dioxus::prelude::*;
use dioxus_components::search_field::*;

const INDEX: &[(&str, &str, &str)] = &[
    ("Accordion", "Disclosure", "Collapsible sections with smooth height animation"),
    ("AudioPlayer", "Media", "Waveform playback controls and scrub bar"),
    ("DataGrid", "Data", "Virtualized rows, sorting, and sticky headers"),
    ("Markdown", "Media", "GFM rendering with syntax-highlighted blocks"),
    ("NumberField", "Forms", "Formatted numeric input with stepper buttons"),
    ("PdfViewer", "Media", "Multi-page document canvas with zoom controls"),
    ("QrCode", "Utilities", "Dynamic QR matrix, Code128 barcode, and timers"),
    ("SearchField", "Forms", "Scoped search input with shortcuts and spinner"),
    ("Sound", "Feedback", "Web Audio UI feedback cues"),
    ("Toast", "Feedback", "Stacked notifications with progress and actions"),
];

#[component]
pub fn Demo() -> Element {
    let mut query = use_signal(String::new);
    let mut active_scope = use_signal(|| Some("All".to_string()));
    let mut variant = use_signal(|| SearchFieldVariant::Filled);
    let mut scope_style = use_signal(|| ScopeStyle::Pill);
    let mut size = use_signal(|| SearchFieldSize::Md);
    let mut loading = use_signal(|| false);
    let mut selected = use_signal(|| None::<String>);

    let scopes = vec![
        "All".to_string(),
        "Data".to_string(),
        "Forms".to_string(),
        "Media".to_string(),
        "Feedback".to_string(),
    ];

    let matches: Vec<(&str, &str, &str)> = INDEX
        .iter()
        .copied()
        .filter(|(name, cat, desc)| {
            let scope_ok = match active_scope().as_deref() {
                None | Some("All") => true,
                Some(s) => cat.eq_ignore_ascii_case(s),
            };
            let q = query().trim().to_lowercase();
            let query_ok = q.is_empty()
                || name.to_lowercase().contains(&q)
                || cat.to_lowercase().contains(&q)
                || desc.to_lowercase().contains(&q);
            scope_ok && query_ok
        })
        .take(5)
        .collect();

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer; white-space: nowrap;"
        } else {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer; white-space: nowrap;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 38rem; display: flex; flex-direction: column; gap: 1rem;",

            // Header + Controls
            div { style: "display: flex; flex-direction: column; gap: 0.65rem;",
                div { style: "display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0.5rem;",
                    span { class: "text-sm font-semibold text-foreground", "Scoped Search Studio" }
                    button {
                        r#type: "button",
                        style: pill_style(loading()),
                        aria_pressed: if loading() { "true" } else { "false" },
                        onclick: move |_| loading.set(!loading()),
                        if loading() { "Loading: On" } else { "Loading: Off" }
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
                    div { style: "display: flex; align-items: center; gap: 0.3rem; flex-wrap: wrap;",
                        span { class: "text-xs text-foreground-muted", "Variant:" }
                        for (label_text, target) in [
                            ("Default", SearchFieldVariant::Default),
                            ("Outline", SearchFieldVariant::Outline),
                            ("Filled", SearchFieldVariant::Filled),
                            ("Ghost", SearchFieldVariant::Ghost),
                        ] {
                            button {
                                r#type: "button",
                                style: pill_style(variant() == target),
                                onclick: move |_| variant.set(target),
                                "{label_text}"
                            }
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 0.3rem; flex-wrap: wrap;",
                        span { class: "text-xs text-foreground-muted", "Scope:" }
                        for (label_text, target) in [
                            ("Attached", ScopeStyle::Attached),
                            ("Seamless", ScopeStyle::Seamless),
                            ("Pill", ScopeStyle::Pill),
                        ] {
                            button {
                                r#type: "button",
                                style: pill_style(scope_style() == target),
                                onclick: move |_| scope_style.set(target),
                                "{label_text}"
                            }
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 0.3rem;",
                        span { class: "text-xs text-foreground-muted", "Size:" }
                        for (label_text, target) in [
                            ("Sm", SearchFieldSize::Sm),
                            ("Md", SearchFieldSize::Md),
                            ("Lg", SearchFieldSize::Lg),
                        ] {
                            button {
                                r#type: "button",
                                style: pill_style(size() == target),
                                onclick: move |_| size.set(target),
                                "{label_text}"
                            }
                        }
                    }
                }
            }

            // Main SearchField (first <input> is SearchFieldInput for Playwright)
            SearchField {
                variant: variant(),
                size: size(),
                value: Some(query()),
                on_value_change: move |v| query.set(v),
                scope: Some(active_scope()),
                on_scope_change: move |s| active_scope.set(s),
                loading: loading(),
                SearchFieldControl {
                    SearchFieldScopeCombobox { scopes, style: scope_style() }
                    SearchFieldInput { placeholder: "Search components (e.g. DataGrid)...".to_string() }
                    SearchFieldSpinner {}
                    SearchFieldShortcut { "⌘K" }
                    SearchFieldClear {}
                }
            }

            // Fixed-height live filtered result list (zero CLS)
            ul {
                class: "m-0 list-none rounded-lg border border-border bg-surface-subtle p-0 text-sm",
                style: "min-height: 14.5rem; display: flex; flex-direction: column; overflow: hidden;",
                if matches.is_empty() {
                    li {
                        class: "text-xs text-foreground-muted",
                        style: "padding: 1.5rem 1rem; text-align: center;",
                        "No components match your filter."
                    }
                } else {
                    for (name, cat, desc) in matches {
                        li {
                            key: "{name}",
                            style: "border-bottom: 1px solid var(--border, #334155);",
                            button {
                                r#type: "button",
                                class: "w-full text-left hover:bg-surface-hover",
                                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; padding: 0.55rem 0.85rem; background: transparent; border: none; color: inherit; cursor: pointer;",
                                onclick: move |_| selected.set(Some(name.to_string())),
                                div { style: "display: flex; flex-direction: column; gap: 0.1rem; min-width: 0;",
                                    span { class: "text-xs font-semibold text-foreground", "{name}" }
                                    span {
                                        class: "text-xs text-foreground-muted",
                                        style: "white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                                        "{desc}"
                                    }
                                }
                                span {
                                    class: "font-mono text-xs text-foreground-subtle",
                                    style: "padding: 0.1rem 0.45rem; border-radius: 9999px; border: 1px solid var(--border, #334155); white-space: nowrap;",
                                    "{cat}"
                                }
                            }
                        }
                    }
                }
            }

            // Footer status
            div {
                class: "font-mono text-xs text-foreground-muted",
                style: "display: flex; align-items: center; justify-content: space-between; min-height: 1.25rem;",
                span {
                    if let Some(sel) = selected() {
                        "Selected: {sel}"
                    } else {
                        "Click any match to select"
                    }
                }
                span {
                    "Scope: "
                    {active_scope().unwrap_or_else(|| "All".to_string())}
                }
            }
        }
    }
}
