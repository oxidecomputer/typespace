#[derive(::serde::Deserialize, ::serde::Serialize, schemars::JsonSchema)]
pub enum Coin {
    Heads,
    Tails,
}
#[derive(::serde::Deserialize, ::serde::Serialize, schemars::JsonSchema)]
pub struct Widget {
    pub count: u32,
    pub label: ::std::string::String,
}
