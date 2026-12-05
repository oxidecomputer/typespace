#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct Allowed(::std::string::String);
impl ::std::ops::Deref for Allowed {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Allowed> for ::std::string::String {
    fn from(value: Allowed) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Allowed {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if !["tomax".to_string(), "xamot".to_string()].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for Allowed {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<::std::string::String>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
impl ::schemars1::JsonSchema for Allowed {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("Allowed")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = <::std::string::String as ::schemars1::JsonSchema>::json_schema(
            g,
        );
        schema
            .insert(
                "enum".to_string(),
                ::serde_json::Value::Array(
                    [
                        ::serde_json::Value::String("tomax".to_string()),
                        ::serde_json::Value::String("xamot".to_string()),
                    ]
                        .into_iter()
                        .collect(),
                ),
            );
        schema
    }
}
#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct Denied(::std::string::String);
impl ::std::ops::Deref for Denied {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Denied> for ::std::string::String {
    fn from(value: Denied) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Denied {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ["zartan".to_string()].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for Denied {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<::std::string::String>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
impl ::schemars1::JsonSchema for Denied {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("Denied")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = <::std::string::String as ::schemars1::JsonSchema>::json_schema(
            g,
        );
        schema
            .insert(
                "not".to_string(),
                ::serde_json::Value::Object(
                    ::serde_json::Map::from_iter([
                        (
                            "enum".to_string(),
                            ::serde_json::Value::Array(
                                [::serde_json::Value::String("zartan".to_string())]
                                    .into_iter()
                                    .collect(),
                            ),
                        ),
                    ]),
                ),
            );
        schema
    }
}
/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
