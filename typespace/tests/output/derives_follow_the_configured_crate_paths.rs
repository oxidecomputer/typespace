#[derive(
    super::my_schemars::JsonSchema,
    super::my_serde::Deserialize,
    super::my_serde::Serialize
)]
#[serde(crate = "super::my_serde")]
#[schemars(crate = "super::my_schemars")]
pub enum Coin {
    Heads,
    Tails,
}
#[derive(super::my_schemars::JsonSchema)]
#[schemars(crate = "super::my_schemars")]
pub struct Marker;
impl super::my_serde::Serialize for Marker {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: super::my_serde::Serializer,
    {
        ::serde_json::Value::String("marker".to_string()).serialize(serializer)
    }
}
impl<'de> super::my_serde::Deserialize<'de> for Marker {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: super::my_serde::Deserializer<'de>,
    {
        let expected = ::serde_json::Value::String("marker".to_string());
        let value: ::serde_json::Value = super::my_serde::Deserialize::deserialize(
            deserializer,
        )?;
        if value != expected {
            return Err(
                super::my_serde::de::Error::custom(
                    format!(
                        "expected unit struct value {}, found {}", "\"marker\"",
                        ::serde_json::to_string(& value).unwrap()
                    ),
                ),
            );
        }
        Ok(Marker)
    }
}
#[derive(
    super::my_schemars::JsonSchema,
    super::my_serde::Deserialize,
    super::my_serde::Serialize
)]
#[serde(crate = "super::my_serde")]
#[schemars(crate = "super::my_schemars")]
pub struct Thing {
    pub count: u32,
}
