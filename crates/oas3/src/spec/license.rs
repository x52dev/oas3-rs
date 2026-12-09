use serde::{Deserialize, Serialize};
use url::Url;

use super::spec_extensions;
use crate::Map;

/// License information for the exposed API.
///
/// See <https://spec.openapis.org/oas/v3.1.1#license-object>.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "deser-0_10", derive(deser::Serialize, deser::Deserialize), deser(as = deser_serde::Serde))]
pub struct License {
    /// The license name used for the API.
    pub name: String,

    /// An SPDX license expression for the API. The identifier field is mutually exclusive of the url field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,

    /// A URL to the license used for the API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<Url>,

    /// Specification extensions.
    ///
    /// Only "x-" prefixed keys are collected, and the prefix is stripped.
    ///
    /// See <https://spec.openapis.org/oas/v3.1.1#specification-extensions>.
    #[serde(flatten, with = "spec_extensions")]
    pub extensions: Map<String, serde_json::Value>,
}
