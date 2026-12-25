use dioxus::prelude::*;
use dioxus_components::questionnaire::QuestionnaireAnswers;
use dioxus_components::Questionnaire;

#[component]
pub fn Demo() -> Element {
    let mut submitted = use_signal(String::new);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.875rem;",
            Questionnaire::Root {
                total_steps: 2usize,
                on_submit: move |answers: QuestionnaireAnswers| {
                    let summary = answers
                        .into_iter()
                        .map(|(k, v)| format!("{k}={}", v.join(",")))
                        .collect::<Vec<_>>()
                        .join(";");
                    submitted.set(summary);
                },
                Questionnaire::Header {
                    Questionnaire::Title { "Workspace Setup" }
                    Questionnaire::Progress {}
                }
                Questionnaire::Description { "Answer two quick questions to tailor your template." }
                Questionnaire::Step {
                    index: 0,
                    question_id: "target".to_string(),
                    Questionnaire::Question { "Primary target platform?" }
                    Questionnaire::Option { value: "web".to_string(), "Web (WASM)" }
                    Questionnaire::Option { value: "desktop".to_string(), "Desktop" }
                }
                Questionnaire::Step {
                    index: 1,
                    question_id: "features".to_string(),
                    multi_select: true,
                    Questionnaire::Question { "Select features to include" }
                    Questionnaire::Option { value: "auth".to_string(), "Authentication" }
                    Questionnaire::Option { value: "charts".to_string(), "Charts" }
                }
                Questionnaire::Navigation {
                    Questionnaire::Prev { "Back" }
                    Questionnaire::Next { "Continue" }
                    Questionnaire::Submit { "Finish" }
                }
            }
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                p {
                    class: "m-0 font-mono text-xs text-foreground-muted",
                    "data-questionnaire-submitted": "{submitted()}",
                    "Submitted: {submitted()}"
                }
                if !submitted().is_empty() {
                    span {
                        class: "rounded-full border border-border bg-surface px-2 py-0.5 font-mono text-[10px] font-medium text-foreground",
                        style: "white-space: nowrap;",
                        "Saved"
                    }
                }
            }
        }
    }
}
