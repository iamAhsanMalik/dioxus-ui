use dioxus::prelude::*;

#[css_module("/src/components/form/style.css")]
pub struct Styles;

/// Props for [`Form`].
#[derive(Props, Clone, PartialEq)]
pub struct FormProps {
    /// Disable native browser constraint validation when using custom validation.
    #[props(default)]
    pub novalidate: ReadSignal<bool>,

    /// Optional form-level submit handler.
    #[props(default)]
    pub onsubmit: EventHandler<FormEvent>,

    /// Additional HTML attributes applied to the `<form>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Form fields and action buttons.
    pub children: Element,
}

/// Accessible styled `<form>` container.
#[component]
pub fn Form(props: FormProps) -> Element {
    rsx! {
        form {
            class: Styles::dx_form,
            novalidate: (props.novalidate)(),
            onsubmit: move |evt| props.onsubmit.call(evt),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`FormField`].
#[derive(Props, Clone, PartialEq)]
pub struct FormFieldProps {
    /// Marks the field group as invalid for styling hooks.
    #[props(default)]
    pub invalid: ReadSignal<bool>,

    /// Additional HTML attributes applied to the wrapper `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Label, control, and helper/error message children.
    pub children: Element,
}

/// Layout wrapper for a single form control and its label/message.
#[component]
pub fn FormField(props: FormFieldProps) -> Element {
    let invalid = (props.invalid)();
    rsx! {
        div {
            class: Styles::dx_form_field,
            "data-invalid": if invalid { "true" } else { "false" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`FormActions`].
#[derive(Props, Clone, PartialEq)]
pub struct FormActionsProps {
    /// Additional HTML attributes applied to the action bar `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Submit/reset/cancel action buttons.
    pub children: Element,
}

/// Aligned action row for form submit and secondary buttons.
#[component]
pub fn FormActions(props: FormActionsProps) -> Element {
    rsx! {
        div {
            class: Styles::dx_form_actions,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`FormMessage`].
#[derive(Props, Clone, PartialEq)]
pub struct FormMessageProps {
    /// When `true`, styles the message as an error and announces it via `role="alert"`.
    #[props(default)]
    pub error: ReadSignal<bool>,

    /// Additional HTML attributes applied to the `<p>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Helper or validation error message content.
    pub children: Element,
}

/// Helper or validation message displayed inside a [`Form`] or [`FormField`].
#[component]
pub fn FormMessage(props: FormMessageProps) -> Element {
    let is_error = (props.error)();
    let class = if is_error {
        format!(
            "{} {}",
            Styles::dx_form_message,
            Styles::dx_form_message_error
        )
    } else {
        Styles::dx_form_message.to_string()
    };

    rsx! {
        p {
            class,
            role: is_error.then_some("alert"),
            "data-error": if is_error { "true" } else { "false" },
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_components_render_via_ssr() {
        #[component]
        fn App() -> Element {
            rsx! {
                Form { novalidate: true,
                    FormField { invalid: true,
                        label { r#for: "email", "Email" }
                        input { id: "email", r#type: "email" }
                        FormMessage { error: true, "Please enter a valid email." }
                    }
                    FormActions {
                        button { r#type: "submit", "Save" }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("<form"), "expected <form> element: {html}");
        assert!(
            html.contains(r#"data-invalid="true""#),
            "expected invalid state: {html}"
        );
        assert!(
            html.contains(r#"role="alert""#),
            "expected alert role on error message: {html}"
        );
        assert!(
            html.contains("Please enter a valid email."),
            "expected message text: {html}"
        );
    }
}
