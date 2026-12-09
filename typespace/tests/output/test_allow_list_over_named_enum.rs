#[derive(::serde::Deserialize, ::serde::Serialize, Debug, PartialEq)]
pub enum Mode {
    #[serde(rename = "system")]
    System,
    #[serde(rename = "local")]
    Local,
    #[serde(rename = "remote")]
    Remote,
}
#[derive(::serde::Serialize, Debug, PartialEq)]
#[serde(transparent)]
pub struct Nginx(Mode);
impl ::std::ops::Deref for Nginx {
    type Target = Mode;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Nginx> for Mode {
    fn from(value: Nginx) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<Mode> for Nginx {
    type Error = self::error::ConversionError;
    fn try_from(
        value: Mode,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![Mode::System, Mode::Local].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for Nginx {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<Mode>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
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
