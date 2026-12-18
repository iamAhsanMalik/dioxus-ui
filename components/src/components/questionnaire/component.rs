use dioxus::prelude::*;
pub use dioxus_primitives::Questionnaire::QuestionnaireAnswers;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Questionnaire as QuestionnairePrimitive,
};

#[css_module("/src/components/questionnaire/style.css")]
pub struct Styles;

#[component]
pub fn Questionnaire(mut props: QuestionnairePrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_questionnaire
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Root(props)
}

#[component]
pub fn QuestionnaireHeader(mut props: QuestionnairePrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_questionnaire_header
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Header(props)
}

#[component]
pub fn QuestionnaireTitle(mut props: QuestionnairePrimitive::TitleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(h3 {
            class: Styles::dx_questionnaire_title
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Title(props)
}

#[component]
pub fn QuestionnaireDescription(mut props: QuestionnairePrimitive::DescriptionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(p {
            class: Styles::dx_questionnaire_description
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Description(props)
}

#[component]
pub fn QuestionnaireProgress(mut props: QuestionnairePrimitive::ProgressProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_questionnaire_progress
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Progress(props)
}

#[component]
pub fn QuestionnaireStep(mut props: QuestionnairePrimitive::StepProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_questionnaire_step
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Step(props)
}

#[component]
pub fn QuestionnaireQuestion(mut props: QuestionnairePrimitive::QuestionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_questionnaire_question
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Question(props)
}

#[component]
pub fn QuestionnaireOption(mut props: QuestionnairePrimitive::OptionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_questionnaire_option
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Option(props)
}

#[component]
pub fn QuestionnaireNavigation(mut props: QuestionnairePrimitive::NavigationProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_questionnaire_navigation
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Navigation(props)
}

#[component]
pub fn QuestionnairePrev(mut props: QuestionnairePrimitive::PrevProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_questionnaire_button
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Prev(props)
}

#[component]
pub fn QuestionnaireNext(mut props: QuestionnairePrimitive::NextProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_questionnaire_button_primary
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Next(props)
}

#[component]
pub fn QuestionnaireSubmit(mut props: QuestionnairePrimitive::SubmitProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_questionnaire_button_primary
        }),
        props.attributes,
    ]);
    QuestionnairePrimitive::Submit(props)
}
