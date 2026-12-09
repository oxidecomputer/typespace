#[derive(::serde::Deserialize, ::serde::Serialize, Debug, PartialEq)]
pub struct Default {
    #[serde(default = "defaults::default_u64::<u32, 3>")]
    pub level: u32,
}
impl Default {
    pub fn builder() -> builder::Default {
        ::std::default::Default::default()
    }
}
impl ::std::default::Default for Default {
    fn default() -> Self {
        Self {
            level: defaults::default_u64::<u32, 3>(),
        }
    }
}
#[derive(::serde::Deserialize, ::serde::Serialize, Debug, Default, PartialEq)]
pub struct Widget {
    #[serde(default, skip_serializing_if = "::std::string::String::is_empty")]
    pub name: ::std::string::String,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<u32>,
}
impl Widget {
    pub fn builder() -> builder::Widget {
        ::std::default::Default::default()
    }
}
/// Types for composing complex structures.
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Default {
        level: ::std::result::Result<u32, ::std::string::String>,
    }
    impl ::std::default::Default for Default {
        fn default() -> Self {
            Self {
                level: Ok(super::defaults::default_u64::<u32, 3>()),
            }
        }
    }
    impl Default {
        pub fn level<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<u32>,
            T::Error: ::std::fmt::Display,
        {
            self.level = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for level: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Default> for super::Default {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Default,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { level: value.level? })
        }
    }
    impl ::std::convert::From<super::Default> for Default {
        fn from(value: super::Default) -> Self {
            Self { level: Ok(value.level) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Widget {
        name: ::std::result::Result<::std::string::String, ::std::string::String>,
        size: ::std::result::Result<::std::option::Option<u32>, ::std::string::String>,
    }
    impl ::std::default::Default for Widget {
        fn default() -> Self {
            Self {
                name: Ok(::std::default::Default::default()),
                size: Ok(::std::default::Default::default()),
            }
        }
    }
    impl Widget {
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
        pub fn size<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<u32>>,
            T::Error: ::std::fmt::Display,
        {
            self.size = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for size: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Widget> for super::Widget {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Widget,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                name: value.name?,
                size: value.size?,
            })
        }
    }
    impl ::std::convert::From<super::Widget> for Widget {
        fn from(value: super::Widget) -> Self {
            Self {
                name: Ok(value.name),
                size: Ok(value.size),
            }
        }
    }
}
/// Generation of default values for serde.
pub mod defaults {
    pub(super) fn default_u64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<u64>,
        <T as ::std::convert::TryFrom<u64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(V).unwrap()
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
