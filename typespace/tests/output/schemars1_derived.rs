#[derive(::serde::Deserialize, ::serde::Serialize, schemars1::JsonSchema)]
#[schemars(crate = "::schemars1")]
pub enum Coin {
    Heads,
    Tails,
}
#[derive(::serde::Deserialize, ::serde::Serialize, schemars1::JsonSchema)]
#[schemars(crate = "::schemars1")]
pub struct Widget {
    pub count: u32,
    pub label: ::std::string::String,
}
