use dioxus::prelude::*;
use dioxus_components::Attachment;
use dioxus_components::attachment::AttachmentStatus;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};

fn default_files() -> Vec<(String, String, AttachmentStatus, f64)> {
    vec![
        (
            "architecture.pdf".to_string(),
            "1.4 MB".to_string(),
            AttachmentStatus::Ready,
            100.0,
        ),
        (
            "recording.mp4".to_string(),
            "12.8 MB".to_string(),
            AttachmentStatus::Uploading,
            65.0,
        ),
    ]
}

#[component]
pub fn Demo() -> Element {
    let mut files = use_signal(default_files);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            div { class: "flex items-center justify-between gap-2",
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    "{files().len()} files"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: files().len() >= 2,
                    onclick: move |_| files.set(default_files()),
                    "Restore"
                }
            }
            div { class: "min-h-36",
                Attachment::List {
                    for (idx , (name , size , status , pct)) in files().into_iter().enumerate() {
                        Attachment::Item { key: "{name}", status,
                            Attachment::Preview { "FILE" }
                            div { class: "flex flex-1 flex-col gap-1",
                                Attachment::Name { "{name}" }
                                Attachment::Meta { "{size}" }
                                if status == AttachmentStatus::Uploading {
                                    Attachment::Progress { value: pct }
                                }
                            }
                            Attachment::Remove {
                                aria_label: format!("Remove {name}"),
                                on_remove: move |_| {
                                    files.with_mut(|list| {
                                        if idx < list.len() {
                                            list.remove(idx);
                                        }
                                    });
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
