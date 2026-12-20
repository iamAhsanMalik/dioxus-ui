use dioxus_components::Combobox;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut show_svelte = use_signal(|| true);
    let mut show_solid = use_signal(|| true);

    rsx! {
        div { style: "display: grid; gap: 0.75rem; max-width: 20rem;",
            div { style: "display: flex; gap: 0.5rem;",
                button {
                    r#type: "button",
                    onpointerdown: move |event| event.prevent_default(),
                    onclick: move |_| show_svelte.toggle(),
                    "Toggle SvelteKit"
                }
                button {
                    r#type: "button",
                    onpointerdown: move |event| event.prevent_default(),
                    onclick: move |_| show_solid.toggle(),
                    "Toggle SolidStart"
                }
            }
            Combobox::Root::<String> {
                placeholder: "Select framework...",
                aria_label: "Dynamic framework",
                list_aria_label: "Dynamic frameworks",
                Combobox::Empty { "No framework found." }
                Combobox::Option::<String> {
                    index: 0usize,
                    value: "next".to_string(),
                    text_value: "Next.js",
                    "Next.js"
                }
                if show_svelte() {
                    Combobox::Option::<String> {
                        index: 1usize,
                        value: "svelte".to_string(),
                        text_value: "SvelteKit",
                        "SvelteKit"
                    }
                }
                if show_solid() {
                    Combobox::Option::<String> {
                        index: 2usize,
                        value: "solid".to_string(),
                        text_value: "SolidStart",
                        "SolidStart"
                    }
                }
                Combobox::Option::<String> {
                    index: 3usize,
                    value: "dioxus".to_string(),
                    text_value: "Dioxus",
                    "Dioxus"
                }
            }
        }
    }
}
