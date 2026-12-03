pub struct Count(u32);
impl ::std::ops::Deref for Count {
    type Target = u32;
    fn deref(&self) -> &u32 {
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
        Ok(Self(value))
    }
}
impl super::my_schemars::JsonSchema for Count {
    fn schema_name() -> ::std::string::String {
        "Count".to_string()
    }
    fn json_schema(
        g: &mut super::my_schemars::r#gen::SchemaGenerator,
    ) -> super::my_schemars::schema::Schema {
        let mut schema = <u32 as super::my_schemars::JsonSchema>::json_schema(g)
            .into_object();
        schema.number().minimum = ::std::option::Option::Some(5f64);
        schema.number().maximum = ::std::option::Option::Some(100f64);
        schema.into()
    }
}
pub struct Tags(::std::vec::Vec<::std::string::String>);
impl ::std::ops::Deref for Tags {
    type Target = ::std::vec::Vec<::std::string::String>;
    fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Tags> for ::std::vec::Vec<::std::string::String> {
    fn from(value: Tags) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<::std::vec::Vec<::std::string::String>> for Tags {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::vec::Vec<::std::string::String>,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.len() > 3usize {
            return Err("more than 3 items".into());
        }
        if value.is_empty() {
            return Err("at least one item required".into());
        }
        Ok(Self(value))
    }
}
impl super::my_schemars::JsonSchema for Tags {
    fn schema_name() -> ::std::string::String {
        "Tags".to_string()
    }
    fn json_schema(
        g: &mut super::my_schemars::r#gen::SchemaGenerator,
    ) -> super::my_schemars::schema::Schema {
        let mut schema = <::std::vec::Vec<
            ::std::string::String,
        > as super::my_schemars::JsonSchema>::json_schema(g)
            .into_object();
        schema.array().min_items = ::std::option::Option::Some(1u32);
        schema.array().max_items = ::std::option::Option::Some(3u32);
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
