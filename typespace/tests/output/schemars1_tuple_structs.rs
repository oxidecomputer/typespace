///A pair with an attached default value.
pub struct FixedTuple(pub u32, pub ::std::string::String);
impl ::serde::Serialize for FixedTuple {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        use ::serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(None)?;
        seq.serialize_element(&self.0)?;
        seq.serialize_element(&self.1)?;
        seq.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for FixedTuple {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> ::serde::de::Visitor<'de> for Visitor {
            type Value = FixedTuple;
            fn expecting(
                &self,
                formatter: &mut ::std::fmt::Formatter,
            ) -> ::std::fmt::Result {
                formatter.write_str("a sequence")
            }
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: ::serde::de::SeqAccess<'de>,
            {
                let field_0 = seq
                    .next_element()?
                    .ok_or_else(|| ::serde::de::Error::invalid_length(
                        0usize,
                        &"a tuple of size 2 or more",
                    ))?;
                let field_1 = seq
                    .next_element()?
                    .ok_or_else(|| ::serde::de::Error::invalid_length(
                        1usize,
                        &"a tuple of size 2 or more",
                    ))?;
                Ok(FixedTuple(field_0, field_1))
            }
        }
        deserializer.deserialize_seq(Visitor)
    }
}
impl ::schemars1::JsonSchema for FixedTuple {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("FixedTuple")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = ::schemars1::Schema::default();
        schema
            .insert(
                "title".to_string(),
                ::serde_json::Value::String("FixedTuple".to_string()),
            );
        schema
            .insert(
                "description".to_string(),
                ::serde_json::Value::String(
                    "A pair with an attached default value.".to_string(),
                ),
            );
        schema
            .insert(
                "default".to_string(),
                ::serde_json::Value::Array(
                    [
                        ::serde_json::Value::Number(::serde_json::Number::from(7i64)),
                        ::serde_json::Value::String("x".to_string()),
                    ]
                        .into_iter()
                        .collect(),
                ),
            );
        schema
            .insert(
                "type".to_string(),
                ::serde_json::Value::String("array".to_string()),
            );
        schema
            .insert(
                "prefixItems".to_string(),
                ::serde_json::Value::Array(
                    [
                        g.subschema_for::<u32>().to_value(),
                        g.subschema_for::<::std::string::String>().to_value(),
                    ]
                        .into_iter()
                        .collect(),
                ),
            );
        schema
            .insert(
                "minItems".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(2i64)),
            );
        schema
            .insert(
                "maxItems".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(2i64)),
            );
        schema
    }
}
pub struct OpenTuple(pub u32, pub ::std::vec::Vec<u32>);
impl ::serde::Serialize for OpenTuple {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        use ::serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(None)?;
        seq.serialize_element(&self.0)?;
        self.1.serialize(::json_serde::FlattenedSequenceSerializer::new(&mut seq))?;
        seq.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for OpenTuple {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> ::serde::de::Visitor<'de> for Visitor {
            type Value = OpenTuple;
            fn expecting(
                &self,
                formatter: &mut ::std::fmt::Formatter,
            ) -> ::std::fmt::Result {
                formatter.write_str("a sequence")
            }
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: ::serde::de::SeqAccess<'de>,
            {
                let field_0 = seq
                    .next_element()?
                    .ok_or_else(|| ::serde::de::Error::invalid_length(
                        0usize,
                        &"a tuple of size 1 or more",
                    ))?;
                let rest = ::serde::Deserialize::deserialize(
                    ::json_serde::FlattenedSequenceDeserializer::new(&mut seq),
                )?;
                Ok(OpenTuple(field_0, rest))
            }
        }
        deserializer.deserialize_seq(Visitor)
    }
}
impl ::schemars1::JsonSchema for OpenTuple {
    fn schema_name() -> ::std::borrow::Cow<'static, str> {
        ::std::borrow::Cow::Borrowed("OpenTuple")
    }
    fn json_schema(g: &mut ::schemars1::SchemaGenerator) -> ::schemars1::Schema {
        let mut schema = ::schemars1::Schema::default();
        schema
            .insert(
                "title".to_string(),
                ::serde_json::Value::String("OpenTuple".to_string()),
            );
        schema
            .insert(
                "type".to_string(),
                ::serde_json::Value::String("array".to_string()),
            );
        schema
            .insert(
                "prefixItems".to_string(),
                ::serde_json::Value::Array(
                    [g.subschema_for::<u32>().to_value()].into_iter().collect(),
                ),
            );
        schema.insert("items".to_string(), g.subschema_for::<u32>().to_value());
        schema
            .insert(
                "minItems".to_string(),
                ::serde_json::Value::Number(::serde_json::Number::from(1i64)),
            );
        schema
    }
}
