#[derive(::serde::Deserialize, ::serde::Serialize, Debug, PartialEq)]
pub struct Holder {
    pub one: (u32,),
    #[serde(default = "defaults::holder_seven")]
    pub seven: (u32,),
}
/// Generation of default values for serde.
pub mod defaults {
    pub(super) fn holder_seven() -> (u32,) {
        (7_u32,)
    }
}
