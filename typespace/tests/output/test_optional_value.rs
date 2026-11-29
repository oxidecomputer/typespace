pub use allow_null::*;
pub use reject_null::*;
pub mod allow_null {
    #[derive(::serde::Deserialize, ::serde::Serialize, Debug, Default, PartialEq)]
    pub struct AllowNull {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub value: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub name: Option<String>,
    }
}
pub mod reject_null {
    #[derive(::serde::Deserialize, ::serde::Serialize, Debug, Default, PartialEq)]
    pub struct RejectNull {
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "Option::is_none"
        )]
        pub value: Option<i64>,
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "Option::is_none"
        )]
        pub name: Option<String>,
    }
}
