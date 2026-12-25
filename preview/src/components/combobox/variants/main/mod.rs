use dioxus::prelude::*;
use dioxus_components::Combobox;

#[component]
pub fn Demo() -> Element {
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| Option::<String>::None);
    let frameworks: &[(&str, &str, &str)] = &[
        ("next", "Next.js", "React · Node / Edge"),
        ("svelte", "SvelteKit", "Svelte · Vite"),
        ("nuxt", "Nuxt.js", "Vue · Nitro"),
        ("remix", "Remix", "React · Web Standards"),
        ("astro", "Astro", "Islands · Zero JS"),
        ("solid", "SolidStart", "Solid · Fine-Grained"),
        ("dioxus", "Dioxus", "Rust · Web / Desktop / Mobile"),
    ];

    let active_meta = selected()
        .as_deref()
        .and_then(|val| frameworks.iter().find(|(v, _, _)| *v == val))
        .copied();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 24rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                span { class: "text-sm font-semibold text-foreground", "Framework" }
                span { class: "text-xs text-foreground-subtle",
                    "Type to filter, Arrow keys to navigate, Enter to select."
                }
            }

            // Preserves all 11 Playwright combobox.spec.ts contracts verbatim
            Combobox::Root::<String> {
                query: Some(query()),
                on_query_change: move |next| query.set(next),
                on_value_change: move |next| selected.set(next),
                placeholder: "Select framework...",
                aria_label: "Select framework",
                list_aria_label: "Frameworks",
                Combobox::Empty { "No framework found." }
                for (i, (value, label, _)) in frameworks.iter().enumerate() {
                    Combobox::Option::<String> {
                        index: i,
                        value: value.to_string(),
                        text_value: label.to_string(),
                        {*label}
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "min-height: 2.4rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                if let Some((slug, name, stack)) = active_meta {
                    div { style: "display: flex; flex-direction: column; gap: 0.05rem;",
                        span { class: "text-xs font-semibold text-foreground", "{name}" }
                        span { class: "font-mono text-xs text-foreground-muted", "{stack}" }
                    }
                    span {
                        class: "font-mono text-xs text-foreground-subtle",
                        style: "padding: 0.12rem 0.45rem; border-radius: 0.35rem; border: 1px solid var(--border, #334155);",
                        "{slug}"
                    }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "No framework selected yet."
                    }
                }
            }
        }
    }
}
