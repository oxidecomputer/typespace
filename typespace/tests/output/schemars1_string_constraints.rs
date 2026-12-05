#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct Bounded(::std::string::String);
impl ::std::ops::Deref for Bounded {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Bounded> for ::std::string::String {
    fn from(value: Bounded) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<&str> for Bounded {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 2usize {
            return Err("shorter than 2 characters".into());
        }
        if value.chars().count() > 5usize {
            return Err("longer than 5 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Bounded {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for Bounded {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
impl ::schemars1::JsonSchema for Bounded {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("Bounded")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = <::std::string::String as ::schemars1::JsonSchema>::json_schema(
            g,
        );
        schema
            .insert(
                "minLength".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(2i64)),
            );
        schema
            .insert(
                "maxLength".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(5i64)),
            );
        schema
    }
}
#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct OnePattern(::std::string::String);
impl ::std::ops::Deref for OnePattern {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<OnePattern> for ::std::string::String {
    fn from(value: OnePattern) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<&str> for OnePattern {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::with_flags("^a", "u").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^a\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OnePattern {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for OnePattern {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
impl ::schemars1::JsonSchema for OnePattern {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("OnePattern")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = <::std::string::String as ::schemars1::JsonSchema>::json_schema(
            g,
        );
        schema
            .insert(
                "pattern".to_string(),
                ::serde_json::Value::String("^a".to_string()),
            );
        schema
    }
}
#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct TwoPatterns(::std::string::String);
impl ::std::ops::Deref for TwoPatterns {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TwoPatterns> for ::std::string::String {
    fn from(value: TwoPatterns) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<&str> for TwoPatterns {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
            { ::regress::Regex::with_flags("^a", "u").unwrap() });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"^a\"".into());
            }
        }
        {
            static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
            { ::regress::Regex::with_flags("z$", "u").unwrap() });
            if PATTERN.find(value).is_none() {
                return Err("doesn't match pattern \"z$\"".into());
            }
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TwoPatterns {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for TwoPatterns {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
impl ::schemars1::JsonSchema for TwoPatterns {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("TwoPatterns")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = <::std::string::String as ::schemars1::JsonSchema>::json_schema(
            g,
        );
        schema
            .insert(
                "allOf".to_string(),
                ::serde_json::Value::Array(
                    [
                        ::serde_json::Value::Object(
                            ::serde_json::Map::from_iter([
                                (
                                    "pattern".to_string(),
                                    ::serde_json::Value::String("^a".to_string()),
                                ),
                            ]),
                        ),
                        ::serde_json::Value::Object(
                            ::serde_json::Map::from_iter([
                                (
                                    "pattern".to_string(),
                                    ::serde_json::Value::String("z$".to_string()),
                                ),
                            ]),
                        ),
                    ]
                        .into_iter()
                        .collect(),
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
