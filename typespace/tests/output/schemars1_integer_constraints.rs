#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct Count(u32);
impl ::std::ops::Deref for Count {
    type Target = u32;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Count> for u32 {
    fn from(value: Count) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<u32> for Count {
    type Error = self::error::ConversionError;
    fn try_from(
        value: u32,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value < 5_u32 {
            return Err("less than 5".into());
        }
        if value > 100_u32 {
            return Err("greater than 100".into());
        }
        if value % 5_u32 != 0_u32 {
            return Err("not a multiple of 5".into());
        }
        Ok(Self(value))
    }
}
impl<'de> ::serde::Deserialize<'de> for Count {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<u32>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
impl ::schemars::JsonSchema for Count {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("Count")
    }
    fn json_schema(g: &mut ::schemars::SchemaGenerator) -> ::schemars::Schema {
        let mut schema = <u32 as ::schemars::JsonSchema>::json_schema(g);
        schema
            .insert(
                "minimum".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(5i64)),
            );
        schema
            .insert(
                "maximum".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(100i64)),
            );
        schema
            .insert(
                "multipleOf".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(5i64)),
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
