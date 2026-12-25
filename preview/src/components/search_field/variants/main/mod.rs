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
        div { class: "flex w-full max-w-sm flex-col gap-3",
            SearchField::Root {
                value: Some(query()),
                on_value_change: move |v| query.set(v),
                SearchField::Control {
                    SearchField::Input { placeholder: "Search components..." }
                    SearchField::Clear {}
                }
            }
            ul { class: "m-0 flex min-h-44 list-none flex-col divide-y divide-border rounded-lg border border-border bg-surface-subtle p-0 text-sm",
                if matches.is_empty() {
                    li { class: "px-3 py-2.5 text-xs text-foreground-muted", "No matching components." }
                } else {
                    for (name , cat) in matches {
                        li {
                            key: "{name}",
                            class: "flex items-center justify-between px-3 py-2",
                            span { class: "font-medium text-foreground", "{name}" }
                            span { class: "text-xs text-foreground-muted", "{cat}" }
                        }
                    }
                }
            }
        }
    }
}
