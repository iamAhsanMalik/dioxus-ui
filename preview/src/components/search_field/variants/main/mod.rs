use dioxus::prelude::*;
use dioxus_components::SearchField;

const INDEX: &[(&str, &str)] = &[
    ("Accordion", "Disclosure"),
    ("AudioPlayer", "Media"),
    ("DataGrid", "Data"),
    ("Markdown", "Media"),
    ("NumberField", "Forms"),
    ("PdfViewer", "Media"),
    ("QrCode", "Utilities"),
    ("SearchField", "Forms"),
    ("Sound", "Feedback"),
    ("VideoPlayer", "Media"),
];

#[component]
pub fn Demo() -> Element {
    let mut query = use_signal(String::new);

    let matches: Vec<(&str, &str)> = INDEX
        .iter()
        .copied()
        .filter(|(name, cat)| {
            let q = query().trim().to_lowercase();
            q.is_empty()
                || name.to_lowercase().contains(&q)
                || cat.to_lowercase().contains(&q)
        })
        .take(5)
        .collect();

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Component Index Search" }
                span { class: "text-xs text-foreground-subtle",
                    "Filter primitives by component name or category."
                }
            }
            SearchField::Root {
                value: Some(query()),
                on_value_change: move |v| query.set(v),
                SearchField::Control {
                    SearchField::Input { placeholder: "Search components..." }
                    SearchField::Clear {}
                }
            }
            ul { class: "flex flex-col divide-y divide-border rounded-lg border border-border bg-surface text-sm",
                if matches.is_empty() {
                    li { class: "px-3 py-2 text-xs text-foreground-subtle", "No matching components." }
                } else {
                    for (name, cat) in matches {
                        li {
                            key: "{name}",
                            class: "flex items-center justify-between px-3 py-2",
                            span { class: "font-medium text-foreground", "{name}" }
                            span { class: "text-xs text-foreground-subtle", "{cat}" }
                        }
                    }
                }
            }
        }
    }
}
