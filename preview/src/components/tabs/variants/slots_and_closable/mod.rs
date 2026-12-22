use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::tabs::*;
use dioxus_icons::lucide::Plus;

#[component]
pub fn Demo() -> Element {
    let mut tabs = use_signal(|| vec![
        ("home".to_string(), "Home".to_string(), true, Some("3".to_string())),
        ("blog".to_string(), "Blog Post".to_string(), false, None),
        ("pricing".to_string(), "Pricing".to_string(), false, Some("Draft".to_string())),
    ]);
    let mut active = use_signal(|| "home".to_string());
    let mut counter = use_signal(|| 1usize);

    rsx! {
        div { style: "width: 100%; max-width: 36rem;",
            Tabs {
                value: active(),
                on_value_change: move |v| active.set(v),
                variant: TabsVariant::Enclosed,
                scrollable: true,
                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    TabList {
                        for (idx, (id, title, pinned, badge)) in tabs.read().clone().into_iter().enumerate() {
                            TabTrigger {
                                key: "{id}",
                                value: id.clone(),
                                index: idx,
                                pinned,
                                badge,
                                closable: !pinned,
                                on_close: Some(Callback::new(move |closed_id: String| {
                                    tabs.write().retain(|t| t.0 != closed_id);
                                    if active() == closed_id {
                                        if let Some(first) = tabs.read().first() {
                                            active.set(first.0.clone());
                                        }
                                    }
                                })),
                                "{title}"
                            }
                        }
                    }
                    TabActions {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconXs,
                            aria_label: "Add tab",
                            onclick: move |_| {
                                let n = counter();
                                counter += 1;
                                let id = format!("tab-{n}");
                                tabs.write().push((id.clone(), format!("Page {n}"), false, None));
                                active.set(id);
                            },
                            Plus { size: "14" }
                        }
                    }
                }
                for (idx, (id, title, _, _)) in tabs.read().clone().into_iter().enumerate() {
                    TabContent { key: "{id}", value: id, index: idx,
                        "Editing {title} — pinned tabs stay locked while dynamic tabs can be closed or added."
                    }
                }
            }
        }
    }
}
