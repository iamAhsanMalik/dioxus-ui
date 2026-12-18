use dioxus::prelude::*;
use dioxus_primitives::Toast;
use std::time::Duration;

#[css_module("/src/components/toast/style.css")]
pub struct Styles;

#[component]
fn StyledToast(props: Toast::RootProps) -> Element {
    rsx! {
        Toast::Root {
            id: props.id,
            index: props.index,
            title: props.title,
            description: props.description,
            toast_type: props.toast_type,
            on_close: props.on_close,
            permanent: props.permanent,
            duration: props.duration,
            class: Styles::dx_toast,
            attributes: props.attributes,
            ToastContent {
                ToastTitle {}
                ToastDescription {}
            }
            ToastCloseButton {}
        }
    }
}

#[component]
fn ToastContent(props: Toast::ContentProps) -> Element {
    rsx! {
        Toast::Content {
            class: Styles::dx_toast_content,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
fn ToastTitle(props: Toast::TitleProps) -> Element {
    rsx! {
        Toast::Title {
            class: Styles::dx_toast_title,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
fn ToastDescription(props: Toast::DescriptionProps) -> Element {
    rsx! {
        Toast::Description {
            class: Styles::dx_toast_description,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
fn ToastCloseButton(props: Toast::CloseProps) -> Element {
    rsx! {
        Toast::Close {
            class: Styles::dx_toast_close,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
pub fn ToastProvider(
    #[props(default = ReadSignal::new(Signal::new(Some(Duration::from_secs(5)))))]
    default_duration: ReadSignal<Option<Duration>>,
    #[props(default = ReadSignal::new(Signal::new(10)))] max_toasts: ReadSignal<usize>,
    #[props(default)] render_toast: Option<Callback<Toast::RootProps, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let render_toast = render_toast
        .unwrap_or_else(|| Callback::new(|p: Toast::RootProps| rsx! { StyledToast { ..p } }));

    rsx! {
        Toast::Provider {
            class: Styles::dx_toast_container,
            default_duration,
            max_toasts,
            render_toast,
            attributes,
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus_primitives::Toast::{use_toast, ToastOptions};

    #[component]
    fn TriggerToast() -> Element {
        let toast_api = use_toast();
        use_hook(move || {
            toast_api.success(
                "Saved".to_string(),
                ToastOptions::new()
                    .description("Everything synced")
                    .permanent(true),
            );
        });

        rsx! {}
    }

    #[test]
    fn styled_toast_preserves_primitive_fallback_children() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                ToastProvider {
                    TriggerToast {}
                }
            }
        });
        dom.rebuild_in_place();
        dom.mark_all_dirty();
        dom.render_immediate_to_vec();
        let html = dioxus_ssr::render(&dom);

        assert!(html.contains("Saved"));
        assert!(html.contains("Everything synced"));
        assert!(html.contains('\u{00d7}') || html.contains("&#215;") || html.contains("&times;"));
    }
}
