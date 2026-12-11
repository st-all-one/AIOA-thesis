//! Erros são dados: código fechado, mensagem, reprodução e dica.
//! Nunca prosa solta — um agente precisa de um próximo comando, não de literatura.

use crate::json::Json;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppError {
    pub code: &'static str,
    pub message: String,
    pub reproduce: String,
    pub hint: Option<String>,
    pub retryable: bool,
}

impl AppError {
    pub fn new(
        code: &'static str,
        message: impl Into<String>,
        reproduce: impl Into<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            reproduce: reproduce.into(),
            hint: None,
            retryable: false,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn invalid(
        message: impl Into<String>,
        reproduce: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self::new("E_INVALID", message, reproduce).with_hint(hint)
    }

    pub fn schema(
        message: impl Into<String>,
        reproduce: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self::new("E_SCHEMA", message, reproduce).with_hint(hint)
    }

    pub fn not_found(
        message: impl Into<String>,
        reproduce: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self::new("E_NOT_FOUND", message, reproduce).with_hint(hint)
    }

    pub fn unmatched(field: &str, value: &str, options: &[String]) -> Self {
        let valid = options.join(",");
        Self::new(
            "E_UNMATCHED",
            format!("unknown {} '{}'; valid: {}", field, value, valid),
            format!("repo run {}={}", field, value),
        )
        .with_hint(format!(
            "choose one of: {}; suggestion: {}",
            valid,
            options.first().cloned().unwrap_or_default()
        ))
    }

    pub fn io(message: impl Into<String>, reproduce: impl Into<String>) -> Self {
        Self::new("E_IO", message, reproduce)
    }

    pub(crate) fn to_json(&self) -> Json {
        let mut value = Json::obj();
        value.push("code", Json::str(self.code));
        value.push("message", Json::str(&self.message));
        value.push("reproduce", Json::str(&self.reproduce));
        match &self.hint {
            Some(hint) => value.push("hint", Json::str(hint)),
            None => value.push("hint", Json::Null),
        }
        value.push("retryable", Json::boolean(self.retryable));
        value
    }
}
