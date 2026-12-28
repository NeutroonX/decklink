//! Why a change was not saved.

use std::{borrow::Cow, collections::BTreeMap};

use loco_rs::Error;
use sea_orm::{ActiveValue, DbErr};
use serde::Serialize;

/// What the owner reads when a field breaks its rule.
pub type Message = &'static str;

#[derive(Debug)]
pub enum Refusal {
    /// Some fields break their rules.
    Invalid(FieldErrors),
    /// The order names other cards than the deck has.
    OtherDeck,
    /// The link was removed in the meantime.
    Gone,
    /// Nothing the owner can help.
    Failed(Error),
}

impl From<FieldErrors> for Refusal {
    fn from(errors: FieldErrors) -> Self {
        Self::Invalid(errors)
    }
}

impl From<DbErr> for Refusal {
    fn from(error: DbErr) -> Self {
        Self::Failed(error.into())
    }
}

/// For the terminal, where a refusal is a line of text.
impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Invalid(errors) => Self::string(&errors.lines()),
            Refusal::OtherDeck => Self::string("The deck has changed."),
            Refusal::Gone => Self::string("The link is gone."),
            Refusal::Failed(error) => error,
        }
    }
}

/// One message for each field that breaks its rule.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct FieldErrors(BTreeMap<Cow<'static, str>, Message>);

impl FieldErrors {
    pub fn of(field: &'static str, message: Message) -> Self {
        Self(BTreeMap::from([(field.into(), message)]))
    }

    pub fn add(&mut self, field: impl Into<Cow<'static, str>>, message: Message) {
        self.0.insert(field.into(), message);
    }

    /// Puts new input through its rule. The checked text goes into the column, a broken rule is
    /// noted here. Without new input the column stays as it is.
    pub fn check(
        &mut self,
        field: &'static str,
        input: Option<&str>,
        rule: fn(&str) -> Result<String, Message>,
        column: &mut ActiveValue<String>,
    ) {
        match input.map(rule) {
            Some(Ok(text)) => *column = ActiveValue::Set(text),
            Some(Err(message)) => self.add(field, message),
            None => {}
        }
    }

    pub fn finish(self) -> Result<(), Self> {
        if self.0.is_empty() { Ok(()) } else { Err(self) }
    }

    fn lines(&self) -> String {
        self.0.values().copied().collect::<Vec<_>>().join("\n")
    }
}

/// The text without the space around it, when it is short enough.
pub fn trimmed(input: &str, longest: usize, too_long: Message) -> Result<String, Message> {
    let text = input.trim();
    if text.chars().count() > longest {
        Err(too_long)
    } else {
        Ok(text.to_string())
    }
}
