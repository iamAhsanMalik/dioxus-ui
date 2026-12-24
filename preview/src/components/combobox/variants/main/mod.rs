use dioxus::prelude::*;
use dioxus_components::Combobox;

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
        div { class: "flex w-full max-w-xs flex-col gap-2",
            span { class: "text-sm font-medium text-foreground", "Framework" }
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
