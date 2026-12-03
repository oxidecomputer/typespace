pub struct Fixed(pub u32, pub [u32; 3usize]);
impl ::schemars::JsonSchema for Fixed {
    fn schema_name() -> String {
        "Fixed".to_string()
    }
    fn json_schema(
        g: &mut ::schemars::r#gen::SchemaGenerator,
    ) -> ::schemars::schema::Schema {
        let fields = [g.subschema_for::<u32>()].into_iter().collect();
        ::schemars::schema::SchemaObject {
            metadata: Some(
                Box::new(::schemars::schema::Metadata {
                    title: Some("Fixed".to_string()),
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
                    additional_items: Some(Box::new(g.subschema_for::<u32>())),
                    max_items: Some(4u32),
                    min_items: Some(4u32),
                    ..Default::default()
                }),
            ),
            ..Default::default()
        }
            .into()
    }
}
