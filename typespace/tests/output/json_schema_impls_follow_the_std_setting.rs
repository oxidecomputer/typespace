pub struct Pair(pub String, pub u32);
impl ::schemars::JsonSchema for Pair {
    fn schema_name() -> String {
        "Pair".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let fields = [g.subschema_for::<String>(), g.subschema_for::<u32>()]
            .into_iter()
            .collect();
        ::schemars::schema::SchemaObject {
            metadata: Some(
                Box::new(::schemars::schema::Metadata {
                    title: Some("Pair".to_string()),
                    ..Default::default()
                }),
            ),
            instance_type: Some(
                ::schemars::schema::SingleOrVec::Single(
                    Box::new(::schemars::schema::InstanceType::Array),
                ),
            ),
            array: Some(
                Box::new(::schemars::schema::ArrayValidation {
                    items: Some(::schemars::schema::SingleOrVec::Vec(fields)),
                    min_items: Some(2u32),
                    max_items: Some(2u32),
                    ..Default::default()
                }),
            ),
            ..Default::default()
        }
            .into()
    }
}
pub struct Short(String);
impl ::std::ops::Deref for Short {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Short> for String {
    fn from(value: Short) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<&str> for Short {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        if value.chars().count() > 8usize {
            return Err("longer than 8 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Short {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl ::schemars::JsonSchema for Short {
    fn schema_name() -> String {
        "Short".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let mut schema = <String as ::schemars::JsonSchema>::json_schema(g)
            .into_object();
        schema.string().min_length = Some(1u32);
        schema.string().max_length = Some(8u32);
        schema.into()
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
