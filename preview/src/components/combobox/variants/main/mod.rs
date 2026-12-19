use dioxus::prelude::*;
use dioxus_components::Combobox;
use dioxus_components::combobox::Combobox;

#[component]
pub fn Demo() -> Element {
    let mut query = use_signal(String::new);
    let frameworks: &[(&str, &str)] = &[
        ("next", "Next.js"),
        ("svelte", "SvelteKit"),
        ("nuxt", "Nuxt.js"),
        ("remix", "Remix"),
        ("astro", "Astro"),
        ("solid", "SolidStart"),
        ("dioxus", "Dioxus"),
    ];

    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Framework" }
                span { class: "text-xs text-foreground-subtle",
                    "Type to filter or use Arrow keys to select."
                }
            }
            Combobox::Root::<String> {
                query: Some(query()),
                on_query_change: move |next| query.set(next),
                placeholder: "Select framework...",
                aria_label: "Select framework",
                list_aria_label: "Frameworks",
                Combobox::Empty { "No framework found." }
                for (i , (value , label)) in frameworks.iter().enumerate() {
                    Combobox::Option::<String> {
                        index: i,
                        value: value.to_string(),
                        text_value: label.to_string(),
                        {*label}
                    }
                }
            }
        }
    }
}
