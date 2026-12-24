use derive_more::derive::{Display, Error};
use serde::{Deserialize, Serialize};
use url::Url;

use super::spec_extensions;
use crate::Map;

/// Error raised when contact info contains an email field which is not a valid email.
#[derive(Debug, Display, Error)]
#[display("Email address is not valid")]
#[non_exhaustive]
pub struct InvalidEmail;

/// Contact information for the exposed API.
///
/// See <https://spec.openapis.org/oas/v3.1.1#contact-object>.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "deser-0_10", derive(deser::Serialize, deser::Deserialize), deser(as = deser_serde::Serde))]
pub struct Contact {
    /// Identifying name of the contact person/organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// URL pointing to the contact information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<Url>,

    /// Email address of the contact person/organization.
    ///
    /// Use [`validate_email()`](Self::validate_email) after deserializing to check that email
    /// address provided is valid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,

    /// Specification extensions.
    ///
    /// Only "x-" prefixed keys are collected, and the prefix is stripped.
    ///
    /// See <https://spec.openapis.org/oas/v3.1.1#specification-extensions>.
    #[serde(flatten, with = "spec_extensions")]
    pub extensions: Map<String, serde_json::Value>,
}

impl Contact {
    /// Validates email address field.
    pub fn validate_email(&self) -> Result<(), InvalidEmail> {
        let Some(email) = &self.email else {
            return Ok(());
        };

        if email.contains("@") {
            Ok(())
        } else {
            Err(InvalidEmail)
        }
    }
}
