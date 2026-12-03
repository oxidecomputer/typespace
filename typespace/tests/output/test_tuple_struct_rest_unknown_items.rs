pub struct Behind(pub u32, pub super::Opaque);
impl ::schemars::JsonSchema for Behind {
    fn schema_name() -> ::std::string::String {
        "Behind".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let fields = [g.subschema_for::<u32>()].into_iter().collect();
        ::schemars::schema::SchemaObject {
            metadata: ::std::option::Option::Some(
                ::std::boxed::Box::new(::schemars::schema::Metadata {
                    title: ::std::option::Option::Some("Behind".to_string()),
                    ..::std::default::Default::default()
                }),
            ),
            instance_type: ::std::option::Option::Some(
                ::schemars::schema::SingleOrVec::Single(
                    ::std::boxed::Box::new(::schemars::schema::InstanceType::Array),
                ),
            ),
            array: ::std::option::Option::Some(
                ::std::boxed::Box::new(::schemars::schema::ArrayValidation {
                    items: ::std::option::Option::Some(
                        ::schemars::schema::SingleOrVec::Vec(fields),
                    ),
                    additional_items: ::std::option::Option::Some(
                        ::std::boxed::Box::new(::schemars::schema::Schema::Bool(true)),
                    ),
                    min_items: ::std::option::Option::Some(1u32),
                    ..::std::default::Default::default()
                }),
            ),
            ..::std::default::Default::default()
        }
            .into()
    }
}
pub struct Constant(pub u32, pub Tail);
impl ::schemars::JsonSchema for Constant {
    fn schema_name() -> ::std::string::String {
        "Constant".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let fields = [g.subschema_for::<u32>()].into_iter().collect();
        ::schemars::schema::SchemaObject {
            metadata: ::std::option::Option::Some(
                ::std::boxed::Box::new(::schemars::schema::Metadata {
                    title: ::std::option::Option::Some("Constant".to_string()),
                    ..::std::default::Default::default()
                }),
            ),
            instance_type: ::std::option::Option::Some(
                ::schemars::schema::SingleOrVec::Single(
                    ::std::boxed::Box::new(::schemars::schema::InstanceType::Array),
                ),
            ),
            array: ::std::option::Option::Some(
                ::std::boxed::Box::new(::schemars::schema::ArrayValidation {
                    items: ::std::option::Option::Some(
                        ::schemars::schema::SingleOrVec::Vec(fields),
                    ),
                    additional_items: ::std::option::Option::Some(
                        ::std::boxed::Box::new(::schemars::schema::Schema::Bool(true)),
                    ),
                    max_items: ::std::option::Option::Some(3u32),
                    min_items: ::std::option::Option::Some(3u32),
                    ..::std::default::Default::default()
                }),
            ),
            ..::std::default::Default::default()
        }
            .into()
    }
}
pub struct Elementless(pub u32, pub super::OpaqueVec<super::NoSchema>);
impl ::schemars::JsonSchema for Elementless {
    fn schema_name() -> ::std::string::String {
        "Elementless".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let fields = [g.subschema_for::<u32>()].into_iter().collect();
        ::schemars::schema::SchemaObject {
            metadata: ::std::option::Option::Some(
                ::std::boxed::Box::new(::schemars::schema::Metadata {
                    title: ::std::option::Option::Some("Elementless".to_string()),
                    ..::std::default::Default::default()
                }),
            ),
            instance_type: ::std::option::Option::Some(
                ::schemars::schema::SingleOrVec::Single(
                    ::std::boxed::Box::new(::schemars::schema::InstanceType::Array),
                ),
            ),
            array: ::std::option::Option::Some(
                ::std::boxed::Box::new(::schemars::schema::ArrayValidation {
                    items: ::std::option::Option::Some(
                        ::schemars::schema::SingleOrVec::Vec(fields),
                    ),
                    additional_items: ::std::option::Option::Some(
                        ::std::boxed::Box::new(::schemars::schema::Schema::Bool(true)),
                    ),
                    min_items: ::std::option::Option::Some(1u32),
                    ..::std::default::Default::default()
                }),
            ),
            ..::std::default::Default::default()
        }
            .into()
    }
}
#[derive(schemars::JsonSchema)]
pub struct Tail;
