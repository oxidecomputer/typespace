///a widget
pub struct Widget(pub String, pub u32);
impl ::schemars::JsonSchema for Widget {
    fn schema_name() -> String {
        "Widget".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let fields = [g.subschema_for::<String>(), g.subschema_for::<u32>()]
            .into_iter()
            .collect();
        ::schemars::schema::SchemaObject {
            metadata: Some(
                Box::new(::schemars::schema::Metadata {
                    title: Some("Widget".to_string()),
                    description: Some("a widget".to_string()),
                    ..Default::default()
                }),
            ),
            instance_type: Some(
                ::schemars::schema::SingleOrVec::Single(
                    Box::new(::schemars::schema::InstanceType::Array),
                ),
            ),
            array: Some(
                Box::new(::schemars::schema::ArrayValidation {
                    items: Some(::schemars::schema::SingleOrVec::Vec(fields)),
                    max_items: Some(2u32),
                    min_items: Some(2u32),
                    ..Default::default()
                }),
            ),
            ..Default::default()
        }
            .into()
    }
}
