use dioxus::prelude::*;
use dioxus_components::button::*;
use dioxus_icons::lucide::ChevronDown;

#[component]
pub fn Demo() -> Element {
    let mut selected_view = use_signal(|| "Grid");
    let mut split_open = use_signal(|| false);
    let mut last_action = use_signal(|| "Ready".to_string());

    rsx! {
        div { style: "display: flex; width: 100%; max-width: 28rem; flex-direction: column; gap: 1.25rem; align-items: flex-start;",
            div { style: "display: flex; flex-direction: column; gap: 0.4rem; align-items: flex-start;",
                span { style: "font-size: 0.78rem; color: var(--secondary-color-5);",
                    "Attached horizontal ButtonGroup"
                }
                ButtonGroup {
                    orientation: ButtonGroupOrientation::Horizontal,
                    attached: true,
                    for label in ["Grid", "List", "Board"] {
                        Button {
                            variant: if selected_view() == label { ButtonVariant::Primary } else { ButtonVariant::Outline },
                            size: ButtonSize::Sm,
                            onclick: move |_| selected_view.set(label),
                            "{label}"
                        }
                    }
                }
            }

            div { style: "display: flex; width: 100%; flex-wrap: wrap; align-items: flex-start; gap: 1.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.4rem; align-items: flex-start;",
                    span { style: "font-size: 0.78rem; color: var(--secondary-color-5);",
                        "Vertical ButtonGroup"
                    }
                    ButtonGroup {
                        orientation: ButtonGroupOrientation::Vertical,
                        attached: true,
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| last_action.set("Zoom In".into()),
                            "Zoom In"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| last_action.set("Reset 100%".into()),
                            "100%"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| last_action.set("Zoom Out".into()),
                            "Zoom Out"
                        }
                    }
                }

                div { style: "display: flex; min-width: 15.5rem; flex-direction: column; gap: 0.4rem; align-items: flex-start;",
                    span { style: "font-size: 0.78rem; color: var(--secondary-color-5); white-space: nowrap;",
                        "SplitButton ({last_action})"
                    }
                    div { style: "position: relative; display: inline-flex;",
                        SplitButton {
                            variant: ButtonVariant::Primary,
                            expanded: split_open(),
                            trigger_aria_label: "More publish actions".to_string(),
                            trigger_icon: Some(rsx! { ChevronDown { size: "14" } }),
                            on_action: move |_| last_action.set("Published now".into()),
                            on_toggle: move |_| split_open.toggle(),
                            "Publish"
                        }
                        if split_open() {
                            div {
                                role: "menu",
                                style: "position: absolute; top: calc(100% + 0.35rem); left: 0; z-index: 20; min-width: 11.5rem; display: flex; flex-direction: column; gap: 0.25rem; padding: 0.35rem; border: 1px solid var(--primary-color-6); border-radius: 0.5rem; background: var(--primary-color-1); box-shadow: 0 12px 28px rgb(0 0 0 / 28%);",
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| {
                                        last_action.set("Scheduled for tomorrow".into());
                                        split_open.set(false);
                                    },
                                    "Schedule publish..."
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| {
                                        last_action.set("Saved as draft".into());
                                        split_open.set(false);
                                    },
                                    "Save as draft"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
