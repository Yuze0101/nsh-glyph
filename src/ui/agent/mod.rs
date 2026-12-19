//! Agent-run interaction pieces: references, queues, decisions and run feedback.

use nsh_core::prelude::*;

pub mod attachment_strip;
pub mod checklist;
pub mod decision_card;
pub mod elapsed_timer;
pub mod error_state;
pub mod list_picker;
pub mod notice_banner;
pub mod question_form;
pub mod queue_list;
pub mod reconnect_bar;
pub mod ref_chip;
pub mod review_file_list;
pub mod secret_field;
pub mod shimmer_label;

pub use attachment_strip::{
    AttachmentItem, AttachmentItemState, AttachmentKind, AttachmentStrip, AttachmentStripElement,
    AttachmentStripEvent, AttachmentStripProps, format_attachment_bytes,
};
pub use checklist::{
    Checklist, ChecklistElement, ChecklistEvent, ChecklistItem, ChecklistProps, ChecklistStatus,
};
pub use decision_card::{
    DecisionCard, DecisionCardElement, DecisionCardEvent, DecisionCardProps, DecisionOption,
    DecisionOptionKind, DecisionStatus, DecisionTone,
};
pub use elapsed_timer::{ElapsedTimer, ElapsedTimerElement, ElapsedTimerProps};
pub use error_state::{
    ErrorState, ErrorStateElement, ErrorStateEvent, ErrorStateProps, ErrorTone, redact_secrets,
};
pub use list_picker::{
    ListPicker, ListPickerElement, ListPickerEvent, ListPickerItem, ListPickerProps,
};
pub use notice_banner::{
    NoticeAction, NoticeBanner, NoticeBannerElement, NoticeBannerEvent, NoticeBannerProps,
    NoticeTone,
};
pub use question_form::{
    QuestionAnswer, QuestionChoice, QuestionForm, QuestionFormElement, QuestionFormEvent,
    QuestionFormProps, QuestionItem, QuestionKind,
};
pub use queue_list::{QueueItem, QueueList, QueueListElement, QueueListEvent, QueueListProps};
pub use reconnect_bar::{
    ReconnectBar, ReconnectBarElement, ReconnectBarEvent, ReconnectBarProps, ReconnectState,
};
pub use ref_chip::{RefChip, RefChipElement, RefChipEvent, RefChipKind, RefChipProps};
pub use review_file_list::{
    ReviewFile, ReviewFileFilter, ReviewFileList, ReviewFileListElement, ReviewFileListEvent,
    ReviewFileListProps, ReviewFileStatus,
};
pub use secret_field::{
    SecretField, SecretFieldElement, SecretFieldEvent, SecretFieldProps, SecretFieldStatus,
};
pub use shimmer_label::{ShimmerLabel, ShimmerLabelElement, ShimmerLabelProps, ShimmerState};

/// A plain-text reference such as `@src/main.ts#20-45`.
pub fn ref_chip(label: impl Into<SharedString>) -> RefChipElement {
    ref_chip::ref_chip().label(Some(label.into()))
}

/// A compact inline status banner.
pub fn notice_banner(title: impl Into<SharedString>) -> NoticeBannerElement {
    notice_banner::notice_banner().title(Some(title.into()))
}

/// An elapsed-time readout.
pub fn elapsed_timer() -> ElapsedTimerElement {
    elapsed_timer::elapsed_timer()
}

/// A stepped activity label.
pub fn shimmer_label(label: impl Into<SharedString>) -> ShimmerLabelElement {
    shimmer_label::shimmer_label().label(label.into())
}

/// A connection recovery bar.
pub fn reconnect_bar() -> ReconnectBarElement {
    reconnect_bar::reconnect_bar()
}

/// A staged attachment strip.
pub fn attachment_strip() -> AttachmentStripElement {
    attachment_strip::attachment_strip()
}

/// A task checklist.
pub fn checklist() -> ChecklistElement {
    checklist::checklist()
}

/// A safe-default decision card.
pub fn decision_card() -> DecisionCardElement {
    decision_card::decision_card()
}

/// An error state with a retry and sanitized details.
pub fn error_state() -> ErrorStateElement {
    error_state::error_state()
}

/// A searchable list picker.
pub fn list_picker() -> ListPickerElement {
    list_picker::list_picker()
}

/// A multi-step question form.
pub fn question_form() -> QuestionFormElement {
    question_form::question_form()
}

/// A queued follow-up list.
pub fn queue_list() -> QueueListElement {
    queue_list::queue_list()
}

/// A changed-file review list.
pub fn review_file_list() -> ReviewFileListElement {
    review_file_list::review_file_list()
}

/// A masked credential field.
pub fn secret_field() -> SecretFieldElement {
    secret_field::secret_field()
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    attachment_strip::register(registry);
    checklist::register(registry);
    decision_card::register(registry);
    elapsed_timer::register(registry);
    error_state::register(registry);
    list_picker::register(registry);
    notice_banner::register(registry);
    question_form::register(registry);
    queue_list::register(registry);
    reconnect_bar::register(registry);
    ref_chip::register(registry);
    review_file_list::register(registry);
    secret_field::register(registry);
    shimmer_label::register(registry);
}
