use dioxus_components::attachment::{
    AttachmentItem, AttachmentList, AttachmentMeta, AttachmentName, AttachmentPreview,
    AttachmentProgress, AttachmentRemove, AttachmentStatus,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut files = use_signal(|| {
        vec![
            ("architecture.pdf".to_string(), "1.4 MB".to_string(), AttachmentStatus::Ready, 100.0),
            ("recording.mp4".to_string(), "12.8 MB".to_string(), AttachmentStatus::Uploading, 65.0),
        ]
    });

    rsx! {
        div { style: "width: 100%; max-width: 32rem;",
            AttachmentList {
                for (idx, (name, size, status, pct)) in files().into_iter().enumerate() {
                    AttachmentItem {
                        key: "{name}",
                        status,
                        AttachmentPreview { "FILE" }
                        div { style: "display: flex; flex-direction: column; flex: 1; gap: 0.25rem;",
                            AttachmentName { "{name}" }
                            AttachmentMeta { "{size}" }
                            if status == AttachmentStatus::Uploading {
                                AttachmentProgress { value: pct }
                            }
                        }
                        AttachmentRemove {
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
