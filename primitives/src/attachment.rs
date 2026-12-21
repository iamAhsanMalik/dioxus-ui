//! Headless file/media attachment primitive (`Attachment::List`, `Item`, `Preview`, `Name`,
//! `Meta`, `Progress`, `Remove`) for chat composers and message attachments.

use crate::data_flag;
use dioxus_core::prelude::*;

/// Upload or processing lifecycle status for an attachment [`Item`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttachmentStatus {
    /// Queued locally, not yet uploaded.
    Pending,
    /// Actively uploading.
    Uploading,
    /// Uploaded and ready.
    #[default]
    Ready,
    /// Upload or validation failed.
    Error,
}

impl AttachmentStatus {
    /// Returns the `data-status` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Uploading => "uploading",
            Self::Ready => "ready",
            Self::Error => "error",
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible label for the attachment list.
    #[props(default = "Attachments".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the list container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// [`Item`] children.
    pub children: Element,
}

/// Accessible list container for file/media attachments (`role="list"`).
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Attachment;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Attachment::List {
///             Attachment::Item {
///                 status: Attachment::AttachmentStatus::Ready,
///                 Attachment::Name { "report.pdf" }
///                 Attachment::Meta { "1.2 MB" }
///                 Attachment::Remove {}
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        div {
            role: "list",
            aria_label: "{props.aria_label}",
            "data-attachment-list": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Upload/processing status. Defaults to [`AttachmentStatus::Ready`].
    #[props(default)]
    pub status: ReadSignal<AttachmentStatus>,

    /// Additional HTML attributes applied to the attachment card.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Attachment subcomponents (`Preview`, `Name`, `Meta`, `Progress`, `Remove`).
    pub children: Element,
}

/// Individual attachment item (`role="listitem"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let status = (props.status)();
    rsx! {
        div {
            role: "listitem",
            "data-attachment-item": "",
            "data-status": status.as_str(),
            "data-uploading": data_flag(status == AttachmentStatus::Uploading),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Preview`].
#[derive(Props, Clone, PartialEq)]
pub struct PreviewProps {
    /// Additional HTML attributes applied to the preview container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Thumbnail image or file type icon.
    pub children: Element,
}

/// Thumbnail or icon preview slot inside [`Item`].
#[component]
pub fn Preview(props: PreviewProps) -> Element {
    rsx! {
        div {
            "data-attachment-preview": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Name`].
#[derive(Props, Clone, PartialEq)]
pub struct NameProps {
    /// Additional HTML attributes applied to the filename element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// File display name.
    pub children: Element,
}

/// File display name inside [`Item`].
#[component]
pub fn Name(props: NameProps) -> Element {
    rsx! {
        span {
            "data-attachment-name": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Meta`].
#[derive(Props, Clone, PartialEq)]
pub struct MetaProps {
    /// Additional HTML attributes applied to the metadata element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Metadata such as file size or MIME type.
    pub children: Element,
}

/// Secondary metadata label (e.g., file size or upload status) inside [`Item`].
#[component]
pub fn Meta(props: MetaProps) -> Element {
    rsx! {
        span {
            "data-attachment-meta": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Progress`].
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Upload progress percentage (`0.0..=100.0`).
    pub value: ReadSignal<f64>,

    /// Accessible label for the progress bar.
    #[props(default = "Upload progress".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the progress bar.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Upload progress indicator (`role="progressbar"`).
#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let raw = (props.value)();
    let pct = if raw.is_finite() {
        raw.clamp(0.0, 100.0)
    } else {
        0.0
    };
    let pct_rounded = pct.round() as i64;
    let width_style = format!("width: {pct:.1}%;");

    rsx! {
        div {
            role: "progressbar",
            aria_label: "{props.aria_label}",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{pct_rounded}",
            "data-attachment-progress": "",
            ..props.attributes,
            div {
                "data-attachment-progress-bar": "",
                style: "{width_style}",
            }
        }
    }
}

/// Props for [`Remove`].
#[derive(Props, Clone, PartialEq)]
pub struct RemoveProps {
    /// Whether the remove button is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Accessible label for removing this attachment.
    #[props(default = "Remove attachment".to_string())]
    pub aria_label: String,

    /// Callback invoked when the remove button is clicked.
    #[props(default)]
    pub on_remove: Callback<()>,

    /// Additional HTML attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom button content; defaults to `"×"`.
    #[props(default)]
    pub children: Element,
}

/// Button that removes an attachment [`Item`].
#[component]
pub fn Remove(props: RemoveProps) -> Element {
    let disabled = (props.disabled)();
    let has_custom = props.children != VNode::empty();

    rsx! {
        button {
            r#type: "button",
            disabled,
            aria_label: "{props.aria_label}",
            "data-attachment-remove": "",
            "data-disabled": data_flag(disabled),
            onclick: move |_| {
                if !disabled {
                    props.on_remove.call(());
                }
            },
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                "×"
            }
        }
    }
}
