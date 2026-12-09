pub type Count = u32;
#[derive(::serde::Deserialize, ::serde::Serialize, Debug, PartialEq)]
pub struct PropertyDefaults {
    #[serde(default = "defaults::property_defaults_address")]
    pub address: ::std::net::IpAddr,
    #[serde(default = "defaults::property_defaults_blob")]
    pub blob: ::serde_json::Value,
    #[serde(default = "defaults::property_defaults_weight")]
    pub weight: f64,
    #[serde(default = "defaults::property_defaults_wrapped")]
    pub wrapped: Wrapped,
    #[serde(default = "defaults::property_defaults_count")]
    pub count: Count,
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU64, 1>")]
    pub nz: ::std::num::NonZeroU64,
    #[serde(default = "defaults::property_defaults_maybe")]
    pub maybe: ::std::option::Option<u32>,
}
impl ::std::default::Default for PropertyDefaults {
    fn default() -> Self {
        Self {
            address: defaults::property_defaults_address(),
            blob: defaults::property_defaults_blob(),
            weight: defaults::property_defaults_weight(),
            wrapped: defaults::property_defaults_wrapped(),
            count: defaults::property_defaults_count(),
            nz: defaults::default_nzu64::<::std::num::NonZeroU64, 1>(),
            maybe: defaults::property_defaults_maybe(),
        }
    }
}
#[derive(::serde::Deserialize, ::serde::Serialize, Debug, Default, PartialEq)]
#[serde(transparent)]
pub struct Wrapped(pub u32);
impl ::std::ops::Deref for Wrapped {
    type Target = u32;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Wrapped> for u32 {
    fn from(value: Wrapped) -> Self {
        value.0
    }
}
impl ::std::convert::From<u32> for Wrapped {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
/// Generation of default values for serde.
pub mod defaults {
    pub(super) fn default_nzu64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<::std::num::NonZeroU64>,
        <T as ::std::convert::TryFrom<::std::num::NonZeroU64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(::std::num::NonZeroU64::try_from(V).unwrap()).unwrap()
    }
    pub(super) fn property_defaults_address() -> ::std::net::IpAddr {
        ::serde_json::from_str::<::std::net::IpAddr>("\"127.0.0.1\"")
            .expect("invalid default provided")
    }
    pub(super) fn property_defaults_blob() -> ::serde_json::Value {
        ::serde_json::Value::Object(
            ::serde_json::Map::from_iter([
                (
                    "a".to_string(),
                    ::serde_json::Value::Array(
                        [
                            ::serde_json::Value::Number(
                                ::serde_json::Number::from(8i64),
                            ),
                            ::serde_json::Value::Number(
                                ::serde_json::Number::from(6i64),
                            ),
                            ::serde_json::Value::Number(::serde_json::Number::from(7i64)),
                        ]
                            .into_iter()
                            .collect(),
                    ),
                ),
            ]),
        )
    }
    pub(super) fn property_defaults_weight() -> f64 {
        1.5_f64
    }
    pub(super) fn property_defaults_wrapped() -> super::Wrapped {
        super::Wrapped(7_u32)
    }
    pub(super) fn property_defaults_count() -> super::Count {
        7_u32
    }
    pub(super) fn property_defaults_maybe() -> ::std::option::Option<u32> {
        ::std::option::Option::Some(5_u32)
    }
}
