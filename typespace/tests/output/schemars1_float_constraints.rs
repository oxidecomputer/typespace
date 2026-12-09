#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct Closed(f64);
impl ::std::ops::Deref for Closed {
    type Target = f64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Closed> for f64 {
    fn from(value: Closed) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<f64> for Closed {
    type Error = self::error::ConversionError;
    fn try_from(
        value: f64,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.is_nan() {
            return Err("not a number".into());
        }
        if value < -1_f64 {
            return Err("less than -1".into());
        }
        if value > 1_f64 {
            return Err("greater than 1".into());
        }
        let quotient = value / 0.5_f64;
        if (quotient - quotient.round()).abs()
            > quotient.abs().max(1.0) * (4.0 * f64::EPSILON)
        {
            return Err("not a multiple of 0.5".into());
        }
        Ok(Self(value))
    }
}
impl<'de> ::serde::Deserialize<'de> for Closed {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<f64>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
impl ::schemars::JsonSchema for Closed {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("Closed")
    }
    fn json_schema(g: &mut ::schemars::SchemaGenerator) -> ::schemars::Schema {
        let mut schema = <f64 as ::schemars::JsonSchema>::json_schema(g);
        schema
            .insert(
                "minimum".to_string(),
                ::serde_json::Value::Number(
                    ::serde_json::Number::from_f64(-1f64).unwrap(),
                ),
            );
        schema
            .insert(
                "maximum".to_string(),
                ::serde_json::Value::Number(
                    ::serde_json::Number::from_f64(1f64).unwrap(),
                ),
            );
        schema
            .insert(
                "multipleOf".to_string(),
                ::serde_json::Value::Number(
                    ::serde_json::Number::from_f64(0.5f64).unwrap(),
                ),
            );
        schema
    }
}
#[derive(::serde::Serialize)]
#[serde(transparent)]
pub struct Open(f64);
impl ::std::ops::Deref for Open {
    type Target = f64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Open> for f64 {
    fn from(value: Open) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<f64> for Open {
    type Error = self::error::ConversionError;
    fn try_from(
        value: f64,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.is_nan() {
            return Err("not a number".into());
        }
        if value <= 0_f64 {
            return Err("not greater than 0".into());
        }
        if value >= 1_f64 {
            return Err("not less than 1".into());
        }
        Ok(Self(value))
    }
}
impl<'de> ::serde::Deserialize<'de> for Open {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<f64>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
impl ::schemars::JsonSchema for Open {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("Open")
    }
    fn json_schema(g: &mut ::schemars::SchemaGenerator) -> ::schemars::Schema {
        let mut schema = <f64 as ::schemars::JsonSchema>::json_schema(g);
        schema
            .insert(
                "exclusiveMinimum".to_string(),
                ::serde_json::Value::Number(
                    ::serde_json::Number::from_f64(0f64).unwrap(),
                ),
            );
        schema
            .insert(
                "exclusiveMaximum".to_string(),
                ::serde_json::Value::Number(
                    ::serde_json::Number::from_f64(1f64).unwrap(),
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
