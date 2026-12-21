//! A keyboard-complete, multi-question form with one answer-array contract.

use nsh_core::Checked;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};

const ROOT: &str = "flex w-full min-w-0 flex-col border-l-2 border-l-primary bg-card font-mono \
    text-foreground";
const HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2";
const STEP: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums text-accent-foreground";
const PROGRESS: &str = "shrink-0 font-mono text-[11px] tracking-normal text-muted-foreground";
const TITLE: &str = "min-w-0 flex-1 basis-48 font-mono text-[13px] font-bold text-foreground";
const BODY: &str = "flex min-w-0 flex-col gap-2 p-3";
const DESC: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const OPTIONS: &str = "flex min-w-0 flex-col gap-1";
const OPTION: &str = "flex min-h-7 min-w-0 cursor-pointer flex-row items-center gap-2 \
    border border-transparent px-1.5 py-1 text-left font-mono text-[13px] text-foreground \
    hover:border-border hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground disabled:border-border";
const OPTION_SELECTED: &str = "border-l-2 border-l-primary bg-secondary text-foreground";
const OPTION_OFF: &str = "bg-muted text-muted-foreground";
const MARK: &str = "min-w-6 shrink-0 whitespace-nowrap font-mono text-[13px] font-bold \
    text-muted-foreground";
const MARK_SELECTED: &str = "min-w-6 shrink-0 whitespace-nowrap font-mono text-[13px] font-bold \
    text-accent-foreground";
const OPTION_TEXT: &str = "min-w-0 flex-1 truncate";
const OPTION_DESC: &str = "min-w-0 truncate font-mono text-[11px] text-muted-foreground";
const FIELD: &str = "h-9 w-full border border-input bg-card px-2.5 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring \
    disabled:bg-muted disabled:text-muted-foreground disabled:border-border";
const ERROR: &str = "flex min-w-0 flex-row items-center gap-1.5 border-l-2 border-l-destructive \
    bg-background px-2 py-1.5 font-mono text-[11px] font-bold text-destructive";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center justify-between gap-2 \
    px-3 py-2";
const LEFT: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const RIGHT: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const HINT: &str = "flex min-w-0 flex-row flex-wrap items-center gap-1.5 font-mono \
    text-[11px] text-muted-foreground";
const SUBMITTING: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const ANSWERED: &str = "flex min-w-0 flex-col";
const ANSWER_ROW: &str = "flex min-w-0 flex-row items-start gap-2 px-3 py-2 font-mono text-[13px]";
const ANSWER_DONE: &str = "min-w-6 shrink-0 whitespace-nowrap font-bold text-accent-foreground";
const ANSWER_TITLE: &str = "min-w-0 flex-1 truncate text-foreground";
const ANSWER_VALUE: &str = "min-w-0 shrink-0 max-w-[50%] truncate text-muted-foreground";
const KEY_HINT: &str = "border border-border px-1 font-mono text-[11px] font-bold \
    text-muted-foreground";

/// The kind of answer a question expects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum QuestionKind {
    /// One choice.
    #[default]
    Single,
    /// Any number of choices.
    Multiple,
    /// A binary yes/no choice.
    YesNo,
    /// Free-form text.
    Text,
}

/// One selectable answer.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct QuestionChoice {
    /// Stable choice identifier returned in answers.
    pub id: SharedString,
    /// Visible choice text.
    pub label: SharedString,
    /// Optional supporting copy.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
}

impl QuestionChoice {
    /// A choice with an id and label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
        }
    }

    /// Adds supporting text under the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// One prompt in a [`QuestionForm`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct QuestionItem {
    /// Stable question identifier.
    pub id: SharedString,
    /// The question text.
    pub title: SharedString,
    /// Optional contextual explanation.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// What kind of answer is expected.
    #[prop(default)]
    pub kind: QuestionKind,
    /// Choices for single, multiple and yes/no questions.
    #[prop(default)]
    pub options: Vec<QuestionChoice>,
    /// An answer is required before continuing.
    #[prop(default = true)]
    pub required: bool,
    /// Placeholder for text questions.
    #[prop(skip_none)]
    pub placeholder: Option<SharedString>,
}

impl QuestionItem {
    /// A single-choice question.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        kind: QuestionKind,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            kind,
            options: Vec::new(),
            required: true,
            placeholder: None,
        }
    }

    /// Adds selectable choices.
    pub fn options(mut self, options: impl IntoIterator<Item = QuestionChoice>) -> Self {
        self.options.extend(options);
        self
    }

    /// Adds explanatory text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Allows the question to be left unanswered.
    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }
}

/// The uniform answer shape returned for every question kind.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct QuestionAnswer {
    /// Which question this answers.
    pub question_id: SharedString,
    /// Selected choice ids; zero items for text answers.
    #[prop(default)]
    pub values: Vec<SharedString>,
    /// Free-form text, when the question expects it.
    #[prop(skip_none)]
    pub text: Option<SharedString>,
}

impl QuestionAnswer {
    /// An option answer.
    pub fn choices(question_id: impl Into<SharedString>, values: Vec<SharedString>) -> Self {
        Self {
            question_id: question_id.into(),
            values,
            text: None,
        }
    }

    /// A free-form text answer.
    pub fn text(question_id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            question_id: question_id.into(),
            values: Vec::new(),
            text: Some(text.into()),
        }
    }
}

/// Props for [`QuestionForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionFormProps {
    /// Questions in presentation order.
    #[prop(default)]
    pub questions: Prop<Vec<QuestionItem>>,
    /// Controlled answers.
    pub value: Prop<Option<Vec<QuestionAnswer>>>,
    /// Initial answers.
    #[prop(default)]
    pub default_value: Prop<Vec<QuestionAnswer>>,
    /// Controlled current question index.
    pub step: Prop<Option<u32>>,
    /// Initial question index.
    #[prop(default)]
    pub default_step: Prop<u32>,
    /// A submission is in flight.
    #[prop(default)]
    pub submitting: Prop<bool>,
    /// Answers have been submitted and are shown read-only.
    #[prop(default)]
    pub answered: Prop<bool>,
    /// Blocks all editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// App-supplied validation message.
    pub invalid_reason: Prop<Option<SharedString>>,
    /// Shows the `n/m` progress header.
    #[prop(default = true)]
    pub show_progress: Prop<bool>,
    /// Offers the skip action.
    #[prop(default = true)]
    pub allow_skip: Prop<bool>,
    /// Offers the cancel action.
    #[prop(default = true)]
    pub allow_cancel: Prop<bool>,
    /// Next action copy.
    pub next_label: Prop<Option<SharedString>>,
    /// Previous action copy.
    pub previous_label: Prop<Option<SharedString>>,
    /// Final submit action copy.
    pub submit_label: Prop<Option<SharedString>>,
    /// Skip action copy.
    pub skip_label: Prop<Option<SharedString>>,
    /// Cancel action copy.
    pub cancel_label: Prop<Option<SharedString>>,
    /// Spoken name for the form.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`QuestionForm`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionFormEvent {
    /// Answers changed, including selection and free text.
    #[args(answers)]
    Change(Vec<QuestionAnswer>),
    /// The current question changed.
    #[args(step)]
    StepChange(u32),
    /// The completed answer array was submitted.
    #[args(answers)]
    Submit(Vec<QuestionAnswer>),
    /// The current question was skipped.
    #[args(answers)]
    Skip(Vec<QuestionAnswer>),
    /// The form was cancelled.
    Cancel,
}

fn choices(question: &QuestionItem) -> Vec<QuestionChoice> {
    match question.kind {
        QuestionKind::YesNo if question.options.is_empty() => vec![
            QuestionChoice::new("yes", "Yes"),
            QuestionChoice::new("no", "No"),
        ],
        _ => question.options.clone(),
    }
}

fn find_answer<'a>(answers: &'a [QuestionAnswer], id: &str) -> Option<&'a QuestionAnswer> {
    answers
        .iter()
        .find(|answer| answer.question_id.as_str() == id)
}

fn answer_selected(answer: Option<&QuestionAnswer>, choice: &str) -> bool {
    answer.is_some_and(|answer| answer.values.iter().any(|value| value.as_str() == choice))
}

fn is_answered(question: &QuestionItem, answers: &[QuestionAnswer]) -> bool {
    if !question.required {
        return true;
    }
    let Some(answer) = find_answer(answers, question.id.as_str()) else {
        return false;
    };
    if question.kind == QuestionKind::Text {
        answer
            .text
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty())
    } else {
        !answer.values.is_empty()
    }
}

fn set_choice(
    mut answers: Vec<QuestionAnswer>,
    question: &QuestionItem,
    choice: &str,
    selected: bool,
) -> Vec<QuestionAnswer> {
    let at = answers
        .iter()
        .position(|answer| answer.question_id == question.id);
    let mut next = match at {
        Some(index) => answers.remove(index),
        None => QuestionAnswer {
            question_id: question.id.clone(),
            values: Vec::new(),
            text: None,
        },
    };
    match question.kind {
        QuestionKind::Multiple => {
            next.values.retain(|value| value.as_str() != choice);
            if selected {
                next.values.push(SharedString::from(choice.to_owned()));
            }
        }
        _ if selected => {
            next.values = vec![SharedString::from(choice.to_owned())];
        }
        _ => {}
    }
    answers.push(next);
    answers
}

fn set_text_answer(
    mut answers: Vec<QuestionAnswer>,
    question: &QuestionItem,
    text: SharedString,
) -> Vec<QuestionAnswer> {
    let next = QuestionAnswer {
        text: (!text.trim().is_empty()).then_some(text),
        ..QuestionAnswer::default()
    };
    if let Some(index) = answers
        .iter()
        .position(|answer| answer.question_id == question.id)
    {
        answers[index].text = next.text;
    } else {
        answers.push(QuestionAnswer {
            question_id: question.id.clone(),
            ..next
        });
    }
    answers
}

fn normalized_answers(
    questions: &[QuestionItem],
    answers: &[QuestionAnswer],
) -> Vec<QuestionAnswer> {
    questions
        .iter()
        .filter_map(|question| {
            find_answer(answers, question.id.as_str()).map(|answer| QuestionAnswer {
                question_id: question.id.clone(),
                values: answer.values.clone(),
                text: answer.text.clone(),
            })
        })
        .collect()
}

fn answer_label(question: &QuestionItem, answers: &[QuestionAnswer]) -> String {
    let Some(answer) = find_answer(answers, question.id.as_str()) else {
        return "—".to_owned();
    };
    if question.kind == QuestionKind::Text {
        return answer
            .text
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or("—")
            .to_owned();
    }
    let list = choices(question);
    let labels: Vec<&str> = answer
        .values
        .iter()
        .map(|value| {
            list.iter()
                .find(|choice| choice.id == *value)
                .map_or(value.as_str(), |choice| choice.label.as_str())
        })
        .collect();
    if labels.is_empty() {
        "—".to_owned()
    } else {
        labels.join(", ")
    }
}

fn progress_marks(total: usize, current: usize) -> String {
    (0..total)
        .map(|index| if index == current { "■" } else { "□" })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A stepper question form with radio/checkbox characters and one answer array.
#[component]
pub fn QuestionForm(props: QuestionFormProps, cx: Scope<QuestionFormEvent>) -> impl IntoElement {
    let initial_answers = props
        .value
        .get_untracked()
        .unwrap_or_else(|| props.default_value.get_untracked());
    let answers = signal(initial_answers);
    effect(move || {
        if let Some(value) = props.value.get() {
            untracked(|| answers.set(value));
        }
    });
    let own_step = signal(props.default_step.get_untracked());
    let step = computed(move || {
        let count = props.questions.get().len().max(1) as u32;
        props
            .step
            .get()
            .unwrap_or_else(|| own_step.get())
            .min(count.saturating_sub(1))
    });
    let validation = signal(None::<SharedString>);

    let commit_answers = std::rc::Rc::new(move |next: Vec<QuestionAnswer>| {
        untracked(|| answers.set(next.clone()));
        cx.emit(QuestionFormEvent::Change(next));
    });
    let set_step = std::rc::Rc::new(move |next: u32| {
        let count = props.questions.get_untracked().len() as u32;
        let next = next.min(count.saturating_sub(1));
        if props.step.get_untracked().is_none() {
            untracked(|| own_step.set(next));
        }
        untracked(|| validation.set(None));
        cx.emit(QuestionFormEvent::StepChange(next));
    });
    let step_for_primary = set_step.clone();
    let primary = std::rc::Rc::new(move || {
        let questions = props.questions.get_untracked();
        if questions.is_empty() {
            return;
        }
        let at = step.get_untracked() as usize;
        let Some(question) = questions.get(at) else {
            return;
        };
        let current_answers = answers.get_untracked();
        if !is_answered(question, &current_answers) {
            let message = format!("Answer {} before continuing.", question.title);
            untracked(|| validation.set(Some(SharedString::from(message))));
            return;
        }
        if at + 1 < questions.len() {
            step_for_primary((at + 1) as u32);
            return;
        }
        if let Some((index, missing)) = questions
            .iter()
            .enumerate()
            .find(|(_, item)| !is_answered(item, &current_answers))
        {
            let message = format!("Answer {} before submitting.", missing.title);
            untracked(|| validation.set(Some(SharedString::from(message))));
            step_for_primary(index as u32);
            return;
        }
        untracked(|| validation.set(None));
        cx.emit(QuestionFormEvent::Submit(normalized_answers(
            &questions,
            &current_answers,
        )));
    });

    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "Escape" && props.allow_cancel.get_untracked() {
                cx.emit(QuestionFormEvent::Cancel);
            }
        })
        .child(dynamic(move || {
            let questions = props.questions.get();
            if questions.is_empty() {
                return Some(
                    view()
                        .app_class(Some(SharedString::from(BODY)))
                        .child(
                            text("No questions to answer.")
                                .app_class(Some(SharedString::from(DESC))),
                        )
                        .into_element(),
                );
            }
            if props.answered.get() {
                let answers_now = answers.get();
                let mut summary = view()
                    .role(AccessibilityRole::Status)
                    .app_class(Some(SharedString::from(ANSWERED)));
                for question in questions {
                    summary = summary.child(
                        view()
                            .app_class(Some(SharedString::from(ANSWER_ROW)))
                            .child(text("[x]").app_class(Some(SharedString::from(ANSWER_DONE))))
                            .child(
                                text(question.title.clone())
                                    .app_class(Some(SharedString::from(ANSWER_TITLE))),
                            )
                            .child(
                                text(answer_label(&question, &answers_now))
                                    .app_class(Some(SharedString::from(ANSWER_VALUE))),
                            ),
                    );
                }
                return Some(summary.into_element());
            }
            let at = step.get() as usize;
            let current = questions.get(at).cloned().unwrap_or_default();
            let total = questions.len();
            let progress = if props.show_progress.get() {
                format!("Question {}/{}", at + 1, total)
            } else {
                String::new()
            };
            let header = view()
                .role(AccessibilityRole::Header)
                .app_class(Some(SharedString::from(HEADER)))
                .child(text(progress).app_class(Some(SharedString::from(STEP))))
                .child(
                    text(progress_marks(total, at))
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(PROGRESS))),
                )
                .child(text(current.title.clone()).app_class(Some(SharedString::from(TITLE))));
            Some(header.into_element())
        }))
        .child({
            let primary_for_body = primary.clone();
            dynamic(move || {
                let questions = props.questions.get();
                if questions.is_empty() || props.answered.get() {
                    return None;
                }
                let at = step.get() as usize;
                let current = questions.get(at).cloned()?;
                let disabled = props.disabled.get() || props.submitting.get();
                let mut body = view().app_class(Some(SharedString::from(BODY)));
                if let Some(description) = current.description.clone() {
                    body = body.child(text(description).app_class(Some(SharedString::from(DESC))));
                }
                match current.kind {
                    QuestionKind::Text => {
                        let question = current.clone();
                        let question_for_value = current.clone();
                        let commit = commit_answers.clone();
                        let submit = primary_for_body.clone();
                        let autofocus = !disabled;
                        body = body.child(
                            nsh_base::input()
                                .value(move || {
                                    find_answer(&answers.get(), question_for_value.id.as_str())
                                        .and_then(|answer| answer.text.clone())
                                        .unwrap_or_default()
                                        .to_string()
                                })
                                .placeholder(move || {
                                    current
                                        .placeholder
                                        .as_ref()
                                        .map_or_else(String::new, ToString::to_string)
                                })
                                .disabled(disabled)
                                .auto_focus(autofocus)
                                .label(current.title.clone())
                                .app_class(Some(SharedString::from(FIELD)))
                                .on_change(move |text: &str| {
                                    let next = set_text_answer(
                                        answers.get_untracked(),
                                        &question,
                                        SharedString::from(text.to_owned()),
                                    );
                                    commit(next);
                                })
                                .on_submit(move |_: &str| submit()),
                        );
                    }
                    kind => {
                        let current_answer =
                            find_answer(&answers.get(), current.id.as_str()).cloned();
                        let options = choices(&current);
                        let selected = current_answer;
                        let mut list = view().app_class(Some(SharedString::from(OPTIONS)));
                        for (index, option) in options.iter().enumerate() {
                            let id = option.id.clone();
                            let selected_now =
                                answer_selected(selected.as_ref(), option.id.as_str());
                            let question_for_select = current.clone();
                            let question_for_keys = current.clone();
                            let commit_select = commit_answers.clone();
                            let commit_key = commit_answers.clone();
                            let primary_select = primary_for_body.clone();
                            let is_current = true;
                            let multiple = kind == QuestionKind::Multiple;
                            let mark = if multiple {
                                if selected_now { "[x]" } else { "[ ]" }
                            } else if selected_now {
                                "(•)"
                            } else {
                                "( )"
                            };
                            let item = view()
                                .role(if multiple {
                                    AccessibilityRole::Checkbox
                                } else {
                                    AccessibilityRole::Radio
                                })
                                .label(option.label.clone())
                                .disabled(disabled)
                                .focusable(!disabled)
                                .accessibility_state(move || AccessibilityState {
                                    checked: Some(if multiple {
                                        if selected_now {
                                            Checked::True
                                        } else {
                                            Checked::False
                                        }
                                    } else if selected_now {
                                        Checked::True
                                    } else {
                                        Checked::False
                                    }),
                                    disabled,
                                    ..AccessibilityState::default()
                                })
                                .app_class(move || {
                                    Some(cn([
                                        OPTION,
                                        if selected_now { OPTION_SELECTED } else { "" },
                                        if disabled { OPTION_OFF } else { "" },
                                    ]))
                                })
                                .on_press(move |_: &()| {
                                    if disabled {
                                        return;
                                    }
                                    let next_selected = if multiple {
                                        !answer_selected(
                                            find_answer(
                                                &answers.get_untracked(),
                                                question_for_select.id.as_str(),
                                            ),
                                            id.as_str(),
                                        )
                                    } else {
                                        true
                                    };
                                    let next = set_choice(
                                        answers.get_untracked(),
                                        &question_for_select,
                                        id.as_str(),
                                        next_selected,
                                    );
                                    commit_select(next);
                                    untracked(|| validation.set(None));
                                })
                                .on_key_down(move |event: &KeyEvent| {
                                    if event.is_composing || disabled {
                                        return;
                                    }
                                    if event.key.as_str() == "Enter" {
                                        if is_answered(&question_for_keys, &answers.get_untracked())
                                        {
                                            primary_select();
                                        }
                                        return;
                                    }
                                    let Some(digit) = event.key.as_str().parse::<usize>().ok()
                                    else {
                                        return;
                                    };
                                    if digit == 0 {
                                        return;
                                    }
                                    let list = choices(&question_for_keys);
                                    if let Some(target) = list.get(digit - 1) {
                                        let next = set_choice(
                                            answers.get_untracked(),
                                            &question_for_keys,
                                            target.id.as_str(),
                                            true,
                                        );
                                        commit_key(next);
                                        untracked(|| validation.set(None));
                                    }
                                })
                                .child(text(mark).app_class(Some(SharedString::from(
                                    if selected_now { MARK_SELECTED } else { MARK },
                                ))))
                                .child(
                                    view()
                                        .flex_col()
                                        .min_w_0()
                                        .flex_1()
                                        .child(
                                            text(option.label.clone())
                                                .app_class(Some(SharedString::from(OPTION_TEXT))),
                                        )
                                        .child(dynamic({
                                            let description = option.description.clone();
                                            move || {
                                                description.clone().map(|description| {
                                                    text(description).app_class(Some(
                                                        SharedString::from(OPTION_DESC),
                                                    ))
                                                })
                                            }
                                        })),
                                );
                            list = list.child(item);
                        }
                        body = body.child(list);
                    }
                }
                let message = validation.get().or_else(|| props.invalid_reason.get());
                if let Some(message) = message {
                    body = body.child(
                        view()
                            .role(AccessibilityRole::Alert)
                            .app_class(Some(SharedString::from(ERROR)))
                            .child(text(format!("[!] {message}"))),
                    );
                }
                Some(body.into_element())
            })
        })
        .child({
            let primary_for_footer = primary.clone();
            dynamic(move || {
                if props.answered.get() || props.questions.get().is_empty() {
                    return None;
                }
                let total = props.questions.get().len() as u32;
                let at = step.get();
                let question = props.questions.get().get(at as usize).cloned();
                let disabled = props.disabled.get();
                let submitting = props.submitting.get();
                let multi_count = question.as_ref().map_or(0, |question| {
                    if question.kind != QuestionKind::Multiple {
                        return 0;
                    }
                    find_answer(&answers.get(), question.id.as_str())
                        .map_or(0, |answer| answer.values.len())
                });
                let next_label = if at + 1 >= total {
                    props
                        .submit_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Submit answers"))
                } else {
                    props.next_label.get().unwrap_or_else(|| {
                        SharedString::from(if multi_count > 0 {
                            format!("Next ({multi_count})")
                        } else {
                            "Next question".to_owned()
                        })
                    })
                };
                let mut left = view().app_class(Some(SharedString::from(LEFT)));
                if props.allow_cancel.get() {
                    let label = props
                        .cancel_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Cancel"));
                    left = left.child(
                        button()
                            .label(Some(label))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .disabled(disabled)
                            .on_press(move || cx.emit(QuestionFormEvent::Cancel)),
                    );
                }
                if at > 0 {
                    let label = props
                        .previous_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Previous"));
                    let step_back = set_step.clone();
                    left = left.child(
                        button()
                            .label(Some(label))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .disabled(disabled || submitting)
                            .on_press(move || step_back(at.saturating_sub(1))),
                    );
                }
                let mut right = view().app_class(Some(SharedString::from(RIGHT)));
                if props.allow_skip.get() {
                    let label = props
                        .skip_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Skip"));
                    let skip_answers = answers;
                    let next_step = set_step.clone();
                    right = right.child(
                        button()
                            .label(Some(label))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .disabled(disabled || submitting)
                            .on_press(move || {
                                cx.emit(QuestionFormEvent::Skip(skip_answers.get_untracked()));
                                if at + 1 < total {
                                    next_step(at + 1);
                                }
                            }),
                    );
                }
                if submitting {
                    right = right.child(
                        text("⠋ Submitting").app_class(Some(SharedString::from(SUBMITTING))),
                    );
                }
                let submit_primary = primary_for_footer.clone();
                right = right.child(
                    button()
                        .label(Some(next_label))
                        .variant(ButtonVariant::Default)
                        .size(ButtonSize::Xs)
                        .loading(submitting)
                        .disabled(disabled || submitting)
                        .on_press(move || submit_primary()),
                );
                Some(
                    view()
                        .app_class(Some(SharedString::from(FOOTER)))
                        .child(left)
                        .child(
                            view()
                                .app_class(Some(SharedString::from(HINT)))
                                .child(text("1–9").app_class(Some(SharedString::from(KEY_HINT))))
                                .child(text(" select · Enter next · Esc cancel")),
                        )
                        .child(right)
                        .into_element(),
                )
            })
        })
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<QuestionForm>();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Vec<QuestionItem>, Vec<QuestionAnswer>) {
        let question = QuestionItem::new("mode", "Choose mode", QuestionKind::Single).options([
            QuestionChoice::new("quick", "Quick"),
            QuestionChoice::new("careful", "Careful"),
        ]);
        let answers = set_choice(Vec::new(), &question, "careful", true);
        (vec![question], answers)
    }

    #[test]
    fn single_choice_replaces_the_previous_choice() {
        let (questions, mut answers) = sample();
        answers = set_choice(answers, &questions[0], "quick", true);
        assert_eq!(answers[0].values, vec![SharedString::from("quick")]);
    }

    #[test]
    fn multiple_choice_toggles_without_reordering_others() {
        let question = QuestionItem::new("checks", "Checks", QuestionKind::Multiple).options([
            QuestionChoice::new("lint", "Lint"),
            QuestionChoice::new("test", "Test"),
        ]);
        let mut answers = set_choice(Vec::new(), &question, "lint", true);
        answers = set_choice(answers, &question, "test", true);
        answers = set_choice(answers, &question, "lint", false);
        assert_eq!(answers[0].values, vec![SharedString::from("test")]);
    }

    #[test]
    fn answers_are_normalized_to_question_order() {
        let questions = vec![
            QuestionItem::new("a", "First", QuestionKind::Text),
            QuestionItem::new("b", "Second", QuestionKind::Text),
        ];
        let answers = vec![
            QuestionAnswer::text("b", "two"),
            QuestionAnswer::text("a", "one"),
        ];
        let normalized = normalized_answers(&questions, &answers);
        assert_eq!(normalized[0].question_id.as_str(), "a");
        assert_eq!(normalized[1].question_id.as_str(), "b");
    }

    #[test]
    fn required_text_needs_non_whitespace() {
        let question = QuestionItem::new("note", "Note", QuestionKind::Text);
        let empty = set_text_answer(Vec::new(), &question, SharedString::from("   "));
        assert!(!is_answered(&question, &empty));
        let filled = set_text_answer(Vec::new(), &question, SharedString::from("ready"));
        assert!(is_answered(&question, &filled));
    }

    #[test]
    fn progress_uses_square_marks_and_step_count() {
        assert_eq!(progress_marks(3, 1), "□ ■ □");
        assert_eq!(progress_marks(1, 0), "■");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            HEADER,
            STEP,
            PROGRESS,
            TITLE,
            BODY,
            DESC,
            OPTIONS,
            OPTION,
            OPTION_SELECTED,
            OPTION_OFF,
            MARK,
            MARK_SELECTED,
            OPTION_TEXT,
            OPTION_DESC,
            FIELD,
            ERROR,
            FOOTER,
            LEFT,
            RIGHT,
            HINT,
            SUBMITTING,
            ANSWERED,
            ANSWER_ROW,
            ANSWER_DONE,
            ANSWER_TITLE,
            ANSWER_VALUE,
            KEY_HINT,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
