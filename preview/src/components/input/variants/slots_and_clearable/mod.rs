use dioxus::prelude::*;
use dioxus_components::input::*;
use dioxus_icons::lucide::Search;

#[component]
pub fn Demo() -> Element {
    let mut query = use_signal(|| "dioxus-ui".to_string());
    let mut domain = use_signal(|| "ahsan".to_string());

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.85rem; width: 100%; max-width: 28rem;",
            Input {
                value: query(),
                oninput: move |e: FormEvent| query.set(e.value()),
                clearable: true,
                on_clear: Some(EventHandler::new(move |_| query.set(String::new()))),
                placeholder: "Search components...",
                aria_label: "Search components",
                leading: rsx! { Search { size: "15" } },
            }
            Input {
                value: domain(),
                oninput: move |e: FormEvent| domain.set(e.value()),
                placeholder: "username",
                aria_label: "Workspace subdomain",
                leading: rsx! { span { style: "font-size: 0.8rem; color: var(--secondary-color-5);", "https://" } },
                trailing: rsx! { span { style: "font-size: 0.8rem; color: var(--secondary-color-5);", ".selfima.com" } },
            }
        }
    }
}
