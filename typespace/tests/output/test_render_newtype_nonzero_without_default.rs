#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Holder(pub ::std::num::NonZeroU64);
impl ::std::ops::Deref for Holder {
    type Target = ::std::num::NonZeroU64;
    fn deref(&self) -> &::std::num::NonZeroU64 {
        &self.0
    }
}
impl ::std::convert::From<Holder> for ::std::num::NonZeroU64 {
    fn from(value: Holder) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::num::NonZeroU64> for Holder {
    fn from(value: ::std::num::NonZeroU64) -> Self {
        Self(value)
    }
}
