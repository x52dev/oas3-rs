use deser::{de::SinkHandle, ser::Emit, Deserialize, Error, Serialize, State};
use deser_serde::Serde;

use super::{encoding::Encoding, *};

macro_rules! impl_deser {
    ($($name:ident $(<$($param:ident),+>)?),+ $(,)?) => {
        $(
            impl<$($($param),+)?> Serialize for $name $(<$($param),+>)?
            where
                Self: serde::Serialize + Sync,
            {
                fn serialize<'a>(value: &'a Self, state: &mut State) -> Result<Emit<'a>, Error> {
                    Serde::serialize(value, state)
                }
            }

            impl<'de $(, $($param),+)?> Deserialize<'de> for $name $(<$($param),+>)?
            where
                Self: serde::Deserialize<'de> + Send,
            {
                fn deserialize_into<'out>(
                    out: &'out mut Option<Self>,
                    state: &mut State,
                ) -> SinkHandle<'out, 'de> {
                    Serde::deserialize_into(out, state)
                }
            }
        )+
    };
}

impl_deser!(
    AuthorizationCodeFlow, BooleanSchema, Callback, ClientCredentialsFlow, Components, Contact,
    Discriminator, Encoding, Example, ExternalDoc, Flows, Header, ImplicitFlow, Info, License,
    Link, Map<K, V>, MediaType, MediaTypeExamples, ObjectOrReference<T>, ObjectSchema, Operation,
    Parameter, ParameterIn, ParameterStyle, PasswordFlow, PathItem, RequestBody, Response, Schema,
    SchemaType, SchemaTypeSet, SecurityRequirement, SecurityScheme, Server, ServerVariable, Spec, Tag,
);

#[cfg(test)]
mod tests {
    use super::Spec;

    #[test]
    fn document_matches_serde() {
        let input = r#"{"openapi":"3.1.1","info":{"title":"test","version":"1"},"paths":{"/z":{},"/a":{}},"components":{"schemas":{"Disabled":false}},"x-extra":{"count":3}}"#;
        let document: Spec = deser_json::from_str(input).unwrap();
        assert_eq!(document, crate::from_json(input).unwrap());

        let output = deser_json::to_string(&document).unwrap();
        assert_eq!(output, serde_json::to_string(&document).unwrap());
    }

    #[test]
    fn rejects_missing_info() {
        assert!(deser_json::from_str::<Spec>(r#"{"openapi":"3.1.1"}"#).is_err());
    }
}
