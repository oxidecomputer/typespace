// Copyright 2026 Oxide Computer Company

//! Rendering tests for a variety of constructions.

use codespace::Codespace;
use quote::{format_ident, quote};
use typespace::build::{
    Enum, EnumTagType, EnumVariant, FloatConstraint, JsonValue, Native, NewtypeConstraints,
    NewtypeStruct, Struct, StructProperty, StructPropertySerde, StructPropertyState, TupleStruct,
    Type, VariantDetails,
};
use typespace::error::{Error, NameAxis, OffenderReason, Relation, RequirementOrigin};
use typespace::settings::{
    ContainerType, ForeignTrait, GeneratedCrate, OptionalContainer, OptionalNullable, OptionalUnit,
    OptionalValue, Settings, Std,
};
use typespace::{TraitProvision, TypespaceBuilder, TypespaceTrait, TypespaceTraitSet, no_cycles};
use typespace_test_macro::{check_and_include, typespace_builder};

mod common;

use serde_json as json_values;

// Stub for the user-provided type referenced by OptionalNullable::CustomType.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum OptionField<T> {
    #[default]
    #[serde(skip)]
    Absent,
    Null,
    Present(T),
}

impl<T> json_serde::OptionalNullable for OptionField<T> {
    type Target = T;

    fn is_absent(&self) -> bool {
        matches!(self, OptionField::Absent)
    }

    fn null() -> Self {
        Self::Null
    }

    fn value(value: Self::Target) -> Self {
        Self::Present(value)
    }
}

impl<T: schemars::JsonSchema> schemars::JsonSchema for OptionField<T> {
    fn schema_name() -> String {
        format!("OptionField_for_{}", T::schema_name())
    }

    fn json_schema(generator: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        Option::<T>::json_schema(generator)
    }

    fn is_referenceable() -> bool {
        false
    }
}

/// A native sequence whose elements no schema can name.
pub struct Opaque(pub Vec<u32>);

impl schemars::JsonSchema for Opaque {
    fn schema_name() -> String {
        "Opaque".to_string()
    }

    fn json_schema(_: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::Schema::Bool(true)
    }
}

/// A vec container with a schema of its own, independent of its
/// element type.
pub struct OpaqueVec<T>(pub Vec<T>);

impl<T> schemars::JsonSchema for OpaqueVec<T> {
    fn schema_name() -> String {
        "OpaqueVec".to_string()
    }

    fn json_schema(_: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        schemars::schema::Schema::Bool(true)
    }
}

/// An element type with no schema.
pub struct NoSchema;

#[test]
fn test_struct_field_serde() {
    // For each configuration we create a type with the following fields:
    // - optional_string: A string that may be absent
    // - required_option: Either a string or null, but must be present
    // - optional_option: A string, null, or absent
    // - default_string: A string with the intrinsic default (i.e. "")
    // - default_option: A string or null with the intrinsic default (i.e. null)
    // - peanut_string: A string with a custom default of "peanuts"
    // - peanut_option: A string or null with a custom default of "peanuts"
    let conflated_as_absent = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_optional_nullable(OptionalNullable::ConflateAsAbsent);
    let conflated_as_absent = typespace_builder!(conflated_as_absent, {
        struct ConflatedAsAbsent {
            optional_string: Optional<String>,
            required_option: Nullable<String>,
            optional_option: OptionalNullable<String>,
            #[default]
            default_string: String,
            #[default]
            default_option: Nullable<String>,
            #[default = "peanuts"]
            peanut_string: String,
            #[default = "peanuts"]
            peanut_option: Nullable<String>,
        }
    });

    let conflated_as_null = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_optional_nullable(OptionalNullable::ConflateAsNull);
    let conflated_as_null = typespace_builder!(conflated_as_null, {
        struct ConflatedAsNull {
            optional_string: Optional<String>,
            required_option: Nullable<String>,
            optional_option: OptionalNullable<String>,
            #[default]
            default_string: String,
            #[default]
            default_option: Nullable<String>,
            #[default = "peanuts"]
            peanut_string: String,
            #[default = "peanuts"]
            peanut_option: Nullable<String>,
        }
    });

    let double_option = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_optional_nullable(OptionalNullable::DoubleOption);
    let double_option = typespace_builder!(double_option, {
        struct DoubleOption {
            optional_string: Optional<String>,
            required_option: Nullable<String>,
            optional_option: OptionalNullable<String>,
            #[default]
            default_string: String,
            #[default]
            default_option: Nullable<String>,
            #[default = "peanuts"]
            peanut_string: String,
            #[default = "peanuts"]
            peanut_option: Nullable<String>,
        }
    });

    let custom_type = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_optional_nullable(OptionalNullable::CustomType(
            ContainerType::option().with_path("super::OptionField"),
        ));
    let custom_type = typespace_builder!(custom_type, {
        struct CustomType {
            optional_string: Optional<String>,
            required_option: Nullable<String>,
            optional_option: OptionalNullable<String>,
            #[default]
            default_string: String,
            #[default]
            default_option: Nullable<String>,
            #[default = "peanuts"]
            peanut_string: String,
            #[default = "peanuts"]
            peanut_option: Nullable<String>,
        }
    });

    let builders = [
        ("ConflatedAsAbsent", conflated_as_absent),
        ("ConflatedAsNull", conflated_as_null),
        ("DoubleOption", double_option),
        ("CustomType", custom_type),
    ];

    let outputs = builders.into_iter().map(|(name, builder)| {
        let ts = builder.finalize(no_cycles).unwrap();
        let out = common::codespace(&ts);

        (name, out)
    });

    let mut codespace = Codespace::default();

    for (name, sub_codespace) in outputs {
        let modname = heck::ToSnakeCase::to_snake_case(name);
        let modname_ident = format_ident!("{modname}");
        let m = sub_codespace.into_root_mod();

        let root_mod = codespace.get_root_mod();

        root_mod.replace_mod(modname, m);
        root_mod.add_item(
            name,
            quote! {
                pub use #modname_ident::*;
            },
        );
    }

    let out = codespace.into_stream();

    #[check_and_include("tests/output/test_struct_field_serde.rs", out)]
    fn inner() {
        use serde::Deserialize;

        // optional_string absent -> None
        let v: import::ConflatedAsAbsent =
            serde_json::from_str(r#"{"required_option": null}"#).unwrap();
        assert!(v.optional_string.is_none());
        assert!(v.required_option.is_none());
        assert_eq!(v.peanut_string, "peanuts");
        assert_eq!(v.peanut_option, Some("peanuts".to_string()));

        // optional_string present -> Some
        let v: import::ConflatedAsAbsent =
            serde_json::from_str(r#"{"required_option": null, "optional_string": "hi"}"#).unwrap();
        assert_eq!(v.optional_string, Some("hi".to_string()));

        // DoubleOption: optional_option absent -> None, present-null -> Some(None)
        let v: import::DoubleOption = serde_json::from_str(r#"{"required_option": null}"#).unwrap();
        assert!(v.optional_option.is_none());

        // CustomType: use OptionField stub from outer scope
        let value = serde_json::json!({
            "required_option": null,
        });
        let value = import::CustomType::deserialize(value).unwrap();
        assert!(matches!(value.optional_option, OptionField::Absent));

        let value = serde_json::json!({
            "required_option": null,
            "optional_option": null,
        });
        let value = import::CustomType::deserialize(value).unwrap();
        assert!(
            matches!(value.optional_option, OptionField::Null),
            "expected Null, got {:?}",
            value.optional_option,
        );

        let value = serde_json::json!({
            "required_option": null,
            "optional_option": "howdy",
        });
        let value = import::CustomType::deserialize(value).unwrap();
        assert!(matches!(
            value.optional_option,
            OptionField::Present(s) if s == "howdy"
        ));

        let value = serde_json::json!({
            "required_option": null,
            "optional_option": null,
        });
        let value = import::CustomType::deserialize(value).unwrap();
        assert!(matches!(value.optional_option, OptionField::Null));
    }
}

#[test]
fn test_unit_struct() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize),
        {
            #[json = "<<+>>"]
            struct MyUnitStruct;
        }
    );

    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include("tests/output/test_unit_struct.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let value = import::MyUnitStruct;
        assert_eq!(serde_json::to_string(&value).unwrap(), "\"<<+>>\"");

        assert!(serde_json::from_str::<import::MyUnitStruct>("\"<<+>>\"").is_ok());
        assert!(serde_json::from_str::<import::MyUnitStruct>("null").is_err());
    }
}

// A non-integer number in a unit struct's representation goes through
// Number::from_f64 in the emitted Serialize and Deserialize impls; the
// emitted call carries the unwrap it needs to yield a Number rather
// than an Option, and the unwrap cannot fire since a serde_json Number
// is always finite.
#[test]
fn test_unit_struct_float_repr() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize),
        {
            #[json = 1.5]
            struct FloatUnitStruct;
        }
    );

    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include(
        "tests/output/test_unit_struct_float_repr.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        let value = import::FloatUnitStruct;
        assert_eq!(serde_json::to_string(&value).unwrap(), "1.5");

        assert!(serde_json::from_str::<import::FloatUnitStruct>("1.5").is_ok());
        assert!(serde_json::from_str::<import::FloatUnitStruct>("1.25").is_err());
        assert!(serde_json::from_str::<import::FloatUnitStruct>("null").is_err());
    }
}

#[test]
fn test_tuple_struct() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_std(Std::Unqualified)
            .with_required_trait(TypespaceTrait::Default)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::JsonSchema),
        {
            #[default = ["one", 2, "three", "four"]]
            struct MyTupleStruct(String, u32, #[flatten] Vec<String>);
        }
    );

    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include("tests/output/test_tuple_struct.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        // Serialization: rest Vec<String> is flattened into the outer sequence.
        let value = import::MyTupleStruct("hello".to_string(), 42, vec![]);
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"["hello",42]"#);

        let value = import::MyTupleStruct(
            "hello".to_string(),
            42,
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );
        assert_eq!(
            serde_json::to_string(&value).unwrap(),
            r#"["hello",42,"a","b","c"]"#
        );

        // Deserialization.
        let value = serde_json::from_str::<import::MyTupleStruct>(r#"["hello",42]"#).unwrap();
        assert_eq!(value.0, "hello");
        assert_eq!(value.1, 42);
        assert!(value.2.is_empty());

        let value =
            serde_json::from_str::<import::MyTupleStruct>(r#"["hello",42,"a","b"]"#).unwrap();
        assert_eq!(value.0, "hello");
        assert_eq!(value.1, 42);
        assert_eq!(value.2, vec!["a", "b"]);

        assert!(serde_json::from_str::<import::MyTupleStruct>(r#"[]"#).is_err());
        assert!(serde_json::from_str::<import::MyTupleStruct>(r#"["hello"]"#).is_err());

        let schema = schemars::schema_for!(import::MyTupleStruct);
        let schema = serde_json::to_value(&schema).unwrap();
        let validator = jsonschema::draft7::new(&schema).unwrap();
        for tail in [vec![], vec!["a".to_string(), "b".to_string()]] {
            let value = import::MyTupleStruct("hello".to_string(), 42, tail);
            let json = serde_json::to_value(&value).unwrap();
            assert!(
                validator.is_valid(&json),
                "flattened-tail schema must accept serializer output: {json}"
            );
            let round_trip: import::MyTupleStruct = serde_json::from_value(json).unwrap();
            assert_eq!(round_trip.2, value.2);
        }
        assert!(
            validator.is_valid(&serde_json::to_value(import::MyTupleStruct::default()).unwrap())
        );
        for invalid in [
            serde_json::json!(["hello", 42, ["a"], ["b"]]),
            serde_json::json!(["hello", 42, []]),
            serde_json::json!(["hello", 42, 99]),
            serde_json::json!(["hello"]),
        ] {
            assert!(!validator.is_valid(&invalid), "{invalid}");
            assert!(serde_json::from_value::<import::MyTupleStruct>(invalid).is_err());
        }
        let expected = serde_json::json!(
            {
                "$schema": "http://json-schema.org/draft-07/schema#",
                "title": "MyTupleStruct",
                "default": ["one", 2, "three", "four"],
                "type": "array",
                "items": [
                    {
                        "type": "string"
                    },
                    {
                        "type": "integer",
                        "format": "uint32",
                        "minimum": 0.0
                    }
                ],
                "additionalItems": {
                    "type": "string"
                },
                "minItems": 2
            }
        );

        assert_eq!(
            schema,
            expected,
            "{}",
            serde_json::to_string_pretty(&schema).unwrap(),
        );
    }
}

// Enums: one test covering all four serde tag types.
#[test]
fn test_enums() {
    fn settings() -> Settings {
        Settings::minimal()
            .with_std(Std::Unqualified)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::Serialize)
    }

    // Internal tagging doesn't support newtype variants wrapping non-struct
    // types, so we use only unit and struct variants for Internal.
    let external = typespace_builder!(settings(), {
        enum External {
            Unit,
            Item(String),
            Named { x: u32 },
        }
    });

    let internal = typespace_builder!(settings(), {
        #[tag = "type"]
        enum Internal {
            Unit,
            Named { x: u32 },
        }
    });

    let adjacent = typespace_builder!(settings(), {
        #[tag = "t", content = "c"]
        enum Adjacent {
            Unit,
            Item(String),
            Named { x: u32 },
        }
    });

    let untagged = typespace_builder!(settings(), {
        #[untagged]
        enum Untagged {
            Unit,
            Item(String),
            Named { x: u32 },
        }
    });

    let outputs = [external, internal, adjacent, untagged]
        .into_iter()
        .map(|builder| {
            builder
                .finalize(no_cycles)
                .unwrap()
                .to_codespace()
                .into_stream()
        });

    let output = quote! { #( #outputs )* };

    #[check_and_include("tests/output/test_enums.rs", output)]
    fn inner() {
        // External tagging
        let v: import::External = serde_json::from_str(r#""Unit""#).unwrap();
        assert!(matches!(v, import::External::Unit));

        let v: import::External = serde_json::from_str(r#"{"Item": "hello"}"#).unwrap();
        assert!(matches!(v, import::External::Item(s) if s == "hello"));

        let v: import::External = serde_json::from_str(r#"{"Named": {"x": 42}}"#).unwrap();
        assert!(matches!(v, import::External::Named { x: 42 }));

        assert_eq!(
            serde_json::to_string(&import::External::Unit).unwrap(),
            r#""Unit""#
        );
        assert_eq!(
            serde_json::to_string(&import::External::Item("hi".to_string())).unwrap(),
            r#"{"Item":"hi"}"#
        );

        // Internal tagging
        let v: import::Internal = serde_json::from_str(r#"{"type": "Unit"}"#).unwrap();
        assert!(matches!(v, import::Internal::Unit));

        let v: import::Internal = serde_json::from_str(r#"{"type": "Named", "x": 7}"#).unwrap();
        assert!(matches!(v, import::Internal::Named { x: 7 }));

        // Adjacent tagging
        let v: import::Adjacent = serde_json::from_str(r#"{"t": "Unit"}"#).unwrap();
        assert!(matches!(v, import::Adjacent::Unit));

        let v: import::Adjacent = serde_json::from_str(r#"{"t": "Item", "c": "hello"}"#).unwrap();
        assert!(matches!(v, import::Adjacent::Item(s) if s == "hello"));

        // Untagged
        let v: import::Untagged = serde_json::from_str(r#"null"#).unwrap();
        assert!(matches!(v, import::Untagged::Unit));

        let v: import::Untagged = serde_json::from_str(r#""hello""#).unwrap();
        assert!(matches!(v, import::Untagged::Item(s) if s == "hello"));

        let v: import::Untagged = serde_json::from_str(r#"{"x": 3}"#).unwrap();
        assert!(matches!(v, import::Untagged::Named { x: 3 }));
    }
}

// An all-unit-variant enum carries Display and FromStr as bespoke
// impls over the variants' serialized names, and FromStr brings
// TryFrom<&str> and TryFrom<String> with it.
#[test]
fn test_simple_enum_str_impls() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_required_trait(TypespaceTrait::Display)
        .with_required_trait(TypespaceTrait::FromStr);

    let builder = typespace_builder!(settings, {
        enum Color {
            #[json = "red"]
            Red,
            #[json = "sea green"]
            SeaGreen,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_simple_enum_str_impls.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        assert_eq!(import::Color::Red.to_string(), "red");
        assert_eq!(import::Color::SeaGreen.to_string(), "sea green");

        assert_eq!("red".parse::<import::Color>().unwrap(), import::Color::Red);
        assert_eq!(
            import::Color::try_from("sea green").unwrap(),
            import::Color::SeaGreen
        );
        assert_eq!(
            import::Color::try_from("red".to_string()).unwrap(),
            import::Color::Red
        );
        assert!("chartreuse".parse::<import::Color>().is_err());
        assert_eq!(
            "chartreuse"
                .parse::<import::Color>()
                .unwrap_err()
                .to_string(),
            "invalid value"
        );

        // Every variant survives the round trip through its
        // serialized name.
        for color in [import::Color::Red, import::Color::SeaGreen] {
            assert_eq!(color.to_string().parse::<import::Color>().unwrap(), color);
        }
    }
}

// Item and Tuple variants get a From impl converting a payload value
// into the variant. A payload signature carried by more than one
// variant gets none, nor does a bare String payload, and a Tuple
// variant converts from a tuple type.
#[test]
fn test_enum_variant_from() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        // Two u32 variants suppress each other; the bool variant is
        // unaffected.
        enum Collide {
            First(u32),
            Second(u32),
            Only(bool),
        }

        // A bare String payload gets no impl; its sibling does.
        enum Label {
            Text(String),
            Count(u32),
        }

        // A two-element tuple, and a one-element tuple written with
        // #[tuple] so that it stays a Tuple rather than an Item.
        enum Point {
            Pair(u32, bool),
            #[tuple]
            One(u32),
        }

        // An Item variant and a one-element Tuple variant over the
        // same type key alike, so neither gets an impl even though
        // `From<u32>` and `From<(u32,)>` would both compile.
        enum Overlap {
            Single(u32),
            #[tuple]
            Wrapped(u32),
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_enum_variant_from.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        assert_eq!(import::Collide::from(true), import::Collide::Only(true));
        assert_eq!(import::Label::from(7u32), import::Label::Count(7));
        assert_eq!(
            import::Point::from((1u32, true)),
            import::Point::Pair(1, true)
        );
        assert_eq!(import::Point::from((2u32,)), import::Point::One(2));
    }
}

// `Default` precedes an enum's per-variant payload conversions. This
// enum carries both, so the order guard over tests/output reads a group
// that ranks the two against each other.
#[test]
fn test_enum_default_precedes_variant_from() {
    let settings = Settings::minimal()
        .with_desired_trait(TypespaceTrait::Default)
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq);

    let builder = typespace_builder!(settings, {
        #[default = { Count: 0 }]
        enum Choice {
            Count(u32),
            Flag(bool),
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_enum_default_precedes_variant_from.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(import::Choice::default(), import::Choice::Count(0));
        assert_eq!(import::Choice::from(true), import::Choice::Flag(true));
    }
}

// A single-type tuple body is a newtype struct unless #[tuple] asks
// otherwise, in which case it is a one-field tuple struct. The two
// differ on the wire: a newtype is transparent, a tuple struct is a
// sequence.
#[test]
fn test_tuple_marker_struct() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        struct Wrapped(u32);

        #[tuple]
        struct Listed(u32);
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_tuple_marker_struct.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        assert_eq!(serde_json::to_string(&import::Wrapped(7)).unwrap(), "7");
        assert_eq!(serde_json::to_string(&import::Listed(7)).unwrap(), "[7]");

        let v: import::Wrapped = serde_json::from_str("7").unwrap();
        assert_eq!(v.0, 7);
        let v: import::Listed = serde_json::from_str("[7]").unwrap();
        assert_eq!(v.0, 7);
    }
}

// Variants whose payloads are different nodes but the same Rust type
// collide, in the two ways that can happen.
//
// Twin: typespace gives each anonymous type its own node, so its two
// Vec<String> nodes are distinct ids; keying the From impls on ids
// would emit two `impl From<Vec<String>> for Twin`, which does not
// compile. Mixed: with no set_type override a set renders as the vec
// type, so its Vec<String> and Set<String> nodes are one Rust type.
//
// Built through the builder API rather than typespace_builder!, and it
// has to stay that way: the macro creates one anonymous node per
// distinct type it reads and reuses it, so it cannot produce two nodes
// that render alike.
#[test]
fn test_enum_variant_from_distinct_ids() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);
    let mut builder = TypespaceBuilder::new(settings);

    let string_id = "string".to_string();
    builder.insert(string_id.clone(), Type::String).unwrap();

    let first_vec_id = "first_vec".to_string();
    builder
        .insert(first_vec_id.clone(), Type::Vec(string_id.clone()))
        .unwrap();

    let second_vec_id = "second_vec".to_string();
    builder
        .insert(second_vec_id.clone(), Type::Vec(string_id.clone()))
        .unwrap();

    let third_vec_id = "third_vec".to_string();
    builder
        .insert(third_vec_id.clone(), Type::Vec(string_id.clone()))
        .unwrap();

    let set_id = "set".to_string();
    builder
        .insert(set_id.clone(), Type::Set(string_id.clone()))
        .unwrap();

    let int_id = "integer".to_string();
    builder
        .insert(int_id.clone(), Type::Integer("u32".to_string()))
        .unwrap();

    builder
        .insert(
            "Twin".to_string(),
            Enum::new()
                .name("Twin")
                .tag_type(EnumTagType::External)
                .variants(vec![
                    EnumVariant::new("Left", VariantDetails::Item(first_vec_id)),
                    EnumVariant::new("Right", VariantDetails::Item(second_vec_id)),
                    EnumVariant::new("Count", VariantDetails::Item(int_id.clone())),
                ])
                .build()
                .unwrap(),
        )
        .unwrap();

    // The set/vec collapse needs its own enum: were it a fourth
    // variant of Twin, the two Vec variants would suppress each other
    // and leave the set variant as the only From impl, which compiles
    // whether or not the two are treated as one type.
    builder
        .insert(
            "Mixed".to_string(),
            Enum::new()
                .name("Mixed")
                .tag_type(EnumTagType::External)
                .variants(vec![
                    EnumVariant::new("Listed", VariantDetails::Item(third_vec_id)),
                    EnumVariant::new("Bagged", VariantDetails::Item(set_id)),
                    EnumVariant::new("Count", VariantDetails::Item(int_id)),
                ])
                .build()
                .unwrap(),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_enum_variant_from_distinct_ids.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        // In each enum only the u32 variant gets a From impl; the
        // payloads that render as Vec<String> suppress one another.
        assert_eq!(import::Mixed::from(4u32), import::Mixed::Count(4));
        assert_eq!(import::Twin::from(3u32), import::Twin::Count(3));
    }
}

#[test]
fn test_newtype_struct() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_std(Std::Unqualified),
        {
            /// A newtype wrapping String.
            struct MyString(String);

            struct MyInt(u32);
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_newtype_struct.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v = import::MyString("hello".to_string());
        assert_eq!(serde_json::to_string(&v).unwrap(), r#""hello""#);
        assert_eq!(*v, "hello");

        let v: import::MyString = serde_json::from_str(r#""world""#).unwrap();
        assert_eq!(v.0, "world");

        let v = import::MyInt(42);
        assert_eq!(serde_json::to_string(&v).unwrap(), "42");
        assert_eq!(*v, 42u32);

        let v: import::MyInt = serde_json::from_str("7").unwrap();
        assert_eq!(v.0, 7);

        // The wrap direction, mirroring From<MyString> for String.
        let v: import::MyString = "wrapped".to_string().into();
        assert_eq!(v.0, "wrapped");
        assert_eq!(String::from(v), "wrapped");

        let v = import::MyInt::from(9u32);
        assert_eq!(v.0, 9);
    }
}

#[test]
fn test_type_alias() {
    let builder = typespace_builder!(Settings::minimal().with_std(Std::Unqualified), {
        type MyAlias = String;

        /// A list of strings.
        type StringList = Vec<String>;
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_type_alias.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::MyAlias = "hello".to_string();
        assert_eq!(v, "hello");

        let v: import::StringList = vec!["a".to_string(), "b".to_string()];
        assert_eq!(v.len(), 2);
    }
}

#[test]
fn test_struct_serde_rename_flatten() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_std(Std::Unqualified),
        {
            // Inner struct that will be flattened.
            struct Inner {
                value: u32,
            }

            // Outer struct with a renamed field and a flattened inner struct.
            struct Outer {
                #[rename = "my-field"]
                my_field: String,
                #[flatten]
                inner: Inner,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_struct_serde_rename_flatten.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::Outer =
            serde_json::from_str(r#"{"my-field": "hello", "value": 42}"#).unwrap();
        assert_eq!(v.my_field, "hello");
        assert_eq!(v.inner.value, 42);

        let json = serde_json::to_string(&v).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["my-field"], "hello");
        assert_eq!(parsed["value"], 42);
    }
}

#[test]
fn test_native_type() {
    let builder = typespace_builder!(Settings::minimal().with_std(Std::Unqualified), {
        native std::path::PathBuf: Clone
            + Debug
            + Serialize
            + Deserialize
            + JsonSchema
            + Ord
            + PartialOrd
            + Eq
            + PartialEq
            + Hash
            + Display
            + FromStr;

        struct Resource {
            location: std::path::PathBuf,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_native_type.rs", common::codespace(&ts).into_stream())]
    fn inner() {}
}

/// A required struct property is a value position; finalize rejects one
/// whose type is `Type::Never`.
#[test]
fn test_never_field() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::Debug),
        {
            struct Gone {
                value: !,
            }
        }
    );

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "property");
    assert_eq!(name, "value");
    assert_eq!(type_id, "Gone");
}

#[test]
fn test_compound_field_types() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_std(Std::Unqualified),
        {
            struct All {
                a_bool: bool,
                an_int: u32,
                a_float: f64,
                a_string: String,
                a_json: JsonValue,
                a_vec: Vec<String>,
                a_map: Map<String, u32>,
                a_set: Set<String>,
                an_array: [u32; 3],
                a_tuple: (String, u32),
                a_box_string: Box<String>,
                a_box_vec: Box<Vec<String>>,
            }

            // Exercise StructPropertyState::Default for each applicable field
            // type. JsonValue is excluded: Default is not supported for it.
            struct Defaults {
                #[default]
                a_bool: bool,
                #[default]
                an_int: u32,
                #[default]
                a_float: f64,
                #[default]
                a_string: String,
                #[default]
                a_vec: Vec<String>,
                #[default]
                a_map: Map<String, u32>,
                #[default]
                a_set: Set<String>,
                #[default]
                an_array: [u32; 3],
                #[default]
                a_tuple: (String, u32),
                #[default]
                an_option: Nullable<String>,
                #[default]
                a_box_string: Box<String>,
                #[default]
                a_box_vec: Box<Vec<String>>,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_compound_field_types.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::All = serde_json::from_value(serde_json::json!({
            "a_bool": true,
            "an_int": 7,
            "a_float": 3.5,
            "a_string": "hello",
            "a_json": {"any": "thing"},
            "a_vec": ["x", "y"],
            "a_map": {"k": 1},
            "a_set": ["a", "b"],
            "an_array": [1, 2, 3],
            "a_tuple": ["hi", 99],
            "a_box_string": "boxed",
            "a_box_vec": ["p", "q"],
        }))
        .unwrap();

        assert_eq!(v.a_bool, true);
        assert_eq!(v.an_int, 7);
        assert_eq!(v.a_string, "hello");
        assert_eq!(v.a_vec, vec!["x", "y"]);
        assert_eq!(v.an_array, [1u32, 2, 3]);
        assert_eq!(*v.a_box_string, "boxed");
        assert_eq!(*v.a_box_vec, vec!["p", "q"]);

        // All fields omitted--each should take its intrinsic default.
        let d: import::Defaults = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(d.a_bool, false);
        assert_eq!(d.an_int, 0u32);
        assert_eq!(d.a_string, "");
        assert!(d.a_vec.is_empty());
        assert!(d.a_map.is_empty());
        assert!(d.a_set.is_empty());
        assert_eq!(d.an_option, None);
        assert_eq!(*d.a_box_string, "");
        assert!(d.a_box_vec.is_empty());

        // Fields with skip_serializing_if are absent from the serialized form
        // when at their default; fields without it are always present.
        let serialized = serde_json::to_value(&d).unwrap();
        assert_eq!(
            serialized,
            serde_json::json!({"a_bool": false, "an_int": 0, "a_float": 0.0, "an_array": [0, 0, 0], "a_tuple": ["", 0]})
        );
    }
}

// A Default-state Box<Option<T>> takes its skip from the Option inside the
// Box and keeps `default`: serde's handling of a missing Option field does
// not see through the Box, so without `default` an absent key is an error.
#[test]
fn test_default_boxed_option() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_std(Std::Unqualified),
        {
            struct Holder {
                #[default]
                boxed: Box<Nullable<u32>>,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_default_boxed_option.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::Holder = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(*v.boxed, None);
        let v: import::Holder = serde_json::from_value(serde_json::json!({"boxed": null})).unwrap();
        assert_eq!(*v.boxed, None);
        let v: import::Holder = serde_json::from_value(serde_json::json!({"boxed": 3})).unwrap();
        assert_eq!(*v.boxed, Some(3));
        assert_eq!(
            serde_json::to_value(import::Holder {
                boxed: Box::new(None)
            })
            .unwrap(),
            serde_json::json!({})
        );
    }
}

// A Default-state JsonValue property renders with `default` and no skip:
// serde_json::Value implements Default (Null), and there is no predicate to
// compare against it.
#[test]
fn test_default_json_value() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_std(Std::Unqualified),
        {
            struct Blob {
                #[default]
                data: JsonValue,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_default_json_value.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::Blob = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(v.data, serde_json::Value::Null);
        let v: import::Blob = serde_json::from_value(serde_json::json!({"data": [1, 2]})).unwrap();
        assert_eq!(v.data, serde_json::json!([1, 2]));
        assert_eq!(
            serde_json::to_value(import::Blob {
                data: serde_json::Value::Null
            })
            .unwrap(),
            serde_json::json!({"data": null})
        );
    }
}

// A map whose key is a struct containing a float cannot satisfy the Ord and Eq
// constraints required of BTreeMap keys; finalize should return Err.
#[test]
fn test_map_key_struct_with_float() {
    let mut builder = TypespaceBuilder::default();

    let float_id = "float".to_string();
    builder
        .insert(float_id.clone(), Type::Float("f64".to_string()))
        .unwrap();

    let key_id = "key".to_string();
    builder
        .insert(
            key_id.clone(),
            Struct::new()
                .name("Key")
                .properties(vec![StructProperty::new("value", float_id)])
                .build()
                .unwrap(),
        )
        .unwrap();

    let value_id = "value".to_string();
    builder.insert(value_id.clone(), Type::String).unwrap();

    builder
        .insert("map".to_string(), Type::Map(key_id, value_id))
        .unwrap();

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };

    // Of the map-key requirements (Eq, PartialEq, Ord, PartialOrd), floats
    // can satisfy the partial comparisons but not Eq and Ord.
    assert_eq!(conflicts.len(), 2);
    for conflict in &conflicts {
        assert_eq!(conflict.offender, "float");
        assert!(matches!(
            &conflict.origin,
            RequirementOrigin::ContainerParameter { container, relation }
                if container == "map" && matches!(relation, Relation::Key)
        ));
        assert!(matches!(
            &conflict.reason,
            OffenderReason::Primitive { type_name } if type_name == "f64"
        ));
    }
    assert!(matches!(conflicts[0].required, TypespaceTrait::Eq));
    assert!(matches!(conflicts[1].required, TypespaceTrait::Ord));

    assert_eq!(
        conflicts[0].to_string(),
        "type `f64` (id `float`) cannot implement the required trait `Eq`\n    \
         required because `key` passes the requirement to its field `value`\n    \
         required because the container `map` requires `Eq` of its key type"
    );
}

// Inserting two types with the same ID is a caller error.
#[test]
fn test_duplicate_type_id() {
    let mut builder = TypespaceBuilder::default();

    builder.insert("s".to_string(), Type::String).unwrap();
    let err = builder.insert("s".to_string(), Type::Boolean).unwrap_err();
    assert!(matches!(
        err,
        Error::DuplicateTypeId { ref type_id } if type_id == "s"
    ));
}

// Building a named type without a name is a caller error; names come from
// the caller and rendering cannot invent one. A name that was set goes
// through identifier validation, where the empty string fails like any
// other garbage.
#[test]
fn test_missing_type_name() {
    let err = Struct::<String>::new().build().unwrap_err();
    assert!(matches!(
        err,
        Error::MissingTypeName { kind } if kind == "struct"
    ));

    let err = Struct::<String>::new().name("").build().unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidName { kind, ref name, .. } if kind == "struct" && name.is_empty()
    ));
}

// Type, property, and variant names must be plain Rust identifiers:
// keywords (including gen, a keyword only as of edition 2024), raw
// identifiers, and lexical garbage are all rejected at build().
#[test]
fn test_invalid_names() {
    let err = Struct::<String>::new().name("type").build().unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidName { kind, ref name, message }
            if kind == "struct" && name == "type" && message.contains("keyword")
    ));

    let err = Struct::<String>::new().name("gen").build().unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidName { ref name, message, .. }
            if name == "gen" && message.contains("keyword")
    ));

    let err = Struct::<String>::new().name("r#type").build().unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidName { ref name, message, .. }
            if name == "r#type" && message.contains("raw identifiers")
    ));

    let err = Struct::<String>::new()
        .name("not a name")
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::InvalidName { .. }));

    let err = Enum::<String>::new()
        .name("E")
        .tag_type(EnumTagType::External)
        .variants(vec![EnumVariant::new("true", VariantDetails::Unit)])
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::InvalidName { kind, ref name, .. } if kind == "variant" && name == "true"
    ));
}

// An enum's tagging scheme has no presumed default; building without one
// is an error.
#[test]
fn test_missing_tag_type() {
    let err = Enum::<String>::new().name("E").build().unwrap_err();
    assert!(matches!(
        err,
        Error::MissingTagType { ref name } if name == "E"
    ));
}

// Property and variant names must be unique on both the Rust axis and the
// wire axis (the serialized name after any rename).
#[test]
fn test_duplicate_item_names() {
    // Two properties with the same Rust name.
    let err = Struct::new()
        .name("S")
        .properties(vec![
            StructProperty::new("x", "t".to_string()),
            StructProperty::new("x", "t".to_string()),
        ])
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::DuplicateItemName { kind, ref type_name, ref name, axis }
            if kind == "property" && type_name == "S" && name == "x" && axis == NameAxis::Rust
    ));

    // Distinct Rust names colliding on the wire via a rename.
    let err = Struct::new()
        .name("S")
        .properties(vec![
            StructProperty::new("x", "t".to_string()),
            StructProperty::new("y", "t".to_string())
                .with_json_name(StructPropertySerde::Rename("x".to_string())),
        ])
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::DuplicateItemName { ref name, axis, .. }
            if name == "x" && axis == NameAxis::Wire
    ));

    // Two variants with the same Rust name.
    let err = Enum::new()
        .name("E")
        .tag_type(EnumTagType::External)
        .variants(vec![
            EnumVariant::new("A", VariantDetails::<String>::Unit),
            EnumVariant::new("A", VariantDetails::Unit),
        ])
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::DuplicateItemName { kind, ref name, axis, .. }
            if kind == "variant" && name == "A" && axis == NameAxis::Rust
    ));

    // Distinct variant names colliding on the wire via a rename.
    let err = Enum::new()
        .name("E")
        .tag_type(EnumTagType::External)
        .variants(vec![
            EnumVariant::new("A", VariantDetails::<String>::Unit),
            EnumVariant::new("B", VariantDetails::Unit).with_rename("A"),
        ])
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::DuplicateItemName { kind, ref name, axis, .. }
            if kind == "variant" && name == "A" && axis == NameAxis::Wire
    ));
}

// Two types sharing a name is a converter bug caught at validate() and
// finalize(); typespace reports rather than renames.
#[test]
fn test_duplicate_type_names() {
    let mut builder = TypespaceBuilder::default();
    builder
        .insert(
            "first".to_string(),
            Struct::new().name("Twin").build().unwrap(),
        )
        .unwrap();
    builder
        .insert(
            "second".to_string(),
            Struct::new().name("Twin").build().unwrap(),
        )
        .unwrap();

    let Err(Error::DuplicateTypeName {
        name,
        first,
        second,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with a duplicate type name");
    };
    assert_eq!(name, "Twin");
    assert_eq!(first, "first");
    assert_eq!(second, "second");
}

// Type's variants are not sealed, so an unbuilt shape can be smuggled into
// a Type value directly; insertion re-runs the build() checks and rejects
// it.
#[test]
fn test_insert_unbuilt_shape() {
    let mut builder = TypespaceBuilder::default();
    let err = builder
        .insert("sneaky".to_string(), Type::Struct(Struct::new()))
        .unwrap_err();
    assert!(matches!(
        err,
        Error::MissingTypeName { kind } if kind == "struct"
    ));

    let err = builder
        .insert(
            "sneakier".to_string(),
            Type::Enum(Enum::new().name("NoTag")),
        )
        .unwrap_err();
    assert!(matches!(
        err,
        Error::MissingTagType { ref name } if name == "NoTag"
    ));
}

// A tuple struct with no fixed fields is a second way to write a type
// that already exists: `UnitStruct` if there is no rest, `NewtypeStruct`
// over the sequence type if there is. `build()` rejects both, naming the
// alternative.
#[test]
fn test_fieldless_tuple_struct() {
    let err = TupleStruct::<String>::new().name("T").build().unwrap_err();
    assert!(matches!(
        err,
        Error::FieldlessTupleStruct { ref name, alternative }
            if name == "T" && alternative == "`UnitStruct`"
    ));

    let err = TupleStruct::new()
        .name("T")
        .rest("seq".to_string())
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::FieldlessTupleStruct { ref name, alternative }
            if name == "T" && alternative == "`NewtypeStruct` over the sequence type"
    ));
}

// Before `TupleStruct::validate` rejected zero fields, a fieldless tuple
// struct whose rest referred back to itself (directly, or mutually
// through a pair) could be inserted into a `TypespaceBuilder` and would
// overflow the stack at `finalize()`: `default_impl_tuple_struct` walks
// the rest as the whole input array when there are no fixed fields to
// split off, so the recursion never narrows, and unlike the other
// self-referential kinds (newtype struct, type alias, Option, Box) it
// is not covered by the expansion guard.
//
// `build()` rejects a fieldless tuple struct before it can be
// inserted at all, regardless of what its rest resolves to, so this
// path cannot be constructed through the builder API well enough to
// reach `finalize()`, let alone overflow.
#[test]
fn test_fieldless_tuple_struct_self_reference_would_have_overflowed() {
    // A tuple struct whose rest is itself.
    let err = TupleStruct::new()
        .name("T1")
        .rest("t1".to_string())
        .build()
        .unwrap_err();
    assert!(matches!(
        err,
        Error::FieldlessTupleStruct { ref name, alternative }
            if name == "T1" && alternative == "`NewtypeStruct` over the sequence type"
    ));

    // A mutual pair: T1's rest is T2, T2's rest is T1.
    let err = TupleStruct::new()
        .name("T1")
        .rest("t2".to_string())
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::FieldlessTupleStruct { ref name, .. } if name == "T1"));
    let err = TupleStruct::new()
        .name("T2")
        .rest("t1".to_string())
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::FieldlessTupleStruct { ref name, .. } if name == "T2"));
}

// A configured map type carries its own key-trait demands: a hash map
// requires Hash and Eq of its keys--not Ord--and conflicts name exactly
// the configured traits.
#[test]
fn test_map_key_traits_override() {
    let settings = Settings::minimal().with_map_type(ContainerType::hash_map());
    let builder = typespace_builder!(settings, {
        struct Holder {
            m: Map<f64, String>,
        }
    });

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };

    // Floats satisfy PartialEq but neither Eq nor Hash; Ord is not
    // demanded at all.
    assert_eq!(conflicts.len(), 2);
    assert!(matches!(conflicts[0].required, TypespaceTrait::Eq));
    assert!(matches!(conflicts[1].required, TypespaceTrait::Hash));
}

// Referencing a type ID for which no type was inserted is a caller error.
#[test]
fn test_unknown_type_id() {
    let mut builder = TypespaceBuilder::default();

    builder
        .insert("v".to_string(), Type::Vec("missing".to_string()))
        .unwrap();
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail");
    };
    assert!(matches!(
        err,
        Error::UnknownTypeId { ref type_id, ref child_id }
            if type_id == "v" && child_id == "missing"
    ));
}

// Test a some simple cyclic types.
#[test]
fn test_cycles() {
    let mut builder = TypespaceBuilder::new(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize),
    );

    let mut id = 0;

    let mut next = || {
        id += 1;
        id
    };

    let struct_a_id = next();
    builder
        .insert(
            struct_a_id,
            Struct::new()
                .name("A")
                .properties(vec![
                    StructProperty::new("a", struct_a_id).with_state(StructPropertyState::Optional),
                ])
                .build()
                .unwrap(),
        )
        .unwrap();

    let b_id = next();
    let c_id = next();
    builder
        .insert(
            b_id,
            Struct::new()
                .name("B")
                .properties(vec![
                    StructProperty::new("c", c_id).with_state(StructPropertyState::Optional),
                ])
                .build()
                .unwrap(),
        )
        .unwrap();
    builder
        .insert(
            c_id,
            Struct::new()
                .name("C")
                .properties(vec![
                    StructProperty::new("b", b_id).with_state(StructPropertyState::Optional),
                ])
                .build()
                .unwrap(),
        )
        .unwrap();

    let ts = builder
        .finalize(|_: &i32| next())
        .expect("finalize typespace");

    #[check_and_include("tests/output/test_cycles.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let value = serde_json::json!({
            "a": {
                "a": {}
            }
        });
        let value = serde_json::from_value::<import::A>(value).unwrap();
        assert!(value.a.is_some());
        assert!(value.a.as_ref().unwrap().a.is_some());
        assert!(value.a.unwrap().a.unwrap().a.is_none());

        // A with a nested A that has no 'a' field (absent = None).
        let a: import::A = serde_json::from_str(r#"{"a": {}}"#).unwrap();
        assert!(a.a.is_some());
        assert!(a.a.unwrap().a.is_none());

        // B and C cycle: B with absent 'c', C with nested B with absent 'c'.
        let _b: import::B = serde_json::from_str(r#"{}"#).unwrap();
        let _c: import::C = serde_json::from_str(r#"{"b": {}}"#).unwrap();
    }
}

// A cycle made up entirely of anonymous nodes has no name anywhere to
// terminate its code generation: `Outer = Vec<Inner>` and `Inner = Vec<Outer>`
// would each expand into the other forever. Neither node is infinitely sized
// (`Vec` is heap indirection), so `break_cycles` leaves them alone; this is a
// distinct problem from containment.
#[test]
fn test_anonymous_cycle_rejected() {
    let mut builder = typespace_builder!(Settings::minimal(), {
        struct S {
            outer: Outer,
        }
    });

    // The two container nodes refer to each other, which the macro
    // has no way to write: `Outer = Vec<Inner>` and
    // `Inner = Vec<Outer>` are anonymous nodes, not items.
    builder
        .insert("Outer".to_string(), Type::Vec("Inner".to_string()))
        .unwrap();
    builder
        .insert("Inner".to_string(), Type::Vec("Outer".to_string()))
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail");
    };
    let Error::AnonymousCycle { type_id, child_id } = err else {
        panic!("expected AnonymousCycle, got: {err}");
    };
    let edge = [type_id, child_id]
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        edge,
        ["Inner".to_string(), "Outer".to_string()]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
    );
}

// A cycle through a named type is neither a containment cycle (Vec is
// heap-allocated) nor a code-generation cycle (A is a named type).
#[test]
fn test_named_cycle_finalizes() {
    let builder = typespace_builder!(Settings::minimal(), {
        struct A {
            b: Vec<A>,
        }
    });

    builder.finalize(no_cycles).expect("finalize succeeds");
}

/// `make_box_id` is called at most once for a type, however many edges
/// into it the walk cuts: `A` closes a cycle through two other types,
/// and `D` through two of its own fields.
#[test]
fn make_box_id_is_called_once_per_boxed_type() {
    let builder = typespace_builder!(Settings::minimal(), {
        struct A {
            b: B,
            c: C,
        }
        struct B {
            a: A,
        }
        struct C {
            a: A,
        }
        struct D {
            x: D,
            y: D,
        }
    });

    let mut calls = std::collections::BTreeMap::<String, usize>::new();
    builder
        .finalize(|id: &String| {
            *calls.entry(id.clone()).or_default() += 1;
            format!("Box<{id}>")
        })
        .expect("finalize succeeds");

    assert_eq!(calls.get("A"), Some(&1), "{calls:?}");
    assert_eq!(calls.get("D"), Some(&1), "{calls:?}");
    assert!(calls.values().all(|&calls| calls == 1), "{calls:?}");
}

/// We check for containment cycles before checking for representation cycles,
/// but insertion of a Box only makes an existing cycle longer.
#[test]
fn test_anonymous_cycle_after_boxing_rejected() {
    let mut builder = TypespaceBuilder::default();

    builder
        .insert("Outer".to_string(), Type::Tuple(vec!["Inner".to_string()]))
        .unwrap();
    builder
        .insert("Inner".to_string(), Type::Tuple(vec!["Outer".to_string()]))
        .unwrap();

    let mut box_count = 0;
    let mut make_box_id = |_: &String| {
        box_count += 1;
        format!("Box{box_count}")
    };

    let Err(err) = builder.finalize(&mut make_box_id) else {
        panic!("expected finalize to fail");
    };
    assert!(matches!(err, Error::AnonymousCycle { .. }));
}

// Container overrides replace the rendered map/set/vec types; a
// string-to-JSON-value map is always ::serde_json::Map regardless of the
// map override.
#[test]
fn test_container_overrides() {
    // HashMap wants hashing of its keys, not ordering; BTreeSet keeps
    // the ordered-comparison demands.
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_map_type(ContainerType::hash_map())
        .with_set_type(ContainerType::btree_set())
        .with_vec_type(ContainerType::new(
            "::std::collections::VecDeque",
            [TypespaceTraitSet::empty()],
        ));
    let builder = typespace_builder!(settings, {
        struct Containers {
            a_map: Map<String, u32>,
            a_set: Set<String>,
            a_vec: Vec<String>,
            an_obj: Map<String, JsonValue>,
        }

        // Default-state fields exercise the is_empty path against the
        // overridden container types (and the ::serde_json::Map special
        // case).
        struct ContainerDefaults {
            #[default]
            a_map: Map<String, u32>,
            #[default]
            a_set: Set<String>,
            #[default]
            a_vec: Vec<String>,
            #[default]
            an_obj: Map<String, JsonValue>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_container_overrides.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::Containers = serde_json::from_value(serde_json::json!({
            "a_map": {"k": 1},
            "a_set": ["b", "a", "b"],
            "a_vec": ["x", "y"],
            "an_obj": {"any": ["thing"]},
        }))
        .unwrap();

        let map: &std::collections::HashMap<String, u32> = &v.a_map;
        assert_eq!(map["k"], 1);
        let set: &std::collections::BTreeSet<String> = &v.a_set;
        assert_eq!(set.len(), 2);
        let vec: &std::collections::VecDeque<String> = &v.a_vec;
        assert_eq!(vec.len(), 2);
        let obj: &serde_json::Map<String, serde_json::Value> = &v.an_obj;
        assert_eq!(obj["any"], serde_json::json!(["thing"]));

        // All fields at their defaults serialize to an empty object.
        let d: import::ContainerDefaults = serde_json::from_value(serde_json::json!({})).unwrap();
        assert_eq!(serde_json::to_value(&d).unwrap(), serde_json::json!({}));
    }
}

// Traits requested via with_required_trait seed every named type and are
// realized as derives; a foreign derive is appended verbatim.
#[test]
fn test_trait_impls() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(typespace::TypespaceTrait::Serialize)
        .with_required_trait(typespace::TypespaceTrait::Deserialize)
        .with_required_trait(typespace::TypespaceTrait::Clone)
        .with_required_trait(typespace::TypespaceTrait::Debug)
        .with_required_trait(typespace::TypespaceTrait::PartialEq)
        .with_required_trait(typespace::TypespaceTrait::Eq)
        .with_required_trait(typespace::TypespaceTrait::Hash)
        .with_derive(ForeignTrait::new("::typespace_test_macro::ForeignDerive").unwrap());
    let builder = typespace_builder!(settings, {
        struct Widget {
            name: String,
            tags: Vec<String>,
        }

        enum Gadget {
            Off,
            On(u32),
        }

        struct Wrapper(String);

        #[json = "marker"]
        struct Marker;

        struct Pair(String, u32);

        type Named = String;
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_trait_impls.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        // Clone, PartialEq/Eq, and Hash from with_required_trait; the foreign
        // derive expands to nothing.
        let v: import::Widget = serde_json::from_str(r#"{"name": "w", "tags": ["a"]}"#).unwrap();
        let w = v.clone();
        assert_eq!(v, w);
        let mut hashset = std::collections::HashSet::new();
        hashset.insert(v);

        let g: import::Gadget = serde_json::from_str(r#"{"On": 3}"#).unwrap();
        assert_eq!(g.clone(), g);
        assert!(format!("{g:?}").contains("On"));

        let n: import::Wrapper = serde_json::from_str(r#""hi""#).unwrap();
        assert_eq!(n.clone(), n);

        let m = import::Marker;
        assert_eq!(m.clone(), m);

        let p: import::Pair = serde_json::from_str(r#"["x", 1]"#).unwrap();
        assert_eq!(p.clone(), p);
    }
}

// A trait requested via with_trait_impl propagates into contained types and
// surfaces an error when a leaf type cannot satisfy it.
#[test]
fn test_trait_impls_conflict() {
    let settings = Settings::minimal().with_required_trait(typespace::TypespaceTrait::Eq);
    let builder = typespace_builder!(settings, {
        struct Holder {
            value: f64,
        }
    });

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };

    // The requested Eq propagates into Holder's field and fails there.
    assert_eq!(conflicts.len(), 1);
    let conflict = &conflicts[0];
    assert!(matches!(conflict.required, TypespaceTrait::Eq));
    assert!(matches!(conflict.origin, RequirementOrigin::GlobalSettings));
    assert_eq!(conflict.offender, "f64");
    assert_eq!(
        conflict.to_string(),
        "type `f64` (id `f64`) cannot implement the required trait `Eq`\n    \
         required because `Holder` passes the requirement to its field `value`\n    \
         required because global settings require `Eq` of all types"
    );
}

// A per-type extra derive that isn't a valid Rust path is rejected at
// finalize. (A crate-wide one cannot be made: `ForeignTrait::new`
// refuses it.)
#[test]
fn test_invalid_derive() {
    let builder = typespace_builder!(Settings::minimal(), {
        #[derive = ["not a path!"]]
        struct Widget {
            x: u32,
        }
    });

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail");
    };
    assert!(matches!(
        err,
        Error::InvalidDerive { ref derive, .. } if derive == "not a path!"
    ));
}

// The acceptance test for conflict path rendering: a BTreeSet whose elements
// are structs containing Vec<f64>. The comparison requirements the set
// imposes on its elements propagate through the struct and the vec to the
// float, and the reported chain names every hop.
#[test]
fn test_set_element_float_path() {
    let mut builder =
        TypespaceBuilder::new(Settings::minimal().with_set_type(ContainerType::btree_set()));

    let float_id = "float".to_string();
    builder
        .insert(float_id.clone(), Type::Float("f64".to_string()))
        .unwrap();

    let vec_id = "vec".to_string();
    builder
        .insert(vec_id.clone(), Type::Vec(float_id.clone()))
        .unwrap();

    let sample_id = "Sample".to_string();
    builder
        .insert(
            sample_id.clone(),
            Struct::new()
                .name("Sample")
                .properties(vec![StructProperty::new("values", vec_id.clone())])
                .build()
                .unwrap(),
        )
        .unwrap();

    builder
        .insert("set".to_string(), Type::Set(sample_id.clone()))
        .unwrap();

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };

    assert_eq!(conflicts.len(), 2);
    assert!(matches!(conflicts[0].required, TypespaceTrait::Eq));
    assert!(matches!(conflicts[1].required, TypespaceTrait::Ord));
    assert_eq!(
        conflicts[0].to_string(),
        "type `f64` (id `float`) cannot implement the required trait `Eq`\n    \
         required because `vec` passes the requirement to its element type\n    \
         required because `Sample` passes the requirement to its field `values`\n    \
         required because the container `set` requires `Eq` of its element \
         type"
    );
}

// A native type used as a map key must declare the comparison traits; a
// missing declaration is a reportable, fixable conflict rather than a
// panic. validate() reports the same conflicts without consuming the
// builder.
#[test]
fn test_native_map_key() {
    // chrono::NaiveDate does implement Ord and friends, but this consumer
    // neglected to declare them.
    let undeclared = [
        TypespaceTrait::Clone,
        TypespaceTrait::Debug,
        TypespaceTrait::Serialize,
        TypespaceTrait::Deserialize,
        TypespaceTrait::Display,
        TypespaceTrait::FromStr,
    ]
    .into_iter()
    .collect::<TypespaceTraitSet>();

    let mut builder = TypespaceBuilder::default();
    builder
        .insert(
            "date".to_string(),
            Type::Native(Native::new("chrono::NaiveDate", undeclared, Vec::new())),
        )
        .unwrap();
    builder.insert("value".to_string(), Type::String).unwrap();
    builder
        .insert(
            "map".to_string(),
            Type::Map("date".to_string(), "value".to_string()),
        )
        .unwrap();

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };
    assert_eq!(conflicts.len(), 4);
    for conflict in &conflicts {
        assert_eq!(conflict.offender, "date");
        assert!(matches!(
            &conflict.origin,
            RequirementOrigin::ContainerParameter { container, relation }
                if container == "map" && matches!(relation, Relation::Key)
        ));
        assert!(matches!(
            &conflict.reason,
            OffenderReason::NativeMissingImpl { type_name } if type_name == "chrono::NaiveDate"
        ));
        assert!(conflict.path.is_empty());
    }
    assert_eq!(
        conflicts[0].to_string(),
        "native type `chrono::NaiveDate` (id `date`) does not declare the \
         required trait `Eq`\n    \
         required because the container `map` requires `Eq` of its key \
         type"
    );

    // Declaring the comparison impls fixes the conflict.
    let declared = [
        TypespaceTrait::Clone,
        TypespaceTrait::Debug,
        TypespaceTrait::Serialize,
        TypespaceTrait::Deserialize,
        TypespaceTrait::Display,
        TypespaceTrait::FromStr,
        TypespaceTrait::Eq,
        TypespaceTrait::PartialEq,
        TypespaceTrait::Ord,
        TypespaceTrait::PartialOrd,
    ]
    .into_iter()
    .collect::<TypespaceTraitSet>();

    let mut builder = TypespaceBuilder::default();
    builder
        .insert(
            "date".to_string(),
            Type::Native(Native::new("chrono::NaiveDate", declared, Vec::new())),
        )
        .unwrap();
    builder.insert("value".to_string(), Type::String).unwrap();
    builder
        .insert(
            "map".to_string(),
            Type::Map("date".to_string(), "value".to_string()),
        )
        .unwrap();

    builder.finalize(no_cycles).expect("finalize passes");
}

// Tests for `Type::Never` in composite positions: containers, the
// optional and nullable property states, tuples, arrays, generated item
// bodies, aliases, and nesting. The bare `!` struct property is covered
// by test_never_field above.

// The settings these tests share: the serde traits the round-trip
// assertions need, plus Debug so failures print something useful.
fn never_settings() -> Settings {
    Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_required_trait(TypespaceTrait::Debug)
}

// `Vec<!>` is the "array that must be empty" case: the element type can
// never be produced, so an empty vec round-trips and any element fails
// in both directions.
#[test]
fn test_never_in_vec() {
    let builder = typespace_builder!(never_settings(), {
        struct VecHolder {
            values: Vec<!>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_vec.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::VecHolder { values: Vec::new() };
        assert_eq!(serde_json::to_string(&empty).unwrap(), r#"{"values":[]}"#);
        assert!(serde_json::from_str::<import::VecHolder>(r#"{"values":[]}"#).is_ok());

        // Any element on the wire fails to deserialize.
        assert!(serde_json::from_str::<import::VecHolder>(r#"{"values":[null]}"#).is_err());
        assert!(serde_json::from_str::<import::VecHolder>(r#"{"values":[1]}"#).is_err());
    }
}

// `Set<!>` makes the same "must be empty" claim as `Vec<!>`, through
// the set container.
#[test]
fn test_never_in_set() {
    let builder = typespace_builder!(never_settings(), {
        struct SetHolder {
            values: Set<!>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_set.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::SetHolder { values: Vec::new() };
        assert_eq!(serde_json::to_string(&empty).unwrap(), r#"{"values":[]}"#);
        assert!(serde_json::from_str::<import::SetHolder>(r#"{"values":[]}"#).is_ok());
        assert!(serde_json::from_str::<import::SetHolder>(r#"{"values":[null]}"#).is_err());
        assert!(serde_json::from_str::<import::SetHolder>(r#"{"values":[1]}"#).is_err());
    }
}

// `Map<String, !>` is a map that must be empty: no value can be
// produced, so no entry can exist.
#[test]
fn test_never_in_map_value() {
    let builder = typespace_builder!(never_settings(), {
        struct MapValueHolder {
            entries: Map<String, !>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_map_value.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::MapValueHolder {
            entries: std::collections::BTreeMap::new(),
        };
        assert_eq!(serde_json::to_string(&empty).unwrap(), r#"{"entries":{}}"#);
        assert!(serde_json::from_str::<import::MapValueHolder>(r#"{"entries":{}}"#).is_ok());

        assert!(
            serde_json::from_str::<import::MapValueHolder>(r#"{"entries":{"k":null}}"#).is_err()
        );
    }
}

// `Map<!, String>` is the mirror case: no key can be produced, so the
// map must be empty.
#[test]
fn test_never_in_map_key() {
    let builder = typespace_builder!(never_settings(), {
        struct MapKeyHolder {
            entries: Map<!, String>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_map_key.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::MapKeyHolder {
            entries: std::collections::BTreeMap::new(),
        };
        assert_eq!(serde_json::to_string(&empty).unwrap(), r#"{"entries":{}}"#);
        assert!(serde_json::from_str::<import::MapKeyHolder>(r#"{"entries":{}}"#).is_ok());
        assert!(serde_json::from_str::<import::MapKeyHolder>(r#"{"entries":{"k":"v"}}"#).is_err());
    }
}

// An `Option<!>` property that must be present may be null and nothing
// else: null round-trips, a present value does not.
#[test]
fn test_never_nullable() {
    let builder = typespace_builder!(never_settings(), {
        struct NullableHolder {
            value: Nullable<!>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_nullable.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let null = import::NullableHolder { value: None };
        assert_eq!(serde_json::to_string(&null).unwrap(), r#"{"value":null}"#);
        assert!(serde_json::from_str::<import::NullableHolder>(r#"{"value":null}"#).is_ok());

        assert!(serde_json::from_str::<import::NullableHolder>(r#"{"value":1}"#).is_err());

        // The property is required, so omitting it is an error.
        assert!(serde_json::from_str::<import::NullableHolder>("{}").is_err());
    }
}

// A `!` property that may be absent behaves exactly like the bare `!`
// property: the state does not change what a value that cannot exist
// does on the wire.
#[test]
fn test_never_optional() {
    let builder = typespace_builder!(never_settings(), {
        struct OptionalHolder {
            value: Optional<!>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_optional.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let value = import::OptionalHolder {
            value: ::json_serde::Absent,
        };
        assert_eq!(serde_json::to_string(&value).unwrap(), "{}");
        assert!(serde_json::from_str::<import::OptionalHolder>("{}").is_ok());
        assert!(serde_json::from_str::<import::OptionalHolder>(r#"{"value":null}"#).is_err());
    }
}

/// A flattened property cannot be omitted, so `!` there is rejected.
#[test]
#[ignore]
fn test_never_flattened_property() {
    let builder = typespace_builder!(never_settings(), {
        struct FlatHolder {
            keep: u32,
            #[flatten]
            gone: Optional<!>,
        }
    });

    let Err(Error::NeverInValuePosition { position, name, .. }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "property");
    assert_eq!(name, "gone");
}

// A `!` property in the Default state has no default to fall back to.
#[test]
fn test_never_default_property() {
    let builder = typespace_builder!(never_settings(), {
        struct DefaultHolder {
            #[default]
            value: !,
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "property");
    assert_eq!(name, "value");
    assert_eq!(type_id, "DefaultHolder");
}

// A `!` property in the DefaultValue state cannot hold the given value.
#[test]
fn test_never_default_value_property() {
    let builder = typespace_builder!(never_settings(), {
        struct DefaultValueHolder {
            #[default = null]
            value: !,
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "property");
    assert_eq!(name, "value");
    assert_eq!(type_id, "DefaultValueHolder");
}

// A whole-type default value cannot supply a value for an `Optional<!>`
// property: the field is always absent, and the walk refuses the value as
// it does for any `!`.
#[test]
fn test_never_optional_property_with_a_default_value() {
    let builder = typespace_builder!(never_settings(), {
        #[default = { "value": null }]
        struct Holder {
            value: Optional<!>,
        }
    });

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to refuse a value for an absent property");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

// An `Option<!>` property that may be absent accepts both wire forms it
// names, omitted and null, and nothing else.
#[test]
fn test_never_optional_nullable() {
    let builder = typespace_builder!(never_settings(), {
        struct OptionalNullableHolder {
            value: OptionalNullable<!>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_optional_nullable.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let absent = import::OptionalNullableHolder { value: None };
        assert_eq!(serde_json::to_string(&absent).unwrap(), "{}");

        assert!(serde_json::from_str::<import::OptionalNullableHolder>("{}").is_ok());
        assert!(
            serde_json::from_str::<import::OptionalNullableHolder>(r#"{"value":null}"#).is_ok()
        );
        assert!(serde_json::from_str::<import::OptionalNullableHolder>(r#"{"value":1}"#).is_err());
    }
}

// `Box<T>` is transparent on the wire, so a `Box<!>` property would be
// wire-identical to a bare `!` property but escape the skip logic that
// makes a bare `!` property work (it only recognizes a property whose
// immediate type is `Type::Never`). typespace rejects the wrapping
// outright rather than render a struct that can never serialize or
// deserialize.
#[test]
fn test_never_in_box() {
    let builder = typespace_builder!(never_settings(), {
        struct BoxHolder {
            value: Box<!>,
        }
    });

    let Err(Error::NeverInTransparentWrapper { wrapper, type_id }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInTransparentWrapper");
    };
    assert_eq!(wrapper, "Box");
    assert_eq!(type_id, "Box<Never>");
}

// A tuple component is a value position: rejected.
#[test]
fn test_never_in_tuple() {
    let builder = typespace_builder!(never_settings(), {
        struct TupleHolder {
            value: (u32, !),
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "tuple component");
    assert_eq!(name, "1");
    assert_eq!(type_id, "(u32, Never)");
}

// A zero-length array of `!` is the only inhabited fixed-size array of
// it: it round-trips as an empty JSON array.
#[test]
fn test_never_in_array_zero() {
    let builder = typespace_builder!(never_settings(), {
        struct ArrayZeroHolder {
            values: [!; 0],
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_array_zero.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let value = import::ArrayZeroHolder { values: [] };
        assert_eq!(serde_json::to_string(&value).unwrap(), r#"{"values":[]}"#);
        assert!(serde_json::from_str::<import::ArrayZeroHolder>(r#"{"values":[]}"#).is_ok());
        assert!(serde_json::from_str::<import::ArrayZeroHolder>(r#"{"values":[null]}"#).is_err());
    }
}

// A non-empty fixed-size array element is a value position: rejected.
#[test]
fn test_never_in_array_three() {
    let builder = typespace_builder!(never_settings(), {
        struct ArrayThreeHolder {
            values: [!; 3],
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "array element");
    assert_eq!(name, "item");
    assert_eq!(type_id, "[Never; 3]");
}

// A newtype struct wrapping `!` would be transparent on the wire, so it
// would be wire-identical to a bare `!` property but escape the skip
// logic that makes a bare `!` property work (it only recognizes a
// property whose immediate type is `Type::Never`). typespace rejects
// the wrapping outright rather than render a type that can never
// serialize or deserialize.
#[test]
fn test_never_newtype_struct() {
    let builder = typespace_builder!(never_settings(), {
        struct NeverNewtype(!);
    });

    let Err(Error::NeverInTransparentWrapper { wrapper, type_id }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInTransparentWrapper");
    };
    assert_eq!(wrapper, "newtype struct");
    assert_eq!(type_id, "NeverNewtype");
}

// A tuple struct field is a value position: rejected.
#[test]
fn test_never_tuple_struct() {
    let builder = typespace_builder!(never_settings(), {
        struct NeverTupleStruct(u32, !);
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "tuple struct field");
    assert_eq!(name, "1");
    assert_eq!(type_id, "NeverTupleStruct");
}

// A `!` in a tuple struct's rest slot is rejected as a field is.
#[test]
fn test_never_tuple_struct_rest() {
    let builder = typespace_builder!(never_settings(), {
        struct RestTupleStruct(u32, #[flatten] !);
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "tuple struct field");
    assert_eq!(name, "1");
    assert_eq!(type_id, "RestTupleStruct");
}

// An enum variant's item payload is a value position: rejected.
#[test]
fn test_never_enum_item_variant() {
    let builder = typespace_builder!(never_settings(), {
        enum ItemEnum {
            Gone(!),
            Kept(u32),
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "variant payload");
    assert_eq!(name, "Gone");
    assert_eq!(type_id, "ItemEnum");
}

// An enum variant's tuple payload component is a value position:
// rejected.
#[test]
fn test_never_enum_tuple_variant() {
    let builder = typespace_builder!(never_settings(), {
        enum TupleEnum {
            Gone(u32, !),
            Kept(u32),
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "variant payload component");
    assert_eq!(name, "Gone.1");
    assert_eq!(type_id, "TupleEnum");
}

// A struct-shaped variant's required field is a value position:
// rejected.
#[test]
fn test_never_enum_struct_variant() {
    let builder = typespace_builder!(never_settings(), {
        enum StructEnum {
            Gone { gone: ! },
            Kept(u32),
        }
    });

    let Err(Error::NeverInValuePosition {
        position,
        name,
        type_id,
    }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInValuePosition");
    };
    assert_eq!(position, "variant property");
    assert_eq!(name, "Gone.gone");
    assert_eq!(type_id, "StructEnum");
}

// A struct-shaped variant's `!` field that may be absent leaves the
// variant selectable, with the field always omitted.
#[test]
fn test_never_optional_enum_struct_variant() {
    let builder = typespace_builder!(never_settings(), {
        enum OptionalStructEnum {
            Gone { gone: Optional<!> },
            Kept(u32),
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_optional_enum_struct_variant.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let gone = import::OptionalStructEnum::Gone {
            gone: ::json_serde::Absent,
        };
        assert_eq!(serde_json::to_string(&gone).unwrap(), r#"{"Gone":{}}"#);
        assert!(serde_json::from_str::<import::OptionalStructEnum>(r#"{"Gone":{}}"#).is_ok());
        assert!(
            serde_json::from_str::<import::OptionalStructEnum>(r#"{"Gone":{"gone":null}}"#)
                .is_err()
        );

        let kept = import::OptionalStructEnum::Kept(1);
        assert_eq!(serde_json::to_string(&kept).unwrap(), r#"{"Kept":1}"#);
        assert!(serde_json::from_str::<import::OptionalStructEnum>(r#"{"Kept":1}"#).is_ok());
    }
}

// A type alias is transparent, so an alias for `!` would be
// wire-identical to a bare `!` property but escape the skip logic that
// makes a bare `!` property work (it only recognizes a property whose
// immediate type is `Type::Never`). typespace rejects the alias outright
// rather than render a struct that can never serialize or deserialize.
#[test]
fn test_never_type_alias() {
    let builder = typespace_builder!(never_settings(), {
        type NeverAlias = !;

        struct AliasHolder {
            value: NeverAlias,
        }
    });

    let Err(Error::NeverInTransparentWrapper { wrapper, type_id }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInTransparentWrapper");
    };
    assert_eq!(wrapper, "type alias");
    assert_eq!(type_id, "NeverAlias");
}

// Nesting does not change the rule: the outer vec may hold empty inner
// vecs, and nothing deeper than that can exist.
#[test]
fn test_never_in_nested_vec() {
    let builder = typespace_builder!(never_settings(), {
        struct NestedHolder {
            values: Vec<Vec<!>>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_nested_vec.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::NestedHolder { values: Vec::new() };
        assert_eq!(serde_json::to_string(&empty).unwrap(), r#"{"values":[]}"#);

        let one_empty = import::NestedHolder {
            values: vec![Vec::new()],
        };
        assert_eq!(
            serde_json::to_string(&one_empty).unwrap(),
            r#"{"values":[[]]}"#
        );

        assert!(serde_json::from_str::<import::NestedHolder>(r#"{"values":[]}"#).is_ok());
        assert!(serde_json::from_str::<import::NestedHolder>(r#"{"values":[[]]}"#).is_ok());
        assert!(serde_json::from_str::<import::NestedHolder>(r#"{"values":[[1]]}"#).is_err());
    }
}

// An optional property whose type is `Vec<!>` may be omitted or an
// empty array.
#[test]
fn test_never_optional_vec() {
    let builder = typespace_builder!(never_settings(), {
        struct OptionalVecHolder {
            values: Optional<Vec<!>>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_optional_vec.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::OptionalVecHolder { values: Vec::new() };
        assert_eq!(serde_json::to_string(&empty).unwrap(), "{}");

        assert!(serde_json::from_str::<import::OptionalVecHolder>("{}").is_ok());
        assert!(serde_json::from_str::<import::OptionalVecHolder>(r#"{"values":[]}"#).is_ok());
        assert!(serde_json::from_str::<import::OptionalVecHolder>(r#"{"values":[1]}"#).is_err());
    }
}

// An unwrapped optional container renders `#[serde(default)]`, so the
// container type must implement `Default` when the struct deserializes.
// Finalize refuses a container declared without it rather than leaving the
// failure to the consumer's build; wrapping the container in an `Option`
// removes the obligation.
#[test]
fn optional_container_without_default_is_refused_at_finalize() {
    let vec_without_default =
        ContainerType::vec().with_provision(TypespaceTrait::Default, TraitProvision::Never);
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_vec_type(vec_without_default.clone());
    let builder = typespace_builder!(settings, {
        struct Holder {
            values: Optional<Vec<String>>,
        }
    });
    builder
        .finalize(no_cycles)
        .map(|_| ())
        .expect_err("an unwrapped optional container needs Default");

    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_vec_type(vec_without_default)
        .with_optional_container(OptionalContainer::AbsentAsNone);
    let builder = typespace_builder!(settings, {
        struct Holder {
            values: Optional<Vec<String>>,
        }
    });
    builder
        .finalize(no_cycles)
        .map(|_| ())
        .expect("an Option-wrapped container owes nothing");
}

// The representations of optional container, unit, and flattened fields,
// one module per setting. Each struct has the same fields:
// - optional_vec, optional_set, optional_map: containers that may be absent
// - optional_unit: a unit field that may be absent
// - required_vec: a container that must be present
// - default_vec: a container in the Default state
// - inner: a flattened struct that may be absent
// and a whole-type default value that supplies every one of them, so the
// `Default` impl shows how each field is filled.
fn optional_field_codespace() -> proc_macro2::TokenStream {
    let absent_as_empty = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_desired_trait(TypespaceTrait::Default)
        .with_optional_container(OptionalContainer::AbsentAsEmpty)
        .with_optional_unit(OptionalUnit::AbsentAsUnit);
    let absent_as_empty = typespace_builder!(absent_as_empty, {
        struct Inner {
            a: u32,
        }
        #[default = {
            optional_vec: ["x"],
            optional_set: ["x"],
            optional_map: { "m": 1 },
            optional_unit: null,
            required_vec: ["y"],
            default_vec: ["z"],
            a: 7,
        }]
        struct AbsentAsEmpty {
            optional_vec: Optional<Vec<String>>,
            optional_set: Optional<Set<String>>,
            optional_map: Optional<Map<String, u32>>,
            optional_unit: Optional<()>,
            required_vec: Vec<String>,
            #[default]
            default_vec: Vec<String>,
            #[flatten]
            inner: Optional<Inner>,
        }
    });

    let absent_as_none = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_desired_trait(TypespaceTrait::Default)
        .with_optional_container(OptionalContainer::AbsentAsNone)
        .with_optional_unit(OptionalUnit::AbsentAsNone);
    let absent_as_none = typespace_builder!(absent_as_none, {
        struct Inner {
            a: u32,
        }
        #[default = {
            optional_vec: ["x"],
            optional_set: ["x"],
            optional_map: { "m": 1 },
            optional_unit: null,
            required_vec: ["y"],
            default_vec: ["z"],
            a: 7,
        }]
        struct AbsentAsNone {
            optional_vec: Optional<Vec<String>>,
            optional_set: Optional<Set<String>>,
            optional_map: Optional<Map<String, u32>>,
            optional_unit: Optional<()>,
            required_vec: Vec<String>,
            #[default]
            default_vec: Vec<String>,
            #[flatten]
            inner: Optional<Inner>,
        }
    });

    let builders = [
        ("AbsentAsEmpty", absent_as_empty),
        ("AbsentAsNone", absent_as_none),
    ];

    let mut codespace = Codespace::default();
    for (name, builder) in builders {
        let ts = builder.finalize(no_cycles).unwrap();
        let modname = heck::ToSnakeCase::to_snake_case(name);
        let modname_ident = format_ident!("{modname}");
        let m = common::codespace(&ts).into_root_mod();

        let root_mod = codespace.get_root_mod();
        root_mod.replace_mod(modname, m);
        root_mod.add_item(
            name,
            quote! {
                pub use #modname_ident::*;
            },
        );
    }
    codespace.into_stream()
}

#[test]
fn test_optional_fields() {
    let out = optional_field_codespace();

    #[check_and_include("tests/output/test_optional_fields.rs", out)]
    fn inner() {
        // An absent container or unit is its own default, and an absent
        // flattened struct is None.
        let v: import::AbsentAsEmpty = serde_json::from_str(r#"{"required_vec": []}"#).unwrap();
        assert!(v.optional_vec.is_empty());
        assert!(v.optional_map.is_empty());
        assert_eq!(v.optional_unit, ());
        assert!(v.inner.is_none());
        // Empty containers are not written back; the unit is written as null.
        assert_eq!(
            serde_json::to_string(&v).unwrap(),
            r#"{"optional_unit":null,"required_vec":[]}"#
        );
        // null is not a container.
        assert!(
            serde_json::from_str::<import::AbsentAsEmpty>(
                r#"{"required_vec": [], "optional_vec": null}"#
            )
            .is_err()
        );
        // The whole-type default fills every field directly.
        let d = import::AbsentAsEmpty::default();
        assert_eq!(d.optional_vec, vec!["x".to_string()]);
        assert_eq!(d.inner, Some(import::absent_as_empty::Inner { a: 7 }));

        // Under AbsentAsNone absence is None, presence is Some, and null is
        // rejected.
        let v: import::AbsentAsNone = serde_json::from_str(r#"{"required_vec": []}"#).unwrap();
        assert_eq!(v.optional_vec, None);
        assert_eq!(v.optional_unit, None);
        assert!(v.inner.is_none());
        assert_eq!(serde_json::to_string(&v).unwrap(), r#"{"required_vec":[]}"#);
        let v: import::AbsentAsNone = serde_json::from_str(
            r#"{"required_vec": [], "optional_vec": [], "optional_unit": null}"#,
        )
        .unwrap();
        assert_eq!(v.optional_vec, Some(Vec::new()));
        assert_eq!(v.optional_unit, Some(()));
        assert!(
            serde_json::from_str::<import::AbsentAsNone>(
                r#"{"required_vec": [], "optional_vec": null}"#
            )
            .is_err()
        );
        let d = import::AbsentAsNone::default();
        assert_eq!(d.optional_vec, Some(vec!["x".to_string()]));
        assert_eq!(d.inner, Some(import::absent_as_none::Inner { a: 7 }));
    }
}

// An `Optional` property whose type is not an `Option`, a container, or the
// unit type, under each `OptionalValue` setting. Both render as `Option<T>`
// and read an absent field as `None`, and they differ in what they make of
// `null`.
fn optional_value_codespace() -> proc_macro2::TokenStream {
    let settings = |optional_value| {
        Settings::minimal()
            .with_std(Std::Unqualified)
            .with_required_trait(TypespaceTrait::Debug)
            .with_required_trait(TypespaceTrait::PartialEq)
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_desired_trait(TypespaceTrait::Default)
            .with_optional_value(optional_value)
    };
    let reject_null = typespace_builder!(settings(OptionalValue::RejectNull), {
        struct RejectNull {
            value: Optional<i64>,
            name: Optional<String>,
        }
    });
    let allow_null = typespace_builder!(settings(OptionalValue::AllowNull), {
        struct AllowNull {
            value: Optional<i64>,
            name: Optional<String>,
        }
    });

    let mut codespace = Codespace::default();
    for (name, builder) in [("RejectNull", reject_null), ("AllowNull", allow_null)] {
        let ts = builder.finalize(no_cycles).unwrap();
        let modname = heck::ToSnakeCase::to_snake_case(name);
        let modname_ident = format_ident!("{modname}");
        let m = common::codespace(&ts).into_root_mod();
        let root_mod = codespace.get_root_mod();
        root_mod.replace_mod(modname, m);
        root_mod.add_item(name, quote! { pub use #modname_ident::*; });
    }
    codespace.into_stream()
}

#[test]
fn test_optional_value() {
    let out = optional_value_codespace();

    #[check_and_include("tests/output/test_optional_value.rs", out)]
    fn inner() {
        // Under RejectNull an absent field is None and null is an error.
        let v: import::RejectNull = serde_json::from_str(r#"{}"#).unwrap();
        assert_eq!(v.value, None);
        assert!(serde_json::from_str::<import::RejectNull>(r#"{"value": null}"#).is_err());

        // Under AllowNull absent and null are both None.
        let v: import::AllowNull = serde_json::from_str(r#"{}"#).unwrap();
        assert_eq!(v.value, None);
        let v: import::AllowNull =
            serde_json::from_str(r#"{"value": null, "name": null}"#).unwrap();
        assert_eq!(v.value, None);
        assert_eq!(v.name, None);
        let v: import::AllowNull = serde_json::from_str(r#"{"value": 3, "name": "n"}"#).unwrap();
        assert_eq!(v.value, Some(3));
        assert_eq!(v.name.as_deref(), Some("n"));

        // Both leave None out of the output.
        assert_eq!(
            serde_json::to_string(&import::AllowNull::default()).unwrap(),
            "{}"
        );
        assert_eq!(
            serde_json::to_string(&import::RejectNull::default()).unwrap(),
            "{}"
        );
    }
}

// Trait resolution reaches `Never` through a container: under
// Settings::typical() a struct with a `Vec<!>` property finalizes and
// derives the whole typical trait set.
#[test]
fn test_never_in_vec_typical_traits() {
    let builder = typespace_builder!(Settings::typical(), {
        struct TypicalVecHolder {
            values: Vec<!>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_never_in_vec_typical_traits.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let empty = import::TypicalVecHolder {
            values: ::std::vec::Vec::new(),
        };
        let cloned = empty.clone();
        assert_eq!(serde_json::to_string(&cloned).unwrap(), r#"{"values":[]}"#);
        assert!(format!("{empty:?}").contains("TypicalVecHolder"));
    }
}

// A required Display reaches through Box to a leaf that cannot
// implement it, and stops at the container for the containers that
// cannot forward it.
//
// The Box half uses a unit leaf rather than Never: wrapping Never in a
// Box is rejected by validation before trait resolution ever runs (see
// test_never_in_box), so it cannot stand in for "a leaf Display cannot
// reach" here. The unit type shares Never's relevant property for this
// test--CONTAINER_UNSUPPORTED makes it impossible for Display--without
// tripping the wrapper check.
#[test]
fn test_never_under_container_display_conflict() {
    let boxed = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::Display),
        {
            struct BoxWrapper(Box<()>);
        }
    );

    let Err(Error::TraitConflicts { conflicts }) = boxed.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };

    // Box forwards Display, so the conflict reaches the unit leaf.
    assert_eq!(conflicts.len(), 1, "conflicts: {conflicts:#?}");
    let conflict = &conflicts[0];
    assert_eq!(conflict.required, TypespaceTrait::Display);
    assert_eq!(conflict.offender, "()");
    assert!(matches!(conflict.origin, RequirementOrigin::GlobalSettings));
    assert!(matches!(
        &conflict.reason,
        OffenderReason::Primitive { type_name } if type_name == "()"
    ));

    let vectored = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::Display),
        {
            struct VecWrapper(Vec<!>);
        }
    );

    let Err(Error::TraitConflicts { conflicts }) = vectored.finalize(no_cycles) else {
        panic!("expected finalize to fail with trait conflicts");
    };

    // Vec<T> implements Display for no T, so the conflict is reported
    // at the container rather than passed down to the Never, and it
    // names the container by the path it was configured with.
    assert_eq!(conflicts.len(), 1, "conflicts: {conflicts:#?}");
    let conflict = &conflicts[0];
    assert_eq!(conflict.required, TypespaceTrait::Display);
    assert!(matches!(
        &conflict.reason,
        OffenderReason::ContainerMissingImpl { type_name }
            if type_name == "::std::vec::Vec"
    ));
}

// Tests for the rejection of `Type::Never` behind a transparent
// wrapper: a `Box`, a type alias, or a `#[serde(transparent)]` newtype
// struct. Each is checked directly against every type in the graph, so
// the tests below need not route the wrapper through a property, or
// even through anything that references it, to trigger the check.

// A type alias for `!` is rejected even when nothing else in the graph
// references the alias.
#[test]
fn test_never_alias_rejected_unreferenced() {
    let builder = typespace_builder!(never_settings(), {
        type NeverAlias = !;
    });

    let Err(Error::NeverInTransparentWrapper { wrapper, type_id }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInTransparentWrapper");
    };
    assert_eq!(wrapper, "type alias");
    assert_eq!(type_id, "NeverAlias");
}

// `Box<!>` is rejected no matter how deeply it sits in the graph:
// `Vec<Box<!>>` is the same meaningless indirection as a bare `Box<!>`.
#[test]
fn test_never_boxed_rejected_when_nested_in_vec() {
    let builder = typespace_builder!(never_settings(), {
        struct VecOfBoxedHolder {
            values: Vec<Box<!>>,
        }
    });

    let Err(Error::NeverInTransparentWrapper { wrapper, type_id }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInTransparentWrapper");
    };
    assert_eq!(wrapper, "Box");
    assert_eq!(type_id, "Box<Never>");
}

// A newtype struct wrapping `!` is rejected even when nothing else in
// the graph references it.
#[test]
fn test_never_newtype_struct_rejected_unreferenced() {
    let builder = typespace_builder!(never_settings(), {
        struct NeverNewtype(!);
    });

    let Err(Error::NeverInTransparentWrapper { wrapper, type_id }) = builder.finalize(no_cycles)
    else {
        panic!("expected finalize to fail with NeverInTransparentWrapper");
    };
    assert_eq!(wrapper, "newtype struct");
    assert_eq!(type_id, "NeverNewtype");
}

// `#[deny_unknown_fields]` on a plain struct renders as a standalone
// `#[serde(deny_unknown_fields)]` and actually rejects an unrecognized
// field at deserialization.
#[test]
fn test_deny_unknown_fields_struct() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        #[deny_unknown_fields]
        struct Strict {
            name: String,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_deny_unknown_fields_struct.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let v: import::Strict = serde_json::from_str(r#"{"name": "ok"}"#).unwrap();
        assert_eq!(v.name, "ok");
        assert_eq!(serde_json::to_string(&v).unwrap(), r#"{"name":"ok"}"#);

        match serde_json::from_str::<import::Strict>(r#"{"name": "ok", "extra": 1}"#) {
            Ok(_) => panic!("expected rejection of an unknown field"),
            Err(err) => assert!(err.to_string().contains("unknown field")),
        }
    }
}

// `#[deny_unknown_fields]` on an enum composes with each tag type's own
// `#[serde(..)]` options into a single attribute, rather than emitting
// two. Each tag type takes its own path through `Enum::render`, so all
// four are covered: external (the attribute would otherwise be empty),
// internal and adjacent (which already carry `tag`/`content`), and
// untagged.
#[test]
fn test_deny_unknown_fields_enum_tags() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        #[deny_unknown_fields]
        enum DenyExternal {
            Only { x: u32 },
        }

        #[deny_unknown_fields]
        #[tag = "type"]
        enum DenyInternal {
            Only { x: u32 },
        }

        #[deny_unknown_fields]
        #[tag = "t", content = "c"]
        enum DenyAdjacent {
            Only { x: u32 },
        }

        #[deny_unknown_fields]
        #[untagged]
        enum DenyUntagged {
            Only { x: u32 },
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_deny_unknown_fields_enum_tags.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        // External: the tag type contributes no options of its own, so
        // the composed attribute is `#[serde(deny_unknown_fields)]`.
        let v: import::DenyExternal = serde_json::from_str(r#"{"Only": {"x": 1}}"#).unwrap();
        assert!(matches!(v, import::DenyExternal::Only { x: 1 }));
        assert!(
            serde_json::from_str::<import::DenyExternal>(r#"{"Only": {"x": 1, "y": 2}}"#).is_err()
        );

        // Internal: composes with `tag = "type"`.
        let v: import::DenyInternal = serde_json::from_str(r#"{"type": "Only", "x": 1}"#).unwrap();
        assert!(matches!(v, import::DenyInternal::Only { x: 1 }));
        assert!(
            serde_json::from_str::<import::DenyInternal>(r#"{"type": "Only", "x": 1, "y": 2}"#)
                .is_err()
        );

        // Adjacent: composes with `tag = "t", content = "c"`.
        let v: import::DenyAdjacent =
            serde_json::from_str(r#"{"t": "Only", "c": {"x": 1}}"#).unwrap();
        assert!(matches!(v, import::DenyAdjacent::Only { x: 1 }));
        assert!(
            serde_json::from_str::<import::DenyAdjacent>(r#"{"t": "Only", "c": {"x": 1, "y": 2}}"#)
                .is_err()
        );

        // Untagged: composes with `untagged`.
        let v: import::DenyUntagged = serde_json::from_str(r#"{"x": 1}"#).unwrap();
        assert!(matches!(v, import::DenyUntagged::Only { x: 1 }));
        assert!(serde_json::from_str::<import::DenyUntagged>(r#"{"x": 1, "y": 2}"#).is_err());
    }
}

// `deny_unknown_fields` is gated on the type actually deriving
// `Deserialize`: a type that only requires `Serialize` renders no
// `#[serde(..)]` attribute at all, even with the flag set.
#[test]
fn test_deny_unknown_fields_gate() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Serialize);

    let builder = typespace_builder!(settings, {
        #[deny_unknown_fields]
        struct Loose {
            name: String,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_deny_unknown_fields_gate.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        // No Deserialize in the trait set, so there is nothing to
        // round-trip; this just proves the Serialize-only type still
        // compiles and serializes normally with the flag set.
        let v = import::Loose {
            name: "ok".to_string(),
        };
        assert_eq!(serde_json::to_string(&v).unwrap(), r#"{"name":"ok"}"#);
    }
}

// serde's derive macros are what read `#[serde(..)]`, so a type that
// derives neither `Serialize` nor `Deserialize` must carry no such
// attribute: the compiler rejects one with nothing to consume it. One
// graph, reaching every site that emits an attribute, is rendered here
// under all four combinations of the two traits. The snapshot is
// compiled as part of this test, so the four modules existing is the
// proof that each combination produces valid Rust.
#[test]
fn test_serde_trait_combinations() {
    let configs = [
        ("neither", Vec::new()),
        ("serialize_only", vec![TypespaceTrait::Serialize]),
        ("deserialize_only", vec![TypespaceTrait::Deserialize]),
        (
            "both",
            vec![TypespaceTrait::Serialize, TypespaceTrait::Deserialize],
        ),
    ];

    let outputs = configs.into_iter().map(|(name, serde_traits)| {
        // Everything except the two serde traits is held constant, so
        // the four modules differ only in what this test is about.
        let settings = serde_traits.into_iter().fold(
            Settings::minimal()
                .with_std(Std::Unqualified)
                .with_required_trait(TypespaceTrait::Debug),
            Settings::with_required_trait,
        );

        let builder = typespace_builder!(settings, {
            struct Inner {
                value: u32,
            }

            // Every property state that pushes an option: rename,
            // flatten, the optional/nullable spread, the skips that
            // come with `default`, a default value with a generated
            // function, and a property that must be absent.
            struct Outer {
                #[rename = "my-field"]
                my_field: String,
                #[flatten]
                inner: Inner,
                maybe: Optional<String>,
                nullable: Nullable<String>,
                maybe_nullable: OptionalNullable<String>,
                #[default]
                tags: Vec<String>,
                #[default]
                flag: bool,
                #[default]
                nothing: (),
                #[default = "peanuts"]
                peanut: String,
                never: Optional<!>,
            }

            // Kept clear of `Outer`: serde rejects
            // `deny_unknown_fields` alongside a flattened field.
            #[deny_unknown_fields]
            struct Strict {
                name: String,
            }

            // Newtype struct: `transparent`.
            struct Wrapper(String);

            // Unit struct and tuple struct: hand-written serde impls
            // rather than derives, and so no attributes either way.
            #[json = "<<marker>>"]
            struct Marker;

            struct Pair(String, u32);

            enum External {
                Unit,
                Payload(String),
                Fields {
                    #[rename = "cee"]
                    c: u32,
                },
            }

            #[tag = "type"]
            enum Internal {
                X { x: u32 },
                Y { y: u32 },
            }

            #[tag = "t", content = "c"]
            #[deny_unknown_fields]
            enum Adjacent {
                P(String),
                Q(u32),
            }

            #[untagged]
            enum Untagged {
                S(String),
                N(u32),
            }

            enum Renamed {
                #[json = "one"]
                One,
                #[json = "two"]
                Two,
            }

            type Alias = Vec<String>;
        });

        let ts = builder.finalize(no_cycles).unwrap();

        (name, common::codespace(&ts))
    });

    let mut codespace = Codespace::default();

    for (name, sub_codespace) in outputs {
        codespace
            .get_root_mod()
            .replace_mod(name, sub_codespace.into_root_mod());
    }

    let out = codespace.into_stream();

    #[check_and_include("tests/output/test_serde_trait_combinations.rs", out)]
    fn inner() {
        // Both traits: the attributes do their job in both directions.
        let v: import::both::Outer =
            serde_json::from_str(r#"{"my-field": "hi", "value": 7, "nullable": null}"#).unwrap();
        assert_eq!(v.my_field, "hi");
        assert_eq!(v.inner.value, 7);
        assert_eq!(v.peanut, "peanuts");
        let json = serde_json::to_value(&v).unwrap();
        assert_eq!(json["my-field"], "hi");
        assert_eq!(json["value"], 7);
        assert_eq!(json.get("tags"), None);

        // Serialize only: the deserialize-side options ride along
        // inert, and serialization is unaffected by them.
        let v = import::serialize_only::Outer {
            my_field: "hi".to_string(),
            inner: import::serialize_only::Inner { value: 7 },
            maybe: None,
            nullable: None,
            maybe_nullable: None,
            tags: Vec::new(),
            flag: false,
            nothing: (),
            peanut: "peanuts".to_string(),
            never: ::json_serde::Absent,
        };
        let json = serde_json::to_value(&v).unwrap();
        assert_eq!(json["my-field"], "hi");
        assert_eq!(json["value"], 7);

        // Deserialize only: the serialize-side options ride along
        // inert, and deserialization is unaffected by them.
        let v: import::deserialize_only::Outer =
            serde_json::from_str(r#"{"my-field": "hi", "value": 7, "nullable": null}"#).unwrap();
        assert_eq!(v.my_field, "hi");
        assert_eq!(v.peanut, "peanuts");

        // Neither: no derive, so no attribute. The module compiling is
        // the whole point; this just reaches into it.
        let v = import::neither::Wrapper("x".to_string());
        assert_eq!(v.0, "x");
    }
}

// Per-type `#[derive = [..]]` takes effect alongside the computed
// traits and the crate-wide `with_derive` list; all three sources
// merge into the one sorted derive list.
#[test]
fn test_extra_derives_combine() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::Clone)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Eq)
        .with_required_trait(TypespaceTrait::Hash);

    let builder = typespace_builder!(settings, {
        #[derive = ["PartialOrd"]]
        struct Widget {
            x: u32,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_extra_derives_combine.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        // Hash is required crate-wide; PartialOrd is the per-type extra.
        let a = import::Widget { x: 1 };
        let b = import::Widget { x: 2 };
        assert!(a < b);
        let mut set = std::collections::HashSet::new();
        set.insert(a.clone());
        assert!(set.contains(&a));
    }
}

// Per-type `#[derive = [..]]` on each kind of named type: a struct, an
// enum, a newtype, a multi-field tuple struct, and a unit struct, each
// with its own render path folding the per-type list into the same
// sorted derive list.
#[test]
fn test_extra_derives_multi_shape() {
    let settings = Settings::minimal()
        .with_std(Std::Unqualified)
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::Clone)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_required_trait(TypespaceTrait::Hash);

    let builder = typespace_builder!(settings, {
        #[derive = ["PartialOrd"]]
        struct ShapeStruct {
            x: u32,
        }

        #[derive = ["PartialOrd"]]
        enum ShapeEnum {
            Only(u32),
        }

        #[derive = ["PartialOrd"]]
        struct ShapeNewtype(u32);

        #[derive = ["PartialOrd"]]
        struct ShapeTuple(u32, u32);

        #[json = "unit-shape"]
        #[derive = ["PartialOrd"]]
        struct ShapeUnit;
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/test_extra_derives_multi_shape.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        assert!(import::ShapeStruct { x: 1 } < import::ShapeStruct { x: 2 });
        assert!(import::ShapeEnum::Only(1) < import::ShapeEnum::Only(2));
        assert!(import::ShapeNewtype(1) < import::ShapeNewtype(2));
        assert!(import::ShapeTuple(1, 0) < import::ShapeTuple(1, 1));
        assert!(import::ShapeUnit <= import::ShapeUnit);
    }
}

// A fieldless enum has nothing to check Copy against, so a desired
// Copy is granted whole, and Clone--its supertrait--rides along even
// though nothing asked for it directly.
#[test]
fn test_copy_desired_fieldless_enum_gets_copy_and_clone() {
    let builder = typespace_builder!(
        Settings::minimal().with_desired_trait(TypespaceTrait::Copy),
        {
            enum Color {
                Red,
                Green,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let mut derives = common::derives_of(&file, "Color");
    derives.sort();
    assert_eq!(derives, ["Clone", "Copy"]);
}

// A struct holding a String can never be Copy: the derive requires
// every field to be Copy, and a String owns a heap buffer. Clone is
// required directly here (not merely desired as Copy's supertrait) so
// it survives on its own account, isolating the case: Copy alone drops
// out of the desired phase.
#[test]
fn test_copy_desired_struct_with_string_field_drops_copy() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Clone)
            .with_desired_trait(TypespaceTrait::Copy),
        {
            struct Widget {
                name: String,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    assert_eq!(common::derives_of(&file, "Widget"), ["Clone"]);
}

// Requiring Copy directly--not merely desiring it--brings Clone along
// as well, because the supertrait closure runs over required traits
// too: an emitted `derive(Copy)` with no `Clone` would not compile.
#[test]
fn test_copy_required_brings_clone() {
    let builder = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::Copy),
        {
            enum Flag {
                On,
                Off,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let mut derives = common::derives_of(&file, "Flag");
    derives.sort();
    assert_eq!(derives, ["Clone", "Copy"]);
}

// A newtype over an integer and an all-unit-variant enum both earn
// Copy, and `Settings::maximal` desires it. The snapshot puts the
// emitted `derive(Copy)` through the compiler, which an assertion on
// the derive list alone cannot do.
#[test]
fn test_copy_desired_renders_and_compiles() {
    let builder = typespace_builder!(Settings::maximal(), {
        struct Port(u32);

        enum Color {
            Red,
            Green,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    assert!(
        common::derives_of(&file, "Port").contains(&"Copy".to_string()),
        "Port did not earn Copy"
    );
    assert!(
        common::derives_of(&file, "Color").contains(&"Copy".to_string()),
        "Color did not earn Copy"
    );

    #[check_and_include(
        "tests/output/test_copy_desired_renders_and_compiles.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        fn assert_copy<T: Copy>(_value: T) {}

        assert_copy(import::Port(8080));
        assert_copy(import::Color::Red);
    }
}

// The other half of the rule the test above pins: under typify_compat,
// `Copy` survives only on the form typify itself grants it to. typify
// extends its derive set with Copy in `output_enum` alone, and only
// when every variant is payload-free; `output_struct` and
// `output_newtype` never name it, however Copy-eligible their contents
// are.
#[test]
fn test_copy_withheld_under_typify_compat() {
    let builder = typespace_builder!(Settings::maximal().with_typify_compat(true), {
        struct Port(u32);

        enum Color {
            Red,
            Green,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        !common::derives_of(&file, "Port").contains(&"Copy".to_string()),
        "Port kept Copy under typify_compat, where typify grants it to \
         no newtype"
    );
    assert!(
        common::derives_of(&file, "Color").contains(&"Copy".to_string()),
        "Color lost Copy under typify_compat, where typify grants it to \
         every all-unit-variant enum"
    );
}

// TYPIFY COMPAT: typify never skips serialization of a default-state
// String, so imitation withholds the `is_empty` attribute; a Vec in
// the same state keeps its skip, which typify also emits.
#[test]
fn test_string_default_skip_withheld_under_typify_compat() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_typify_compat(true),
        {
            struct Package {
                #[default]
                label: String,
                #[default]
                tags: Vec<String>,
            }
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();
    let rendered = common::codespace(&ts).into_stream().to_string();
    assert!(
        !rendered.contains("String::is_empty"),
        "the String skip leaked under typify_compat"
    );
    assert!(
        rendered.contains("is_empty"),
        "the Vec skip was lost with it"
    );
}

// Neither a Box nor a serde_json::Value is Copy, whatever it holds, so
// a desired Copy drops at a type holding either; under typify_compat a
// desired Display and FromStr are withheld from a JsonValue newtype
// the same way, while Box still forwards Display. Clone is required
// directly, as in the String case above, so a surviving derive
// distinguishes "Copy dropped" from "nothing was granted at all".
#[test]
fn test_box_and_json_value_drop_desired_traits() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_typify_compat(true)
            .with_required_trait(TypespaceTrait::Clone)
            .with_desired_trait(TypespaceTrait::Copy)
            .with_desired_trait(TypespaceTrait::FromStr)
            .with_desired_trait(TypespaceTrait::Display),
        {
            struct Boxed(Box<u32>);

            struct Blob {
                data: JsonValue,
            }

            struct Blob2(JsonValue);
        }
    );

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    assert_eq!(common::derives_of(&file, "Boxed"), ["Clone"]);
    assert_eq!(common::derives_of(&file, "Blob"), ["Clone"]);
    assert_eq!(common::derives_of(&file, "Blob2"), ["Clone"]);

    assert_eq!(
        common::impls_of(&file, "Boxed"),
        ["Deref", "From<Box>", "Display"]
    );
    assert!(common::impls_of(&file, "Blob").is_empty());
    assert_eq!(common::impls_of(&file, "Blob2"), ["Deref", "From<Value>"]);
}

#[test]
fn test_struct_builder() {
    let builder = typespace_builder!(Settings::maximal(), {
        struct MyStruct {
            a: String,
            b: Optional<u32>,
            c: Nullable<String>,
            #[default = 42]
            d: u32,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();
    #[check_and_include("tests/output/test_struct_builder.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let builder = import::builder::MyStruct::default();
        assert!(import::MyStruct::try_from(builder).is_err());
        let builder = import::builder::MyStruct::default().a("howdy");
        assert!(import::MyStruct::try_from(builder).is_err());
        let builder = import::builder::MyStruct::default().c(Some("hello".into()));
        assert!(import::MyStruct::try_from(builder).is_err());

        let instance: import::MyStruct = import::builder::MyStruct::default()
            .a("howdy")
            .c(None)
            .try_into()
            .unwrap();
        assert_eq!(
            instance,
            import::MyStruct {
                a: "howdy".into(),
                b: None,
                c: None,
                d: 42
            }
        );

        let instance: import::MyStruct = import::builder::MyStruct::default()
            .a("howdy")
            .b(Some(100))
            .c(Some("there".into()))
            .d(200)
            .try_into()
            .unwrap();
        assert_eq!(
            instance,
            import::MyStruct {
                a: "howdy".into(),
                b: Some(100),
                c: Some("there".into()),
                d: 200
            }
        );
        let builder = import::builder::MyStruct::from(instance.clone());
        assert_eq!(instance, builder.try_into().unwrap());
    }
}

// A `#[tuple]`-forced single-field tuple struct carries its own derives
// and attributes like every other shape; its lowering is the one branch
// that reaches TupleStruct with a single field.
#[test]
fn test_tuple_marker_extras() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Debug)
            .with_required_trait(TypespaceTrait::PartialEq),
        {
            #[tuple]
            #[derive = ["PartialOrd"]]
            struct Listed(u32);
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();
    #[check_and_include("tests/output/test_tuple_marker_extras.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        assert!(import::Listed(1) < import::Listed(2));
    }
}
// The tests below cover how `Default` reaches rendered code: as a derive,
// as a hand-written impl, or not at all.

// The settings these tests share: `Default` desired so it lands on every
// type that can implement it, plus the traits the assertions need.
// A generated default function is named for its containing type path
// and the property, snake-cased: the enum name, then the variant name,
// then the property for a struct variant, and the struct name then the
// property for a struct. Snake-casing the joined name is what keeps
// `non_snake_case` quiet over a CamelCase type path.
#[test]
fn test_default_fn_names_are_snake_case() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        enum DensityDistribution {
            NormalDist {
                #[default = 1.5]
                stdev: f64,
            },
            UniformDist {
                #[default = 2.5]
                max_value: f64,
            },
        }

        struct ForceTransform {
            #[default = 0.5]
            alpha_min: f64,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    // The name carries the enum once, not twice, and the variant name
    // and property arrive snake-cased.
    let rendered = common::codespace(&ts).into_stream().to_string();
    for name in [
        "density_distribution_normal_dist_stdev",
        "density_distribution_uniform_dist_max_value",
        "force_transform_alpha_min",
    ] {
        assert!(rendered.contains(name), "missing {name} in:\n{rendered}");
    }

    #[check_and_include(
        "tests/output/test_default_fn_names_are_snake_case.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        let value =
            serde_json::from_str::<import::DensityDistribution>(r#"{"NormalDist":{}}"#).unwrap();
        assert_eq!(
            value,
            import::DensityDistribution::NormalDist { stdev: 1.5 }
        );

        let value = serde_json::from_str::<import::ForceTransform>("{}").unwrap();
        assert_eq!(value, import::ForceTransform { alpha_min: 0.5 });
    }
}

fn default_settings() -> Settings {
    Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_desired_trait(TypespaceTrait::Default)
}

/// Every property optional or in the `Default` state: `Default` is derived.
///
/// A hand-written impl would be exactly what the derive produces, so the
/// trait stays in the derive list and no impl is emitted.
#[test]
fn test_default_derived_all_defaulted() {
    let builder = typespace_builder!(default_settings(), {
        struct AllDefaulted {
            maybe: Optional<String>,
            #[default]
            count: u32,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_derived_all_defaulted.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            import::AllDefaulted::default(),
            import::AllDefaulted {
                maybe: None,
                count: 0,
            }
        );
        assert_eq!(
            serde_json::from_str::<import::AllDefaulted>("{}").unwrap(),
            import::AllDefaulted::default()
        );
    }
}

/// A property with its own default value: `Default` is hand written.
///
/// The derive would ignore the attached value, so the trait comes out of
/// the derive list and the impl takes that property from the generated
/// `defaults::` function and every other property from
/// `Default::default()`.
#[test]
fn test_default_impl_from_property_value() {
    let builder = typespace_builder!(default_settings(), {
        struct WithDefaultValue {
            #[default = 42]
            answer: u32,
            #[default]
            name: String,
            maybe: Optional<bool>,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_impl_from_property_value.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            import::WithDefaultValue::default(),
            import::WithDefaultValue {
                answer: 42,
                name: String::new(),
                maybe: None,
            }
        );
    }
}

/// A property default value across every kind the walk in `default.rs`
/// handles: native, JSON value, float, newtype, type alias, `NonZero`
/// integer, and option.
///
/// `test_default_impl_from_property_value` above already covers a
/// plain integer; this rounds out the rest from the property side.
#[test]
fn test_default_value_property_kinds() {
    let builder = typespace_builder!(default_settings(), {
        native ::std::net::IpAddr: Clone + Debug + PartialEq + Serialize + Deserialize;

        type Count = u32;

        struct Wrapped(u32);

        struct PropertyDefaults {
            #[default = "127.0.0.1"]
            address: ::std::net::IpAddr,
            #[default = { "a": [8, 6, 7] }]
            blob: JsonValue,
            #[default = 1.5]
            weight: f64,
            #[default = 7]
            wrapped: Wrapped,
            #[default = 7]
            count: Count,
            #[default = 1]
            nz: NonZeroU64,
            #[default = 5]
            maybe: Nullable<u32>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    // Every property takes its value from a generated function, so the
    // struct's own Default calls each of them, and an empty object
    // deserializes to the same thing.
    #[check_and_include(
        "tests/output/test_default_value_property_kinds.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            import::PropertyDefaults::default(),
            serde_json::from_str::<import::PropertyDefaults>("{}").unwrap()
        );
        assert_eq!(
            serde_json::from_str::<import::PropertyDefaults>("{}").unwrap(),
            import::PropertyDefaults {
                address: "127.0.0.1".parse().unwrap(),
                blob: serde_json::json!({ "a": [8, 6, 7] }),
                weight: 1.5,
                wrapped: import::Wrapped(7),
                count: 7,
                nz: ::std::num::NonZeroU64::new(1).unwrap(),
                maybe: Some(5),
            }
        );
    }
}

/// One property whose default value a shared function produces: the
/// `defaults` module holds the generic `default_bool` and nothing else.
#[test]
fn test_default_value_shared_fn_alone() {
    let builder = typespace_builder!(default_settings(), {
        struct Switch {
            #[default = true]
            on: bool,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_shared_fn_alone.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(import::Switch::default(), import::Switch { on: true });
        assert_eq!(
            serde_json::from_str::<import::Switch>("{}").unwrap(),
            import::Switch { on: true }
        );
    }
}

/// Boolean and integer default values, which shared functions produce,
/// alongside default values that need a function of their own.
///
/// Every property of `Alpha` and `Beta` defaults, so between them the
/// pair covers each shared function, a type that mixes shared and
/// per-property functions, and two properties in different types that
/// name the same instantiation (`count`, in both). That the snapshot
/// holds one definition of each shared function is what compiling it
/// proves: a second definition of any of them is a duplicate name.
#[test]
fn test_default_value_shared_fns_across_types() {
    let builder = typespace_builder!(default_settings(), {
        struct Alpha {
            #[default = 7]
            count: u32,
            #[default = -3]
            offset: i32,
            #[default = true]
            flag: bool,
            #[default = 2]
            little: NonZeroU8,
            #[default = -3]
            dip: NonZeroI32,
            #[default = "hi"]
            label: String,
        }

        struct Beta {
            #[default = 7]
            count: u32,
            #[default = 9]
            other: u32,
            #[default = false]
            flag: bool,
            #[default = 1.5]
            weight: f64,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_shared_fns_across_types.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::Alpha>("{}").unwrap(),
            import::Alpha {
                count: 7,
                offset: -3,
                flag: true,
                little: ::std::num::NonZeroU8::new(2).unwrap(),
                dip: ::std::num::NonZeroI32::new(-3).unwrap(),
                label: "hi".to_string(),
            }
        );
        assert_eq!(
            import::Alpha::default(),
            serde_json::from_str::<import::Alpha>("{}").unwrap()
        );
        assert_eq!(
            serde_json::from_str::<import::Beta>("{}").unwrap(),
            import::Beta {
                count: 7,
                other: 9,
                flag: false,
                weight: 1.5,
            }
        );
        assert_eq!(
            import::Beta::default(),
            serde_json::from_str::<import::Beta>("{}").unwrap()
        );
    }
}

/// A `Nullable<T>` property (no `Optional` half) whose default value is
/// `null`: the generated default function returns `None`, the other
/// half of the pairing `test_default_value_property_kinds` covers with
/// a present value.
#[test]
fn test_default_null_value_nullable_property() {
    let builder = typespace_builder!(default_settings(), {
        struct NullDefault {
            #[default = null]
            maybe: Nullable<u32>,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_null_value_nullable_property.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            import::NullDefault::default(),
            import::NullDefault { maybe: None }
        );
        assert_eq!(
            serde_json::from_str::<import::NullDefault>("{}").unwrap(),
            import::NullDefault::default()
        );
    }
}

/// A property whose default value is itself a struct-shaped literal.
///
/// The generated `defaults::` function body constructs `Inner` by name;
/// that function lives in the `defaults` submodule, so the name needs
/// the walk's `super::` scope. This is the only place in `default.rs`
/// that renders a plain struct's own name, so a scoping bug there (a
/// bare `format_ident!` instead of `render_ident`) would compile-fail
/// silently until something exercised it.
#[test]
fn test_default_value_property_struct_kind() {
    let builder = typespace_builder!(default_settings(), {
        struct Inner {
            x: u32,
        }

        struct PropertyStructDefault {
            #[default = { "x": 5 }]
            inner: Inner,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_property_struct_kind.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::PropertyStructDefault>("{}").unwrap(),
            import::PropertyStructDefault {
                inner: import::Inner { x: 5 },
            }
        );
    }
}

/// A required property: no `Default` derive and no `Default` impl.
///
/// The schema says the property must be supplied, so there is no honest
/// value for the trait to hand back.
#[test]
fn test_default_impossible_required_property() {
    let builder = typespace_builder!(default_settings(), {
        struct HasRequired {
            required: String,
            #[default]
            count: u32,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_impossible_required_property.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        // The property that blocks `Default` is the same one that has no
        // serde default: an empty object does not deserialize.
        assert!(serde_json::from_str::<import::HasRequired>("{}").is_err());
        assert_eq!(
            serde_json::from_str::<import::HasRequired>(r#"{"required":"x"}"#).unwrap(),
            import::HasRequired {
                required: "x".to_string(),
                count: 0,
            }
        );
    }
}

/// `Default` on the struct shapes that carry no property states.
///
/// All three answer `IfAllChildren` and pick the trait up as a derive,
/// since none of them carries an attached default value. A newtype that
/// does carry one is the separate case below.
#[test]
fn test_default_other_struct_shapes() {
    let builder = typespace_builder!(default_settings(), {
        struct NewtypeShape(String);

        #[json = "unit"]
        struct UnitShape;

        struct TupleShape(String, u32);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_other_struct_shapes.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            import::TupleShape::default(),
            import::TupleShape(String::new(), 0)
        );
        assert_eq!(import::UnitShape, import::UnitShape);
        assert_eq!(
            import::NewtypeShape::from("x".to_string()),
            import::NewtypeShape("x".to_string())
        );
        assert_eq!(
            import::NewtypeShape::default(),
            import::NewtypeShape(String::new())
        );
    }
}

/// A newtype struct with an attached default value renders a `Default`
/// impl that constructs the value.
///
/// The other shapes derive `Default` from their contents. A newtype
/// with a value of its own cannot: a derive would produce the inner
/// type's default and quietly ignore what was asked for. So the value
/// has to become a hand-written impl, which is what
/// `NewtypeStruct::render` writes.
#[test]
fn newtype_with_an_attached_default_renders_the_impl() {
    let builder = typespace_builder!(default_settings(), {
        #[default = 3]
        struct Count(u32);
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let rendered = prettyplease::unparse(&file);
    assert!(
        rendered.contains("impl ::std::default::Default for Count"),
        "no Default impl for Count in:\n{rendered}"
    );
    assert!(
        rendered.contains("Count(3_u32)"),
        "the impl does not construct the attached value in:\n{rendered}"
    );
    // The derive would ignore the value, so it must not also appear.
    let derive_line = rendered
        .lines()
        .find(|line| line.contains("derive") && line.contains("Count"))
        .unwrap_or("");
    assert!(
        !derive_line.contains("Default"),
        "Count both derives and hand-writes Default: {derive_line}"
    );
}

/// TYPIFY COMPAT: typify derives `Default` for no newtype, but it writes an
/// implementation for an attached default value, so compatibility keeps that
/// impl but still withholds `Default` from a newtype without a value.
#[test]
fn newtype_with_an_attached_default_keeps_the_impl_under_typify_compat() {
    let builder = typespace_builder!(default_settings().with_typify_compat(true), {
        #[default = 3]
        struct Count(u32);

        struct Plain(u32);
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let rendered = prettyplease::unparse(&file);
    assert!(
        rendered.contains("impl ::std::default::Default for Count"),
        "no Default impl for Count under typify_compat in:\n{rendered}"
    );
    assert!(
        rendered.contains("Count(3_u32)"),
        "the impl does not construct the attached value in:\n{rendered}"
    );
    assert!(
        !common::implements(&file, "Plain", "Default"),
        "Plain gained Default under typify_compat in:\n{rendered}"
    );
}

/// The impl is withheld when constructing the value would need
/// something the value's own contents cannot provide.
///
/// Rendering the value is what creates the need: a native inside it is
/// built by deserializing, so the value demands `Deserialize` of that
/// native. A native that does not declare it leaves the demand unmet,
/// and `Default` is merely desired here, so it drops rather than
/// failing the build.
#[test]
fn default_is_withheld_when_the_value_needs_an_unmet_trait() {
    // Nothing global demands Deserialize here, so the only thing
    // asking it of the native is the default value's construction.
    let settings = Settings::minimal().with_desired_trait(TypespaceTrait::Default);
    let builder = typespace_builder!(settings, {
        native ::ext::Opaque: Clone;
        native ::ext::Readable: Clone + Deserialize;

        #[default = "whatever"]
        struct Wrapped(::ext::Opaque);

        #[default = { x: "whatever" }]
        struct Wrapped2{ x: ::ext::Opaque }

        #[default = "whatever"]
        struct Fine(::ext::Readable);

        #[default = { x: "whatever" }]
        struct Fine2{ x: ::ext::Readable }
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let rendered = prettyplease::unparse(&file);

    assert!(
        !rendered.contains("Default for Wrapped"),
        "Wrapped got a Default impl the value cannot construct:\n{rendered}"
    );
    assert!(
        rendered.contains("Default for Fine2"),
        "Fine2 met the obligation and still got no Default impl:\n{rendered}"
    );
    assert!(
        !rendered.contains("Default for Wrapped2"),
        "Wrapped2 got a Default impl the value cannot construct:\n{rendered}"
    );
}

/// `Default` on the struct shapes that carry no property states, under
/// `typify_compat`.
///
/// All three shapes answer `Impossible`, matching typify1: no derive and
/// no impl for any of them.
#[test]
fn test_default_other_struct_shapes_typify_compat() {
    let builder = typespace_builder!(default_settings().with_typify_compat(true), {
        struct NewtypeShape(String);

        #[json = "unit"]
        struct UnitShape;

        struct TupleShape(String, u32);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_other_struct_shapes_typify_compat.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        let tuple_shape = import::TupleShape("a".to_string(), 7);
        assert_eq!(tuple_shape.0, "a");
        assert_eq!(tuple_shape.1, 7);
        assert_eq!(format!("{:?}", import::UnitShape), "UnitShape");
        assert_eq!(
            import::NewtypeShape::from("x".to_string()),
            import::NewtypeShape("x".to_string())
        );
    }
}

/// The five comparison traits, desired on every type the way typify
/// asks for them, but withheld at render by `typify_compat` outside its
/// two exceptions.
///
/// `AllUnit` (every variant a unit variant) and `StringWrapper` (a
/// newtype over `String`) keep `Eq`, `PartialEq`, `Ord`, `PartialOrd`,
/// and `Hash` in their derive lists. `Ordinary` (a struct) and
/// `IntWrapper` (a newtype over something other than `String`) resolve
/// the same five traits--every field involved supports all of
/// them--but typify never derives them there, so typify_compat trims
/// them from the rendered list.
#[test]
fn test_comparison_derives_typify_compat_on() {
    let settings = Settings::minimal()
        .with_typify_compat(true)
        .with_desired_trait(TypespaceTrait::Eq)
        .with_desired_trait(TypespaceTrait::PartialEq)
        .with_desired_trait(TypespaceTrait::Ord)
        .with_desired_trait(TypespaceTrait::PartialOrd)
        .with_desired_trait(TypespaceTrait::Hash);

    let builder = typespace_builder!(settings, {
        enum AllUnit {
            First,
            Second,
        }

        struct StringWrapper(String);

        struct IntWrapper(u32);

        struct Ordinary {
            value: u32,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    let comparison_traits = ["Eq", "PartialEq", "Ord", "PartialOrd", "Hash"];
    for name in ["AllUnit", "StringWrapper"] {
        let derives = common::derives_of(&file, name);
        for trait_name in comparison_traits {
            assert!(
                derives.iter().any(|d| d == trait_name),
                "{name} should keep {trait_name}: {derives:?}"
            );
        }
    }
    for name in ["Ordinary", "IntWrapper"] {
        let derives = common::derives_of(&file, name);
        for trait_name in comparison_traits {
            assert!(
                !derives.iter().any(|d| d == trait_name),
                "{name} should not derive {trait_name}: {derives:?}"
            );
        }
    }
}

/// A comparison trait the consumer requires by name is written on every
/// type under `typify_compat`: the withholding covers only what typify
/// derived on its own, and typify always wrote a consumer's derive.
#[test]
fn test_required_comparison_trait_survives_typify_compat() {
    let settings = Settings::minimal()
        .with_typify_compat(true)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_desired_trait(TypespaceTrait::Eq)
        .with_desired_trait(TypespaceTrait::Hash);

    let builder = typespace_builder!(settings, {
        struct Ordinary {
            value: u32,
        }

        struct IntWrapper(u32);
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    for name in ["Ordinary", "IntWrapper"] {
        let derives = common::derives_of(&file, name);
        assert!(
            derives.iter().any(|d| d == "PartialEq"),
            "{name} should keep the required PartialEq: {derives:?}"
        );
        for trait_name in ["Eq", "Hash"] {
            assert!(
                !derives.iter().any(|d| d == trait_name),
                "{name} should still not derive the merely desired {trait_name}: {derives:?}"
            );
        }
    }
}

/// A per-type derive naming a trait typespace models brings the
/// supertraits it needs: `Eq` on one type keeps `PartialEq` out of the
/// withholding for that type alone.
#[test]
fn test_per_type_eq_derive_keeps_partial_eq_under_typify_compat() {
    let settings = Settings::minimal()
        .with_typify_compat(true)
        .with_desired_trait(TypespaceTrait::Eq)
        .with_desired_trait(TypespaceTrait::PartialEq);

    let builder = typespace_builder!(settings, {
        #[derive = ["Eq"]]
        struct Keyed {
            value: u32,
        }

        struct Plain {
            value: u32,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    let keyed = common::derives_of(&file, "Keyed");
    assert!(keyed.iter().any(|d| d == "Eq"), "{keyed:?}");
    assert!(keyed.iter().any(|d| d == "PartialEq"), "{keyed:?}");
    let plain = common::derives_of(&file, "Plain");
    assert!(!plain.iter().any(|d| d == "PartialEq"), "{plain:?}");
}

/// The same graph as [`test_comparison_derives_typify_compat_on`], with
/// `typify_compat` off: nothing narrows the derive list, so every type
/// keeps all five comparison traits.
#[test]
fn test_comparison_derives_typify_compat_off() {
    let settings = Settings::minimal()
        .with_desired_trait(TypespaceTrait::Eq)
        .with_desired_trait(TypespaceTrait::PartialEq)
        .with_desired_trait(TypespaceTrait::Ord)
        .with_desired_trait(TypespaceTrait::PartialOrd)
        .with_desired_trait(TypespaceTrait::Hash);

    let builder = typespace_builder!(settings, {
        enum AllUnit {
            First,
            Second,
        }

        struct StringWrapper(String);

        struct IntWrapper(u32);

        struct Ordinary {
            value: u32,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    let comparison_traits = ["Eq", "PartialEq", "Ord", "PartialOrd", "Hash"];
    for name in ["AllUnit", "StringWrapper", "Ordinary", "IntWrapper"] {
        let derives = common::derives_of(&file, name);
        for trait_name in comparison_traits {
            assert!(
                derives.iter().any(|d| d == trait_name),
                "{name} should keep {trait_name}: {derives:?}"
            );
        }
    }
}

/// An enum carrying a whole-type default value renders no `Default`.
///
/// `feasibility` answers `IfSomeChildren` for such an enum, so
/// `Default` is in its trait set, but nothing writes the impl.
#[test]
fn test_default_enum_with_default_value() {
    let builder = typespace_builder!(default_settings(), {
        #[default = "Red"]
        enum Color {
            Red,
            Green,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_enum_with_default_value.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::Color>(r#""Red""#).unwrap(),
            import::Color::Red
        );
    }
}

/// A whole-type default value alongside a required property.
///
/// The default value supplies the required property, so the type can
/// implement `Default` and `feasibility` grants it. The impl body is
/// the value walked as a literal by `default.rs`, with no reference to
/// any property's own default:
///
/// ```ignore
/// impl ::std::default::Default for WholeDefault {
///     fn default() -> Self {
///         Self {
///             a: "x".to_string(),
///             b: Some(7),
///         }
///     }
/// }
/// ```
#[test]
fn test_default_whole_type_value_with_required_property() {
    let builder = typespace_builder!(default_settings(), {
        #[default = { "a": "x", "b": 7 }]
        struct WholeDefault {
            a: String,
            b: Optional<u32>,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let rendered = prettyplease::unparse(&file);

    assert!(
        rendered.contains("impl ::std::default::Default for WholeDefault"),
        "{rendered}"
    );
    assert!(
        !rendered.contains("a: Default::default()"),
        "the default value supplies `a`; the impl must not fall back to \
         Default::default(): {rendered}"
    );
}

// The tests below cover the value walk in `default.rs`, both halves:
// `finalize` validates a type's own default value, and rendering
// builds the `Default` impl body from it.

/// A default value that fits its type survives `finalize`.
///
/// One type per shape the walk handles: a newtype struct over an alias,
/// a native type, a JSON value, and a float. A unit struct's value
/// expression is covered separately by `test_unit_struct` in
/// `default.rs`, since a unit struct has no builder method to carry a
/// default value.
#[test]
fn test_default_value_shapes_accepted() {
    let builder = typespace_builder!(default_settings(), {
        native ::std::net::IpAddr: Clone + Debug + PartialEq + Serialize + Deserialize;

        type Count = u32;

        #[default = 3]
        struct Counted(Count);

        #[default = "127.0.0.1"]
        struct Addressed(::std::net::IpAddr);

        #[default = { "a": [8, 6, 7] }]
        struct Blob(JsonValue);

        #[default = 1.5]
        struct Weight(f64);

        #[json = "marker"]
        struct Marker;
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_shapes_accepted.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(import::Counted::from(3), import::Counted(3));
        assert_eq!(import::Weight::from(1.5), import::Weight(1.5));
        assert_eq!(
            serde_json::from_str::<import::Marker>(r#""marker""#).unwrap(),
            import::Marker
        );

        assert_eq!(import::Counted::default(), import::Counted(3));
        assert_eq!(import::Weight::default(), import::Weight(1.5));
        assert_eq!(
            import::Addressed::default(),
            import::Addressed("127.0.0.1".parse().unwrap())
        );
        // Written the long way because clippy objects to
        // `Marker::default()` on a unit struct, and the point here is
        // that the impl exists at all.
        assert_eq!(<import::Marker as Default>::default(), import::Marker);
    }
}

/// A native type's default value is taken on faith.
///
/// Nothing here knows what the type's own `Deserialize` accepts, so an
/// unusable value reaches the generated code rather than `finalize`.
#[test]
fn test_default_value_native_unchecked() {
    let builder = typespace_builder!(default_settings(), {
        native ::std::net::IpAddr: Clone + Debug + PartialEq + Serialize + Deserialize;

        #[default = { "not": "an address" }]
        struct Addressed(::std::net::IpAddr);
    });
    assert!(builder.finalize(no_cycles).is_ok());
}

/// A default value for a native-typed position is constructed in
/// generated code by deserializing it, so the value demands
/// Deserialize of the native. A native declared without it must
/// conflict at finalize rather than render a Default impl that cannot
/// work.
#[test]
fn native_default_value_requires_deserialize() {
    let builder = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::Default),
        {
            native chrono::NaiveDate: Clone + Debug + Serialize;

            #[default = { "when": "2024-01-01" }]
            struct Config {
                when: chrono::NaiveDate,
            }
        }
    );

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("a native default value demands Deserialize of the native");
    };
    assert_eq!(conflicts.len(), 1, "{conflicts:#?}");
    let conflict = &conflicts[0];
    assert_eq!(conflict.required, TypespaceTrait::Deserialize);
    assert!(matches!(
        &conflict.reason,
        OffenderReason::NativeMissingImpl { type_name } if type_name == "chrono::NaiveDate"
    ));
}

/// A default on a constrained newtype has to satisfy the constraints, or
/// finalize rejects it with `InvalidDefault`. The generated default
/// constructs the value directly, so this is the only check it gets.
#[test]
fn test_default_value_newtype_constraints() {
    use serde_json::json;

    // Finalize a struct with one property, a newtype over `inner` with the
    // given constraints, where the property's default value is `default`.
    fn finalize(
        inner: Type<String>,
        constraints: NewtypeConstraints,
        default: serde_json::Value,
    ) -> Result<(), Error<String>> {
        let mut builder = TypespaceBuilder::new(Settings::minimal());
        builder.insert("string".to_string(), Type::String).unwrap();
        builder
            .insert("number".to_string(), Type::Float("f64".to_string()))
            .unwrap();
        builder.insert("inner".to_string(), inner).unwrap();
        builder
            .insert(
                "Constrained".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("inner".to_string())
                        .name("Constrained")
                        .constraints(constraints),
                ),
            )
            .unwrap();
        builder
            .insert(
                "Holder".to_string(),
                Struct::new()
                    .name("Holder")
                    .properties(vec![
                        StructProperty::new("value", "Constrained".to_string())
                            .with_state(StructPropertyState::DefaultValue(JsonValue(default))),
                    ])
                    .build()
                    .unwrap(),
            )
            .unwrap();
        builder.finalize(no_cycles).map(|_| ())
    }

    let string = |min, max, patterns: &[&str]| NewtypeConstraints::String {
        min,
        max,
        patterns: patterns.iter().map(|p| p.to_string()).collect(),
    };
    let list = |values: &[serde_json::Value]| values.iter().cloned().map(JsonValue).collect();

    // (inner type, constraints, defaults that satisfy them, defaults that
    // violate them, one per bound)
    let cases = [
        (
            Type::String,
            string(None, None, &["^[0-9]+$"]),
            vec![json!("123")],
            vec![json!("xyz")],
        ),
        // The limit counts characters, not bytes.
        (
            Type::String,
            string(Some(2), Some(2), &[]),
            vec![json!("ok"), json!("\u{e9}\u{e9}")],
            vec![json!("o"), json!("too")],
        ),
        // A string constraint over a `FromStr` inner reads a string on the
        // wire, so a number is not a value the type can receive, and the
        // inner walk refuses the string form it cannot parse: no default
        // fits.
        (
            Type::Integer("u32".to_string()),
            string(None, None, &["^[0-9]+$"]),
            vec![],
            vec![json!(5), json!("5")],
        ),
        (
            Type::String,
            NewtypeConstraints::AllowList(list(&[json!("a"), json!("b")])),
            vec![json!("a")],
            vec![json!("c")],
        ),
        (
            Type::String,
            NewtypeConstraints::DenyList(list(&[json!("x")])),
            vec![json!("y")],
            vec![json!("x")],
        ),
        // A listed number matches by value, not by JSON form, and an integer
        // matches exactly even past f64's precision.
        (
            Type::Float("f64".to_string()),
            NewtypeConstraints::DenyList(list(&[json!(1.0)])),
            vec![json!(2)],
            vec![json!(1)],
        ),
        (
            Type::Integer("u64".to_string()),
            NewtypeConstraints::AllowList(list(&[json!(9007199254740993u64)])),
            vec![json!(9007199254740993u64)],
            vec![json!(9007199254740992u64)],
        ),
        (
            Type::Vec("number".to_string()),
            NewtypeConstraints::AllowList(list(&[json!([1.0])])),
            vec![json!([1])],
            vec![json!([2])],
        ),
        (
            Type::Integer("u32".to_string()),
            NewtypeConstraints::Integer {
                min: Some(2),
                max: Some(10),
                multiple_of: Some(2),
            },
            vec![json!(2), json!(10)],
            vec![json!(0), json!(12), json!(3)],
        ),
        // A JSON schema constraint validates the default as written.
        (
            Type::Integer("u32".to_string()),
            NewtypeConstraints::JsonSchema(JsonValue(json!({
                "type": "integer",
                "multipleOf": 2,
            }))),
            vec![json!(2), json!(4)],
            vec![json!(3)],
        ),
        (
            Type::Float("f64".to_string()),
            NewtypeConstraints::Float {
                min: Some(FloatConstraint::Exclusive(0.0)),
                max: Some(FloatConstraint::Inclusive(1.0)),
                multiple_of: Some(0.1),
            },
            vec![json!(0.3), json!(1.0)],
            vec![json!(0.0), json!(1.1), json!(0.35)],
        ),
        (
            Type::Float("f64".to_string()),
            NewtypeConstraints::Float {
                min: None,
                max: Some(FloatConstraint::Exclusive(1.0)),
                multiple_of: None,
            },
            vec![json!(0.5)],
            vec![json!(1.0)],
        ),
        (
            Type::Float("f32".to_string()),
            NewtypeConstraints::Float {
                min: None,
                max: None,
                multiple_of: Some(0.1),
            },
            vec![json!(0.3)],
            vec![json!(0.35)],
        ),
        // An f32 bound compares in f32, where 0.99999999 rounds to 1.0.
        (
            Type::Float("f32".to_string()),
            NewtypeConstraints::Float {
                min: Some(FloatConstraint::Inclusive(0.1)),
                max: Some(FloatConstraint::Exclusive(1.0)),
                multiple_of: None,
            },
            vec![json!(0.5), json!(0.09999999999)],
            vec![json!(0.99999999)],
        ),
        (
            Type::Vec("string".to_string()),
            NewtypeConstraints::Array {
                min: Some(1),
                max: Some(2),
            },
            vec![json!(["a"]), json!(["a", "b"])],
            vec![json!([]), json!(["a", "b", "c"])],
        ),
    ];
    for (inner, constraints, satisfying, violating) in cases {
        for value in satisfying {
            finalize(inner.clone(), constraints.clone(), value.clone())
                .unwrap_or_else(|e| panic!("{value} satisfies {constraints:?}: {e}"));
        }
        for value in violating {
            let err = finalize(inner.clone(), constraints.clone(), value.clone())
                .expect_err(&format!("{value} violates {constraints:?}"));
            assert!(
                matches!(&err, Error::InvalidDefault { value: got, .. } if *got == value),
                "{constraints:?}: {err}"
            );
        }
    }
}

/// The check applies at every newtype the default's type reaches, and to a
/// whole-type default on the newtype itself.
#[test]
fn test_default_value_nested_newtype_constraints() {
    let pattern = || NewtypeConstraints::String {
        min: None,
        max: None,
        patterns: vec!["^[0-9]+$".to_string()],
    };

    // `Holder.value` is an unconstrained newtype over a constrained one.
    let through_outer = |default: &str| {
        let mut builder = TypespaceBuilder::new(Settings::minimal());
        builder.insert("string".to_string(), Type::String).unwrap();
        builder
            .insert(
                "Inner".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("string".to_string())
                        .name("Inner")
                        .constraints(pattern()),
                ),
            )
            .unwrap();
        builder
            .insert(
                "Outer".to_string(),
                Type::NewtypeStruct(NewtypeStruct::new("Inner".to_string()).name("Outer")),
            )
            .unwrap();
        builder
            .insert(
                "Holder".to_string(),
                Struct::new()
                    .name("Holder")
                    .properties(vec![
                        StructProperty::new("value", "Outer".to_string()).with_state(
                            StructPropertyState::DefaultValue(JsonValue(serde_json::json!(
                                default
                            ))),
                        ),
                    ])
                    .build()
                    .unwrap(),
            )
            .unwrap();
        builder.finalize(no_cycles).map(|_| ())
    };
    through_outer("123").expect("\"123\" matches Inner's pattern");
    let err = through_outer("xyz").expect_err("\"xyz\" violates Inner's pattern");
    assert!(
        matches!(&err, Error::InvalidDefault { id, .. } if id == "Inner"),
        "{err}"
    );

    // The newtype's own default value.
    let whole_type = |default: &str| {
        let mut builder = TypespaceBuilder::new(Settings::minimal());
        builder.insert("string".to_string(), Type::String).unwrap();
        builder
            .insert(
                "Code".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("string".to_string())
                        .name("Code")
                        .constraints(pattern())
                        .default(serde_json::json!(default)),
                ),
            )
            .unwrap();
        builder.finalize(no_cycles).map(|_| ())
    };
    whole_type("123").expect("\"123\" matches the pattern");
    let err = whole_type("xyz").expect_err("\"xyz\" violates the pattern");
    assert!(matches!(&err, Error::InvalidDefault { .. }), "{err}");
}

/// A pattern that does not compile is a constraint error at finalize,
/// whether or not a default value exercises it.
#[test]
fn test_newtype_pattern_must_compile() {
    let mut builder = TypespaceBuilder::new(Settings::minimal());
    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "Broken".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("Broken")
                    .constraints(NewtypeConstraints::String {
                        min: None,
                        max: None,
                        patterns: vec!["(".to_string()],
                    }),
            ),
        )
        .unwrap();
    let err = builder
        .finalize(no_cycles)
        .map(|_| ())
        .expect_err("\"(\" is not a pattern");
    assert!(
        matches!(&err, Error::InvalidConstraints { name, kind, .. } if name == "Broken" && *kind == "string"),
        "{err}"
    );
}

/// A JSON schema constraint whose schema does not compile is refused at
/// finalize, whether or not a default value uses it.
#[test]
fn test_newtype_schema_must_compile() {
    let mut builder = TypespaceBuilder::new(Settings::minimal());
    builder
        .insert("number".to_string(), Type::Integer("u32".to_string()))
        .unwrap();
    builder
        .insert(
            "Broken".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("number".to_string())
                    .name("Broken")
                    .constraints(NewtypeConstraints::JsonSchema(JsonValue(
                        serde_json::json!({ "type": 7 }),
                    ))),
            ),
        )
        .unwrap();
    let err = builder
        .finalize(no_cycles)
        .map(|_| ())
        .expect_err("7 is not a type");
    assert!(
        matches!(&err, Error::InvalidConstraints { name, kind, .. } if name == "Broken" && *kind == "JSON schema"),
        "{err}"
    );
}

/// A float rejects a value that is not a number.
#[test]
fn test_default_value_float_rejects_non_number() {
    let builder = typespace_builder!(default_settings(), {
        #[default = "1.5"]
        struct Weight(f64);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An integer rejects a value that is not a whole number.
///
/// `as_number` accepts a float, so a value like 1.5 reaches rendering
/// and becomes the literal `1.5_u32`, which the consumer's build
/// refuses.
#[test]
fn test_default_value_integer_rejects_fraction() {
    let builder = typespace_builder!(default_settings(), {
        #[default = 1.5]
        struct Count(u32);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A `NonZero` integer rejects zero.
///
/// Nothing checks the value against the range its type accepts, so
/// zero reaches rendering and becomes
/// `NonZeroU64::new(0).unwrap()`, which panics when the consumer asks
/// for the default.
#[test]
fn test_default_value_nonzero_rejects_zero() {
    let builder = typespace_builder!(default_settings(), {
        #[default = 0]
        struct Count(NonZeroU64);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An unsigned integer rejects a negative value.
///
/// A negative value renders as `defaults::default_i64::<u32, -5>`,
/// whose `try_from` panics when the consumer asks for the default.
#[test]
fn test_default_value_unsigned_rejects_negative() {
    let builder = typespace_builder!(default_settings(), {
        #[default = -5]
        struct Count(u32);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An integer rejects a value its width cannot hold.
///
/// A value past the end of the type's range renders as the literal
/// `300_u8`, which the consumer's build refuses.
#[test]
fn test_default_value_integer_rejects_out_of_range() {
    let builder = typespace_builder!(default_settings(), {
        #[default = 300]
        struct Small(u8);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A float rejects a value its width cannot hold.
///
/// The float arm checks that the value is a number and then writes it
/// with the type as a suffix, so a value past the end of the type's
/// range renders as the literal `1e300_f32`, which the consumer's
/// build refuses.
#[test]
fn test_default_value_float_rejects_out_of_range() {
    let builder = typespace_builder!(default_settings(), {
        #[default = 1e300]
        struct Small(f32);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A newtype struct's default value is checked against its inner type.
///
/// The inner type here is an alias, so the alias has to forward for the
/// mismatch to be found at all.
#[test]
fn test_default_value_newtype_rejects_inner_mismatch() {
    let builder = typespace_builder!(default_settings(), {
        type Count = u32;

        #[default = "3"]
        struct Counted(Count);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

// The tests below cover the container and enum arms of the value walk
// in `default.rs`: `Vec`, `Map`, `Set`, `Array`, `Tuple`,
// `TupleStruct`, and the internal/adjacent/untagged (and
// external-with-a-payload) enum tag types.

/// A property default value across every container kind: `Vec`, `Map`
/// (string-keyed), `Set`, a fixed-size array, and a tuple.
#[test]
fn test_default_value_container_kinds() {
    let builder = typespace_builder!(default_settings(), {
        struct ContainerDefaults {
            #[default = [8, 6, 7]]
            numbers: Vec<u32>,
            #[default = { "a": 1, "b": 2 }]
            counts: Map<String, u32>,
            #[default = [1, 2, 3]]
            tags: Set<u32>,
            #[default = [1, 2, 3]]
            fixed: [u32; 3],
            #[default = ["x", 1]]
            pair: (String, u32),
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_container_kinds.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::ContainerDefaults>("{}").unwrap(),
            import::ContainerDefaults {
                numbers: vec![8, 6, 7],
                counts: [("a".to_string(), 1), ("b".to_string(), 2)]
                    .into_iter()
                    .collect(),
                tags: vec![1, 2, 3],
                fixed: [1, 2, 3],
                pair: ("x".to_string(), 1),
            }
        );
    }
}

/// A container default renders correctly whatever container the
/// settings configure `vec_type`, `map_type`, or `set_type` as: the
/// `[elem, ..].into_iter().collect()` expression the walk emits only
/// needs `FromIterator`, which every one of these implements.
#[test]
#[ignore]
fn test_default_value_configured_containers() {
    let settings = default_settings()
        .with_vec_type(ContainerType::vec().with_path("::std::collections::VecDeque"))
        .with_map_type(ContainerType::hash_map())
        .with_set_type(ContainerType::hash_set());

    let builder = typespace_builder!(settings, {
        struct ConfiguredContainers {
            #[default = [8, 6, 7]]
            numbers: Vec<u32>,
            #[default = { "a": 1 }]
            counts: Map<String, u32>,
            #[default = [1, 2, 3]]
            tags: Set<u32>,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_configured_containers.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        let value = serde_json::from_str::<import::ConfiguredContainers>("{}").unwrap();
        assert_eq!(
            value.numbers,
            [8u32, 6, 7]
                .into_iter()
                .collect::<::std::collections::VecDeque<_>>()
        );
        assert_eq!(
            value.counts,
            [("a".to_string(), 1u32)]
                .into_iter()
                .collect::<::std::collections::HashMap<_, _>>()
        );
        assert_eq!(
            value.tags,
            [1u32, 2, 3]
                .into_iter()
                .collect::<::std::collections::HashSet<_>>()
        );
    }
}

/// A map's key type need not be `String`: a JSON object key is always
/// a string, but that string is wrapped and walked as a value of the
/// key type, whatever it is, exactly as `Map`'s reference
/// implementation does.
#[test]
fn test_default_value_map_key_type() {
    let builder = typespace_builder!(default_settings(), {
        struct Key(String);

        struct KeyedDefaults {
            #[default = { "a": 1, "b": 2 }]
            counts: Map<Key, u32>,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_map_key_type.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::KeyedDefaults>("{}").unwrap(),
            import::KeyedDefaults {
                counts: [
                    (import::Key("a".to_string()), 1),
                    (import::Key("b".to_string()), 2),
                ]
                .into_iter()
                .collect(),
            }
        );
    }
}

// A tuple struct with a whole-type default value renders a `Default`
// impl built from that value, so its fields owe no `Default` of their
// own. `feasibility` answers `IfSomeChildren(vec![])` for that case;
// answering `IfAllChildren` instead obligates every field, which is a
// requirement the generated impl never relies on.
#[test]
fn tuple_struct_with_a_default_value_obligates_no_field() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Default)
            .with_required_trait(TypespaceTrait::Clone),
        {
            native ::std::net::IpAddr: Clone + Deserialize;

            #[default = ["127.0.0.1", 8080]]
            struct Addressed(::std::net::IpAddr, u32);
        }
    );
    builder
        .finalize(no_cycles)
        .expect("a default value supplies the field, so IpAddr owes no Default");
}

/// A property default value for a tuple struct, both a plain one and
/// one whose trailing field collects the rest of the sequence.
#[test]
fn test_default_value_tuple_struct_kinds() {
    let builder = typespace_builder!(default_settings(), {
        struct FixedTuple(u32, String);

        struct OpenTuple(u32, #[flatten] Vec<u32>);

        struct TupleStructDefaults {
            #[default = [1, "a"]]
            fixed: FixedTuple,
            #[default = [1, 2, 3, 4]]
            open: OpenTuple,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_tuple_struct_kinds.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::TupleStructDefaults>("{}").unwrap(),
            import::TupleStructDefaults {
                fixed: import::FixedTuple(1, "a".to_string()),
                open: import::OpenTuple(1, vec![2, 3, 4]),
            }
        );
    }
}

/// A property default value across the enum tag/payload combinations
/// the walk handles: external, internal, and adjacent tagging with
/// a newtype-, tuple-, or struct-shaped payload, and untagged picking
/// between a newtype- and a tuple-shaped variant.
#[test]
fn test_default_value_enum_tag_kinds() {
    let builder = typespace_builder!(default_settings(), {
        enum External {
            Solo,
            Newtype(u32),
            Duo(u32, String),
            Trio { x: u32 },
        }

        #[tag = "t"]
        enum Internal {
            Solo,
            Trio { x: u32 },
        }

        #[tag = "t", content = "c"]
        enum Adjacent {
            Solo,
            Newtype(u32),
            Duo(u32, String),
            Trio { x: u32 },
        }

        #[untagged]
        enum Untagged {
            AsNewtype(u32),
            AsDuo(u32, String),
        }

        struct EnumDefaults {
            #[default = { "Newtype": 7 }]
            external_item: External,
            #[default = { "Duo": [3, "hi"] }]
            external_tuple: External,
            #[default = { "Trio": { "x": 5 } }]
            external_struct: External,
            #[default = { "t": "Trio", "x": 5 }]
            internal_struct: Internal,
            #[default = { "t": "Newtype", "c": 7 }]
            adjacent_item: Adjacent,
            #[default = { "t": "Duo", "c": [3, "hi"] }]
            adjacent_tuple: Adjacent,
            #[default = { "t": "Trio", "c": { "x": 5 } }]
            adjacent_struct: Adjacent,
            #[default = 9]
            untagged_item: Untagged,
            #[default = [3, "hi"]]
            untagged_tuple: Untagged,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_enum_tag_kinds.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::EnumDefaults>("{}").unwrap(),
            import::EnumDefaults {
                external_item: import::External::Newtype(7),
                external_tuple: import::External::Duo(3, "hi".to_string()),
                external_struct: import::External::Trio { x: 5 },
                internal_struct: import::Internal::Trio { x: 5 },
                adjacent_item: import::Adjacent::Newtype(7),
                adjacent_tuple: import::Adjacent::Duo(3, "hi".to_string()),
                adjacent_struct: import::Adjacent::Trio { x: 5 },
                untagged_item: import::Untagged::AsNewtype(9),
                untagged_tuple: import::Untagged::AsDuo(3, "hi".to_string()),
            }
        );
    }
}

/// An internally-tagged newtype variant whose payload is itself a
/// struct: serde accepts this shape (the tag sits alongside the
/// payload's own keys in the same map), and the builder does not
/// reject constructing one, so the walk must handle it rather than
/// treat it as unreachable.
#[test]
fn test_default_value_internal_enum_item_variant() {
    let builder = typespace_builder!(default_settings(), {
        struct Payload {
            y: u32,
        }

        #[tag = "t"]
        enum Internal {
            Solo,
            Wrapped(Payload),
        }

        struct InternalItemDefault {
            #[default = { "t": "Wrapped", "y": 9 }]
            wrapped: Internal,
            // A unit variant under internal tagging: serde is already
            // known to support this (it serializes as just the tag), so
            // this confirms the walk agrees.
            #[default = { "t": "Solo" }]
            solo: Internal,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_default_value_internal_enum_item_variant.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            serde_json::from_str::<import::InternalItemDefault>("{}").unwrap(),
            import::InternalItemDefault {
                wrapped: import::Internal::Wrapped(import::Payload { y: 9 }),
                solo: import::Internal::Solo,
            }
        );
    }
}

/// A vec rejects a value that is not a JSON array.
#[test]
fn test_default_value_vec_rejects_non_array() {
    let builder = typespace_builder!(default_settings(), {
        #[default = "nope"]
        struct Numbers(Vec<u32>);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A map rejects a value that is not a JSON object.
#[test]
fn test_default_value_map_rejects_non_object() {
    let builder = typespace_builder!(default_settings(), {
        #[default = [1, 2]]
        struct Counts(Map<String, u32>);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A set rejects a default value containing a duplicate: `Value` has
/// no `Ord` impl to dedup with, and silently dropping one would make
/// the generated value diverge from the default actually declared.
#[test]
fn test_default_value_set_rejects_duplicate() {
    let builder = typespace_builder!(default_settings(), {
        #[default = [1, 2, 1]]
        struct Tags(Set<u32>);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A fixed-size array rejects a value of the wrong length.
#[test]
fn test_default_value_array_rejects_wrong_length() {
    let builder = typespace_builder!(default_settings(), {
        #[default = [1, 2]]
        struct Triple([u32; 3]);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A tuple rejects a value of the wrong length.
#[test]
fn test_default_value_tuple_rejects_wrong_length() {
    let builder = typespace_builder!(default_settings(), {
        #[default = [1]]
        struct Pair((u32, String));
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// A tuple struct rejects a value of the wrong length.
#[test]
fn test_default_value_tuple_struct_rejects_wrong_length() {
    let builder = typespace_builder!(default_settings(), {
        #[default = [1]]
        struct Pair(u32, String);
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An external-tagged enum default naming a variant whose payload
/// doesn't fit is rejected.
#[test]
fn test_default_value_external_enum_rejects_wrong_payload_shape() {
    let builder = typespace_builder!(default_settings(), {
        #[default = { "Newtype": "not a number" }]
        enum External {
            Newtype(u32),
        }
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An internally-tagged enum default naming a tag that matches no
/// variant is rejected.
#[test]
fn test_default_value_internal_enum_rejects_unknown_tag() {
    let builder = typespace_builder!(default_settings(), {
        #[tag = "t"]
        #[default = { "t": "Nope" }]
        enum Internal {
            Solo,
        }
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An internally-tagged enum default naming a tuple-payload variant is
/// rejected: serde has no map-shaped representation for a tuple
/// alongside a tag, so there is no value to build.
#[test]
fn test_default_value_internal_enum_rejects_tuple_variant() {
    let builder = typespace_builder!(default_settings(), {
        #[tag = "t"]
        #[default = { "t": "Duo" }]
        enum Internal {
            Solo,
            Duo(u32, String),
        }
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An adjacently-tagged enum default that names a payload-carrying
/// variant but omits the content field is rejected.
#[test]
fn test_default_value_adjacent_enum_rejects_missing_content() {
    let builder = typespace_builder!(default_settings(), {
        #[tag = "t", content = "c"]
        #[default = { "t": "Newtype" }]
        enum Adjacent {
            Newtype(u32),
        }
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

/// An untagged enum default that fits none of its variants is
/// rejected.
#[test]
fn test_default_value_untagged_enum_rejects_no_match() {
    let builder = typespace_builder!(default_settings(), {
        #[untagged]
        #[default = "not a number"]
        enum Untagged {
            AsNewtype(u32),
        }
    });
    let Err(err) = builder.finalize(no_cycles) else {
        panic!("expected finalize to reject the default value");
    };
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");
}

#[test]
fn test_default_simple_struct_cycle() {
    let builder = typespace_builder!(default_settings(), {
        struct A {
            #[default = {}]
            a: Nullable<A>,
            #[default = 1]
            z: u32,
        }
    });

    fn make_box_id(id: &String) -> String {
        format!("boxed {}", id)
    }

    let Err(Error::InvalidDefault { reason, .. }) = builder.finalize(make_box_id) else {
        panic!("expected finalize to reject cyclic default value");
    };

    assert_eq!(reason, "property default value is recursive");

    // Try in the other order--we've messed this up before...
    let builder = typespace_builder!(default_settings(), {
        struct A {
            #[default = 1]
            a: u32,
            #[default = {}]
            z: Nullable<A>,
        }
    });

    let Err(Error::InvalidDefault { reason, .. }) = builder.finalize(make_box_id) else {
        panic!("expected finalize to reject cyclic default value");
    };

    assert_eq!(reason, "property default value is recursive");
}

#[test]
fn test_default_simple_enum_cycle() {
    let builder = typespace_builder!(default_settings(), {
        enum A {
            Whatever,
            B {
                #[default = { B: {} }]
                a: A,
            }
        }
    });

    fn make_box_id(id: &String) -> String {
        format!("boxed {}", id)
    }

    let Err(Error::InvalidDefault { reason, .. }) = builder.finalize(make_box_id) else {
        panic!("expected finalize to reject cyclic default value");
    };

    assert_eq!(reason, "property default value is recursive");
}

// These structures seem like they might have cyclic defaults, but they
// actually don't.
#[test]
fn test_default_not_actually_a_cycle() {
    let builder = typespace_builder!(default_settings(), {
        struct A {
            a: Optional<A>,
        }

        // We pass through A several times, but we don't actually cycle
        // infinitely. We should only ever have a single item in the
        // expansion_set that looks for cycles.
        struct B {
            #[default = { a: { a: {} } }]
            a: A,
        }

        struct C {
            #[default = { x: 1, c: { x: 2, c: null } }]
            c: Nullable<C>,
            x: u32,
        }

        struct D {
            #[default = { x: 100 }]
            c: Nullable<C>,
        }

        // This case highlights the need to track not just nodes visited (we
        // see C twice), but the value that we expand into C.
        struct E {
            #[default = {}]
            d: D,
        }
    });

    fn make_box_id(id: &String) -> String {
        format!("boxed {}", id)
    }

    let ts = builder.finalize(make_box_id).expect("finalize typespace");

    #[check_and_include("tests/output/test_default_not_actually_a_cycle.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        use import::*;

        let b = B::default();
        assert_eq!(
            b,
            B {
                a: A {
                    a: Some(Box::new(A {
                        a: Some(Box::new(A { a: None }))
                    })),
                }
            }
        );

        let e = E::default();
        assert_eq!(
            e,
            E {
                d: D {
                    // TODO 9/6/2026
                    // I don't think we need this box here; agents working on
                    // why that's happening and if it's reasonable to avoid
                    // (which it may not be).
                    c: Some(Box::new(C {
                        x: 100,
                        c: Some(Box::new(C {
                            x: 1,
                            c: Some(Box::new(C { x: 2, c: None }))
                        }))
                    }))
                }
            }
        )
    }
}

// A property whose default value omits a property of its own type
// takes that property's declared default, not the language's.
//
// Consider, the almost-a-JSON schema:
//
//     "SeparatorConfig": {
//       "properties": {
//         "lineThickness": { "type": "integer", "default": 1 },
//         "lineColor": { "type": ["string","null"], "default": "#B2000000" }
//       }
//     },
//     "separator": { "$ref": "#/definitions/SeparatorConfig", "default": {} }
//
// Every property of SeparatorConfig declares a default, and the value standing
// in for the whole object names none of them. A poor interpretation would
// yield a default with line_thickness: 0 and line_color: None, rather than 1
// and "#B2000000".
//
// The same JSON text means two different things: deserializing `{}`
// off the wire runs each property's own default and gives 1, while `{}`
// written as the default gives 0. That is what makes it a defect rather
// than a reading. See default_impl_struct's absent-property arm.
#[test]
fn object_default_takes_the_properties_own_defaults() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_desired_trait(TypespaceTrait::Default);

    let builder = typespace_test_macro::typespace_builder!(settings, {
        struct SeparatorConfig {
            #[default = 1]
            line_thickness: u32,
            #[default = "#B2000000"]
            line_color: String,
        }

        struct Holder {
            #[default = {}]
            separator: SeparatorConfig,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/object_default_takes_the_properties_own_defaults.rs", common::codespace(&ts).into_stream())]
    fn inner() {
        let holder = import::Holder::default();

        assert_eq!(holder.separator.line_thickness, 1);
        assert_eq!(holder.separator.line_color, "#B2000000");
    }
}

#[test]
fn self_referential_newtype_default_is_rejected() {
    let settings = Settings::minimal();
    let builder = typespace_test_macro::typespace_builder!(settings, {
        struct N(N);

        struct Holder {
            #[default = 0]
            v: N,
        }
    });

    let Err(Error::InvalidDefault { reason, .. }) = builder.finalize(no_cycles) else {
        panic!("a self-referential newtype's recursive default should be rejected, not accepted");
    };

    assert_eq!(reason, "property default value is recursive");
}

#[test]
fn test_cycle_through_item_variant() {
    let settings = Settings::minimal();
    let builder = typespace_test_macro::typespace_builder!(settings, {
        #[untagged]
        enum E {
            E(E),
            X(u32),
        }

        struct Holder {
            #[default = "potato"]
            e: E,
        }
    });

    let Err(Error::InvalidDefault { reason, .. }) = builder.finalize(no_cycles) else {
        panic!("a cycle through an untagged Item variant should be rejected, not accepted");
    };

    // The guard fires on the `E(E)` variant, but `default_impl_enum_untagged`
    // discards a failed variant with `.ok()` and moves on, so what surfaces is
    // the exhausted-variants error rather than the recursion that caused it.
    assert_eq!(reason, "no variant of the untagged enum accepts this value");
}

// An untagged enum whose first variant fails partway through: the walk
// must discard that attempt and succeed on a later variant. This is the
// behavior `default_impl_enum_untagged`'s `.ok()` exists to provide, and
// it is what the guard's pop-on-error discipline has to survive.
#[test]
fn test_default_untagged_backtracks_to_a_later_variant() {
    let builder = typespace_builder!(default_settings(), {
        struct Wrap(u32);

        #[untagged]
        enum U {
            // `a` walks fine, then `b` is required and absent, so the
            // whole variant is rejected after Wrap's guarded frame has
            // already pushed and popped.
            First { a: Wrap, b: u32 },
            Second { a: Wrap },
        }

        struct Holder {
            #[default = { a: 7 }]
            u: U,
        }
    });

    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include(
        "tests/output/test_default_untagged_backtracks.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        assert_eq!(Holder::default().u, U::Second { a: Wrap(7) });
    }
}

#[test]
fn test_render_constrained_newtype_string() {
    let mut builder = TypespaceBuilder::new(Settings::maximal());

    builder.insert("string".to_string(), Type::String).unwrap();

    builder
        .insert(
            "constrained string".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("ConstrainedString")
                    .constraints(typespace::build::NewtypeConstraints::String {
                        min: Some(1),
                        max: Some(64),
                        patterns: vec!["^a".to_string(), "k$".to_string()],
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_render_constrained_newtype_string.rs", out)]
    fn inner() {
        use import::*;

        // Check both the conversion constructor and validation against the
        // generated schema.

        let schema = schemars::schema_for!(ConstrainedString);
        let compiled_schema =
            jsonschema::validator_for(&serde_json::to_value(&schema).unwrap()).unwrap();

        let valid = |s: &str| {
            let _x = ConstrainedString::try_from(s).unwrap();
            let instance = serde_json::Value::String(s.to_string());
            assert!(
                compiled_schema.validate(&instance).is_ok(),
                "value does not validate against schema"
            );
        };
        let invalid = |s: &str| {
            let _x = ConstrainedString::try_from(s).expect_err("nope");
            let instance = serde_json::Value::String(s.to_string());
            assert!(
                compiled_schema.validate(&instance).is_err(),
                "value should not validate against schema"
            );
        };

        valid("ask");
        valid(&("a".repeat(63) + "k"));
        invalid(&("a".repeat(64) + "k"));
        invalid("");
        invalid("a".repeat(65).as_str());
        invalid("tick");

        // Test the round-trip
        let x: ConstrainedString = "alack".parse().unwrap();
        assert_eq!(x.to_string(), "alack");
    }
}

// A string constraint over a native type that is string-like (it implements
// `Display` and `FromStr` the way `String` does, such as `::url::Url`) has an
// inner type other than `String`. The generated `TryFrom<&str>` must construct
// the inner type, not assume it can end with `Ok(Self(value.to_string()))`.
#[test]
fn string_constraint_over_string_like_native() {
    let mut builder = TypespaceBuilder::new(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::FromStr),
    );

    builder
        .insert(
            "::url::Url".to_string(),
            Type::Native(Native::new_string_like("::url::Url")),
        )
        .unwrap();

    builder
        .insert(
            "AnchoredUrl".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("::url::Url".to_string())
                    .name("AnchoredUrl")
                    .constraints(NewtypeConstraints::String {
                        min: None,
                        max: None,
                        patterns: vec!["^https://".to_string()],
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/string_constraint_over_string_like_native.rs", out)]
    fn inner() {
        use import::*;

        let anchored = AnchoredUrl::try_from("https://example.com/").unwrap();
        assert_eq!(anchored.to_string(), "https://example.com/");

        assert!(
            AnchoredUrl::try_from("http://example.com/").is_err(),
            "pattern rejects http"
        );
        assert!(
            AnchoredUrl::try_from("https://not a url").is_err(),
            "not a valid URL"
        );
    }
}

// A length-constrained newtype over a `Vec`: the checks run on
// `len()`, and the reported schema carries the length keywords.
#[test]
fn test_render_constrained_newtype_array() {
    let mut builder = TypespaceBuilder::new(Settings::maximal());

    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert("Vec<string>".to_string(), Type::Vec("string".to_string()))
        .unwrap();

    builder
        .insert(
            "tags".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("Vec<string>".to_string())
                    .name("Tags")
                    .constraints(NewtypeConstraints::Array {
                        min: Some(1),
                        max: Some(3),
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = ts.to_codespace().into_stream();

    #[check_and_include("tests/output/test_render_constrained_newtype_array.rs", out)]
    fn inner() {
        use import::*;

        let tags = Tags::try_from(vec!["a".to_string()]).unwrap();
        assert_eq!(tags.len(), 1);
        Tags::try_from(Vec::new()).expect_err("fewer than one item");
        Tags::try_from(vec!["a".to_string(); 4]).expect_err("more than three items");

        // The hand-written Deserialize runs the same checks.
        assert_eq!(serde_json::from_str::<Tags>(r#"["a"]"#).unwrap(), tags);
        serde_json::from_str::<Tags>("[]").expect_err("fewer than one item");

        // The JsonSchema impl reports the inner type's schema with the
        // length keywords set.
        let mut generator = schemars::r#gen::SchemaGenerator::default();
        assert_eq!(
            serde_json::to_value(<Tags as schemars::JsonSchema>::json_schema(&mut generator))
                .unwrap(),
            serde_json::json!({
                "type": "array",
                "items": { "type": "string" },
                "minItems": 1,
                "maxItems": 3,
            })
        );
    }
}

// Integer constraints over the inner types they reach: a plain unsigned
// integer, a signed one with a negative bound, a `NonZero` compared through
// `get()`, and bounds that sit at the type's own limit (0 for `u8`, 1 for an
// unsigned `NonZero`) and so render no comparison. A constraint made only of
// such bounds renders as an unconstrained newtype.
#[test]
fn test_render_constrained_newtype_integer() {
    // Every trait Settings::maximal() asks for except Default:
    // typespace answers for a Type::Integer as though it were a
    // primitive, and ::std::num::NonZeroU32 has no Default to derive.
    let settings = [
        TypespaceTrait::Display,
        TypespaceTrait::FromStr,
        TypespaceTrait::Eq,
        TypespaceTrait::PartialEq,
        TypespaceTrait::Ord,
        TypespaceTrait::PartialOrd,
        TypespaceTrait::Hash,
        TypespaceTrait::Copy,
    ]
    .into_iter()
    .fold(
        Settings::typical().with_required_trait(TypespaceTrait::JsonSchema),
        Settings::with_desired_trait,
    );
    let mut builder = TypespaceBuilder::new(settings);

    builder
        .insert("u32".to_string(), Type::Integer("u32".to_string()))
        .unwrap();
    builder
        .insert("u8".to_string(), Type::Integer("u8".to_string()))
        .unwrap();
    builder
        .insert("i32".to_string(), Type::Integer("i32".to_string()))
        .unwrap();
    builder
        .insert(
            "nzu32".to_string(),
            Type::Integer("::std::num::NonZeroU32".to_string()),
        )
        .unwrap();

    builder
        .insert(
            "count".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("u32".to_string())
                    .name("Count")
                    .constraints(NewtypeConstraints::Integer {
                        min: Some(5),
                        max: Some(100),
                        multiple_of: Some(5),
                    }),
            ),
        )
        .unwrap();

    builder
        .insert(
            "offset".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("i32".to_string())
                    .name("Offset")
                    .constraints(NewtypeConstraints::Integer {
                        min: Some(-10),
                        max: Some(10),
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    builder
        .insert(
            "even".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("nzu32".to_string())
                    .name("Even")
                    .constraints(NewtypeConstraints::Integer {
                        min: None,
                        max: None,
                        multiple_of: Some(2),
                    }),
            ),
        )
        .unwrap();

    // A minimum of 1 is `NonZeroU32`'s own minimum, so AtLeastOne renders as
    // an unconstrained newtype; a minimum of 2 is not.
    builder
        .insert(
            "at_least_one".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("nzu32".to_string())
                    .name("AtLeastOne")
                    .constraints(NewtypeConstraints::Integer {
                        min: Some(1),
                        max: None,
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();
    builder
        .insert(
            "at_least_two".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("nzu32".to_string())
                    .name("AtLeastTwo")
                    .constraints(NewtypeConstraints::Integer {
                        min: Some(2),
                        max: None,
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    // The minimum is `u8`'s own minimum.
    builder
        .insert(
            "percent".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("u8".to_string())
                    .name("Percent")
                    .constraints(NewtypeConstraints::Integer {
                        min: Some(0),
                        max: Some(100),
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = ts.to_codespace().into_stream();

    // AtLeastOne's minimum renders no comparison and no hand-written impls,
    // so the literal `1_u32` appears nowhere; AtLeastTwo's does.
    let source = out.to_string();
    assert!(!source.contains("1_u32"), "{source}");
    assert!(source.contains("2_u32"), "{source}");
    assert!(
        source.contains(
            "impl :: std :: convert :: From < :: std :: num :: NonZeroU32 > for AtLeastOne"
        ),
        "{source}"
    );

    #[check_and_include("tests/output/test_render_constrained_newtype_integer.rs", out)]
    fn inner() {
        use import::*;

        let count = Count::try_from(10).unwrap();
        assert_eq!(*count, 10);
        Count::try_from(4).expect_err("less than five");
        Count::try_from(105).expect_err("greater than one hundred");
        Count::try_from(7).expect_err("not a multiple of five");

        Offset::try_from(-10).unwrap();
        Offset::try_from(-11).expect_err("less than negative ten");
        Offset::try_from(11).expect_err("greater than ten");

        // A NonZero is compared through its `get()`.
        Even::try_from(std::num::NonZeroU32::new(4).unwrap()).unwrap();
        Even::try_from(std::num::NonZeroU32::new(5).unwrap()).expect_err("not a multiple of two");

        assert_eq!(
            AtLeastOne::from(std::num::NonZeroU32::new(1).unwrap()).get(),
            1
        );
        AtLeastTwo::try_from(std::num::NonZeroU32::new(2).unwrap()).unwrap();
        AtLeastTwo::try_from(std::num::NonZeroU32::new(1).unwrap()).expect_err("less than two");

        // `u8` holds nothing below zero, so the minimum renders no
        // check of its own; the maximum does.
        Percent::try_from(0).unwrap();
        Percent::try_from(101).expect_err("greater than one hundred");

        // FromStr parses the inner type and then runs the same checks.
        assert_eq!("10".parse::<Count>().unwrap(), count);
        "7".parse::<Count>().expect_err("not a multiple of five");
        "ten".parse::<Count>().expect_err("not a number at all");
        assert_eq!(count.to_string(), "10");

        // The hand-written Deserialize runs the same checks.
        assert_eq!(serde_json::from_str::<Count>("10").unwrap(), count);
        serde_json::from_str::<Count>("7").expect_err("not a multiple of five");

        // The JsonSchema impl reports each bound as its own keyword,
        // all of them `f64`.
        let mut generator = schemars::r#gen::SchemaGenerator::default();
        assert_eq!(
            serde_json::to_value(<Count as schemars::JsonSchema>::json_schema(&mut generator))
                .unwrap(),
            serde_json::json!({
                "type": "integer",
                "format": "uint32",
                "minimum": 5.0,
                "maximum": 100.0,
                "multipleOf": 5.0,
            })
        );
        // The elided check is still reported.
        assert_eq!(
            serde_json::to_value(<Percent as schemars::JsonSchema>::json_schema(
                &mut generator
            ))
            .unwrap(),
            serde_json::json!({
                "type": "integer",
                "format": "uint8",
                "minimum": 0.0,
                "maximum": 100.0,
            })
        );
    }
}

// Float constraints over both inner types they reach, one with the
// exclusive bounds and one with the inclusive bounds and a multiple.
// Each refuses a NaN.
#[test]
fn test_render_constrained_newtype_float() {
    // Every trait Settings::maximal() asks for except Default: a
    // derived Default would hand back 0.0, which both of these
    // constraints refuse.
    let settings = [
        TypespaceTrait::Display,
        TypespaceTrait::FromStr,
        TypespaceTrait::Eq,
        TypespaceTrait::PartialEq,
        TypespaceTrait::Ord,
        TypespaceTrait::PartialOrd,
        TypespaceTrait::Hash,
        TypespaceTrait::Copy,
    ]
    .into_iter()
    .fold(
        Settings::typical().with_required_trait(TypespaceTrait::JsonSchema),
        Settings::with_desired_trait,
    );
    let mut builder = TypespaceBuilder::new(settings);

    builder
        .insert("f64".to_string(), Type::Float("f64".to_string()))
        .unwrap();
    builder
        .insert("f32".to_string(), Type::Float("f32".to_string()))
        .unwrap();

    builder
        .insert(
            "ratio".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("f64".to_string())
                    .name("Ratio")
                    .constraints(NewtypeConstraints::Float {
                        min: Some(FloatConstraint::Exclusive(0.0)),
                        max: Some(FloatConstraint::Exclusive(1.0)),
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    builder
        .insert(
            "scale".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("f32".to_string())
                    .name("Scale")
                    .constraints(NewtypeConstraints::Float {
                        min: Some(FloatConstraint::Inclusive(-1.0)),
                        max: Some(FloatConstraint::Inclusive(1.0)),
                        multiple_of: Some(0.5),
                    }),
            ),
        )
        .unwrap();

    // A multiple that binary floating point cannot hold exactly.
    builder
        .insert(
            "tenths".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("f64".to_string())
                    .name("Tenths")
                    .constraints(NewtypeConstraints::Float {
                        min: None,
                        max: None,
                        multiple_of: Some(0.1),
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = ts.to_codespace().into_stream();

    #[check_and_include("tests/output/test_render_constrained_newtype_float.rs", out)]
    fn inner() {
        use import::*;

        let ratio = Ratio::try_from(0.5).unwrap();
        assert_eq!(*ratio, 0.5);
        Ratio::try_from(0.0).expect_err("not greater than zero");
        Ratio::try_from(1.0).expect_err("not less than one");

        Scale::try_from(-1.0).unwrap();
        Scale::try_from(0.5).unwrap();
        Scale::try_from(-1.5).expect_err("less than negative one");
        Scale::try_from(1.5).expect_err("greater than one");
        Scale::try_from(0.25).expect_err("not a multiple of one half");

        // 0.3 % 0.1 is not zero in binary floating point; the check still
        // accepts it, as a JSON Schema validator does.
        Tenths::try_from(0.3).unwrap();
        Tenths::try_from(0.7).unwrap();
        Tenths::try_from(-1.2).unwrap();
        Tenths::try_from(0.0).unwrap();
        Tenths::try_from(0.35).expect_err("not a multiple of one tenth");

        // A NaN compares false against every bound, so the checks
        // refuse it first.
        Ratio::try_from(f64::NAN).expect_err("not a number");
        Scale::try_from(f32::NAN).expect_err("not a number");

        // FromStr parses the inner type and then runs the same checks.
        assert_eq!("0.5".parse::<Ratio>().unwrap(), ratio);
        "1".parse::<Ratio>().expect_err("not less than one");
        "half".parse::<Ratio>().expect_err("not a number at all");
        assert_eq!(ratio.to_string(), "0.5");

        // The hand-written Deserialize runs the same checks.
        assert_eq!(serde_json::from_str::<Ratio>("0.5").unwrap(), ratio);
        serde_json::from_str::<Ratio>("1").expect_err("not less than one");

        // The JsonSchema impl reports each bound as its own keyword.
        let mut generator = schemars::r#gen::SchemaGenerator::default();
        assert_eq!(
            serde_json::to_value(<Ratio as schemars::JsonSchema>::json_schema(&mut generator))
                .unwrap(),
            serde_json::json!({
                "type": "number",
                "format": "double",
                "exclusiveMinimum": 0.0,
                "exclusiveMaximum": 1.0,
            })
        );
        assert_eq!(
            serde_json::to_value(<Scale as schemars::JsonSchema>::json_schema(&mut generator))
                .unwrap(),
            serde_json::json!({
                "type": "number",
                "format": "float",
                "minimum": -1.0,
                "maximum": 1.0,
                "multipleOf": 0.5,
            })
        );
    }
}

#[test]
fn test_render_constrained_newtype_allow_list() {
    let settings = Settings::typical()
        .with_desired_trait(TypespaceTrait::PartialEq)
        .with_desired_trait(TypespaceTrait::JsonSchema);
    let ts = {
        let mut builder = TypespaceBuilder::new(settings);

        builder.insert("string".to_string(), Type::String).unwrap();

        builder
            .insert(
                "constrained string".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("string".to_string())
                        .name("ConstrainedString")
                        .constraints(typespace::build::NewtypeConstraints::AllowList(vec![
                            JsonValue(serde_json::json! { "tomax" }),
                            JsonValue(serde_json::json! { "xamot" }),
                        ])),
                ),
            )
            .unwrap();

        builder.finalize(no_cycles).unwrap()
    };
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_render_constrained_newtype_allow_list.rs", out)]
    fn inner() {
        use import::*;

        let tomax = ConstrainedString::try_from("tomax".to_string()).unwrap();
        let _xamot = ConstrainedString::try_from("xamot".to_string()).unwrap();
        ConstrainedString::try_from("zartan".to_string()).expect_err("not on the list");

        // The hand-written Deserialize runs the same check.
        assert_eq!(
            serde_json::from_str::<ConstrainedString>("\"tomax\"").unwrap(),
            tomax
        );
        serde_json::from_str::<ConstrainedString>("\"zartan\"").expect_err("not on the list");

        let schema = schemars::schema_for!(ConstrainedString);
        assert_eq!(
            schema.schema.enum_values,
            Some(vec![serde_json::json!("tomax"), serde_json::json!("xamot")])
        );
    }
}

// A list newtype's FromStr parses the inner type and then applies the
// list through the TryFrom constructor, so a value off the list and a
// value that is not an i64 both fail with a ConversionError. The newtype
// has no TryFrom<&str>: parsing is FromStr alone.
#[test]
fn test_list_newtype_from_str_integer() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::Display)
        .with_required_trait(TypespaceTrait::FromStr);
    let mut builder = TypespaceBuilder::new(settings);
    builder
        .insert("i64".to_string(), Type::Integer("i64".to_string()))
        .unwrap();
    builder
        .insert(
            "block size".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("i64".to_string())
                    .name("BlockSize")
                    .constraints(NewtypeConstraints::AllowList(vec![
                        JsonValue(serde_json::json!(512)),
                        JsonValue(serde_json::json!(2048)),
                        JsonValue(serde_json::json!(4096)),
                    ])),
            ),
        )
        .unwrap();
    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_list_newtype_from_str_integer.rs", out)]
    fn inner() {
        use import::*;

        let size = "512".parse::<BlockSize>().unwrap();
        assert_eq!(size.to_string(), "512");
        let err = "513".parse::<BlockSize>().expect_err("not on the list");
        assert_eq!(err.to_string(), "invalid value");
        "many".parse::<BlockSize>().expect_err("not an i64");
    }
}

// A deny list over a String rejects the listed values through FromStr
// the same way it does through TryFrom<String>.
#[test]
fn test_list_newtype_from_str_string_deny_list() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::FromStr);
    let mut builder = TypespaceBuilder::new(settings);
    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "username".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("Username")
                    .constraints(NewtypeConstraints::DenyList(vec![
                        JsonValue(serde_json::json!("root")),
                        JsonValue(serde_json::json!("admin")),
                    ])),
            ),
        )
        .unwrap();
    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_list_newtype_from_str_string_deny_list.rs", out)]
    fn inner() {
        use import::*;

        "alice".parse::<Username>().unwrap();
        "root".parse::<Username>().expect_err("on the deny list");
        Username::try_from("admin".to_string()).expect_err("on the deny list");
    }
}

// A list newtype's FromStr delegates to the inner type's FromStr, so
// the view reports the trait only where the inner type implements it,
// and the rendered output agrees with the view.
#[test]
fn list_newtype_has_from_str_only_over_a_from_str_inner() {
    let mut builder = typespace_builder!(
        Settings::minimal().with_desired_trait(TypespaceTrait::FromStr),
        {
            struct Point {
                x: u32,
            }
        }
    );
    builder
        .insert("i64".to_string(), Type::Integer("i64".to_string()))
        .unwrap();
    builder
        .insert(
            "size".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("i64".to_string())
                    .name("Size")
                    .constraints(NewtypeConstraints::AllowList(vec![JsonValue(
                        serde_json::json!(512),
                    )])),
            ),
        )
        .unwrap();
    builder
        .insert(
            "origin".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("Point".to_string())
                    .name("Origin")
                    .constraints(NewtypeConstraints::AllowList(vec![JsonValue(
                        serde_json::json!({ "x": 0 }),
                    )])),
            ),
        )
        .unwrap();
    let ts = builder.finalize(no_cycles).unwrap();

    assert!(
        ts.get_type(&"size".to_string())
            .has_impl(TypespaceTrait::FromStr)
    );
    assert!(
        !ts.get_type(&"origin".to_string())
            .has_impl(TypespaceTrait::FromStr)
    );

    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    assert!(common::has_impl(&file, "FromStr", "Size"));
    assert!(!common::has_impl(&file, "FromStr", "Origin"));
}

// An allow-list newtype granted FromStr and Display renders both impls,
// so an untagged enum whose payload it is can forward to them.
#[test]
fn allow_list_newtype_renders_from_str_and_display() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Display)
        .with_required_trait(TypespaceTrait::FromStr);
    let mut builder = TypespaceBuilder::new(settings);

    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "constrained string".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("ConstrainedString")
                    .constraints(NewtypeConstraints::AllowList(vec![
                        JsonValue(serde_json::json! { "tomax" }),
                        JsonValue(serde_json::json! { "xamot" }),
                    ])),
            ),
        )
        .unwrap();

    let ts = builder
        .finalize(no_cycles)
        .expect("a constrained newtype realizes both traits itself");
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "FromStr", "ConstrainedString"),
        "no FromStr impl for an allow-list newtype granted the trait"
    );
    assert!(
        common::has_impl(&file, "Display", "ConstrainedString"),
        "no Display impl for an allow-list newtype granted the trait"
    );
}

// The fallback constraint. `Coords` renders the part of the source
// schema typespace can state, and the schema itself carries the rest
// (`multipleOf`), checked at run time against the serialized value. Both
// entry points run the check: the `TryFrom` constructor and the
// hand-written `Deserialize`.
//
// Struct builders are off so that `Coords` owns no inherent impl: the
// newtype's `impl From<EvenCoords> for Coords` is attributed to `Coords`
// by the classifier in tests/item_order.rs, which reads ownership from
// the locally declared side and has no way to tell a newtype's
// out-of-Self conversion from an into-Self one when both sides are
// declared in the same file.
#[test]
fn test_render_constrained_newtype_json_schema() {
    let schema = serde_json::json! {{
        "type": "object",
        "properties": {
            "x": { "type": "integer", "multipleOf": 2 },
            "y": { "type": "integer" },
        },
        "required": ["x", "y"],
    }};

    let ts = {
        let mut builder = typespace_builder!(Settings::maximal().with_struct_builder(false), {
            struct Coords {
                x: i64,
                y: i64,
            }
        });

        builder
            .insert(
                "EvenCoords".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("Coords".to_string())
                        .name("EvenCoords")
                        .constraints(NewtypeConstraints::JsonSchema(JsonValue::new(
                            schema.clone(),
                        ))),
                ),
            )
            .unwrap();

        builder.finalize(no_cycles).unwrap()
    };
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_render_constrained_newtype_json_schema.rs", out)]
    fn inner() {
        use import::*;

        let even = EvenCoords::try_from(Coords { x: 2, y: 5 }).unwrap();
        assert_eq!(even.x, 2);
        EvenCoords::try_from(Coords { x: 3, y: 5 }).expect_err("x is odd");

        // The hand-written Deserialize runs the same check.
        assert_eq!(
            serde_json::from_str::<EvenCoords>(r#"{"x":2,"y":5}"#).unwrap(),
            even
        );
        serde_json::from_str::<EvenCoords>(r#"{"x":3,"y":5}"#).expect_err("x is odd");

        // A value of the newtype is an inner value that also passes the check,
        // so the JsonSchema impl reports the allOf of the inner type's schema
        // and the stored one, keyword for keyword as schemars holds it (so
        // `multipleOf` comes back as a float).
        let stored = serde_json::to_value(
            serde_json::from_value::<schemars::schema::Schema>(schema).unwrap(),
        )
        .unwrap();
        let mut generator = schemars::r#gen::SchemaGenerator::default();
        assert_eq!(
            serde_json::to_value(<EvenCoords as schemars::JsonSchema>::json_schema(
                &mut generator
            ))
            .unwrap(),
            serde_json::json!({
                "allOf": [{ "$ref": "#/definitions/Coords" }, stored],
            })
        );
    }
}

// The same constraint over a `String`, which can carry Display and
// FromStr where the struct above cannot. The schema is an `anyOf` of two
// string constraints, which `NewtypeConstraints::String` has no way to
// state: either the value starts with "a" or it is at most three
// characters long.
#[test]
fn test_render_constrained_newtype_json_schema_string() {
    let schema = serde_json::json! {{
        "anyOf": [
            { "type": "string", "pattern": "^a" },
            { "type": "string", "maxLength": 3 },
        ],
    }};

    let ts = {
        let mut builder = TypespaceBuilder::new(Settings::maximal());

        builder.insert("string".to_string(), Type::String).unwrap();
        builder
            .insert(
                "Terse".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("string".to_string())
                        .name("Terse")
                        .constraints(NewtypeConstraints::JsonSchema(JsonValue::new(schema))),
                ),
            )
            .unwrap();

        builder.finalize(no_cycles).unwrap()
    };
    let out = common::codespace(&ts).into_stream();

    #[check_and_include(
        "tests/output/test_render_constrained_newtype_json_schema_string.rs",
        out
    )]
    fn inner() {
        use import::*;

        // FromStr parses the inner type and then checks the result.
        let terse = "wx".parse::<Terse>().unwrap();
        assert_eq!(terse.to_string(), "wx");
        "alphabet"
            .parse::<Terse>()
            .expect("an a-word of any length");
        "wxyz"
            .parse::<Terse>()
            .expect_err("neither an a-word nor terse");

        assert_eq!(serde_json::from_str::<Terse>("\"wx\"").unwrap(), terse);
        serde_json::from_str::<Terse>("\"wxyz\"").expect_err("neither an a-word nor terse");
    }
}

// A stored schema names its own draft through `$schema`. This one is
// draft-07 and uses the array form of `items`, which draft 2020-12
// refuses to compile, so the generated code building at all proves the
// declared draft governs validation; the assertions prove the keywords
// are enforced.
#[test]
fn test_render_constrained_newtype_json_schema_draft() {
    let schema = serde_json::json! {{
        "$schema": "http://json-schema.org/draft-07/schema#",
        "type": "array",
        "items": [{ "type": "integer" }, { "type": "integer" }],
        "additionalItems": false,
    }};

    let ts = {
        let mut builder = TypespaceBuilder::new(Settings::maximal());

        builder
            .insert("i64".to_string(), Type::Integer("i64".to_string()))
            .unwrap();
        builder
            .insert("vec".to_string(), Type::Vec("i64".to_string()))
            .unwrap();
        builder
            .insert(
                "Pair".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("vec".to_string())
                        .name("Pair")
                        .constraints(NewtypeConstraints::JsonSchema(JsonValue::new(schema))),
                ),
            )
            .unwrap();

        builder.finalize(no_cycles).unwrap()
    };
    let out = common::codespace(&ts).into_stream();

    #[check_and_include(
        "tests/output/test_render_constrained_newtype_json_schema_draft.rs",
        out
    )]
    fn inner() {
        use import::*;

        Pair::try_from(vec![2, 4]).unwrap();
        Pair::try_from(vec![2, 4, 6]).expect_err("additionalItems refuses a third element");
    }
}

// A stored schema that names no draft is validated as draft-07, the
// dialect schemars 0.8 reports, rather than the `jsonschema` crate's
// default of 2020-12. The array form of `items` proves it: 2020-12
// refuses to compile that form, so the generated code building at all
// is the evidence, and the assertion shows `additionalItems` enforced.
#[test]
fn json_schema_constraint_without_a_draft_validates_as_draft_07() {
    let schema = serde_json::json! {{
        "type": "array",
        "items": [{ "type": "integer" }, { "type": "integer" }],
        "additionalItems": false,
    }};

    let ts = {
        let mut builder = TypespaceBuilder::new(Settings::maximal());

        builder
            .insert("i64".to_string(), Type::Integer("i64".to_string()))
            .unwrap();
        builder
            .insert("vec".to_string(), Type::Vec("i64".to_string()))
            .unwrap();
        builder
            .insert(
                "Pair".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("vec".to_string())
                        .name("Pair")
                        .constraints(NewtypeConstraints::JsonSchema(JsonValue::new(schema))),
                ),
            )
            .unwrap();

        builder.finalize(no_cycles).unwrap()
    };
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_json_schema_constraint_without_a_draft.rs", out)]
    fn inner() {
        use import::*;

        Pair::try_from(vec![2, 4]).unwrap();
        Pair::try_from(vec![2, 4, 6]).expect_err("additionalItems refuses a third element");
    }
}

// The `JsonSchema` impl reports a stored schema as part of the type's
// schema, keyword by keyword, so the trait exists only when schemars
// 0.8 can hold every keyword.

/// Build a `Pair` newtype over `Vec<i64>` constrained by `schema`.
fn schema_constrained_pair(
    settings: Settings,
    schema: serde_json::Value,
) -> TypespaceBuilder<String> {
    let mut builder = TypespaceBuilder::new(settings);
    builder
        .insert("i64".to_string(), Type::Integer("i64".to_string()))
        .unwrap();
    builder
        .insert("vec".to_string(), Type::Vec("i64".to_string()))
        .unwrap();
    builder
        .insert(
            "Pair".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("vec".to_string())
                    .name("Pair")
                    .constraints(NewtypeConstraints::JsonSchema(JsonValue::new(schema))),
            ),
        )
        .unwrap();
    builder
}

/// The conflict `finalize` reports when `JsonSchema` is required of a
/// newtype whose stored schema schemars cannot hold, checked down to
/// the keyword it names.
fn refused_keyword(schema: serde_json::Value) -> String {
    let builder = schema_constrained_pair(
        Settings::minimal().with_required_trait(TypespaceTrait::JsonSchema),
        schema,
    );
    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("a schema schemars cannot hold refuses JsonSchema");
    };
    assert_eq!(conflicts.len(), 1, "{conflicts:#?}");
    let conflict = &conflicts[0];
    assert_eq!(conflict.required, TypespaceTrait::JsonSchema);
    assert_eq!(conflict.offender, "Pair");
    match &conflict.reason {
        OffenderReason::SchemaKeyword { keyword } => keyword.clone(),
        other => panic!("expected SchemaKeyword, got {other:?}"),
    }
}

/// A 2020-12 keyword has no field in schemars 0.8, so the trait is
/// refused and the conflict names the keyword.
#[test]
fn json_schema_constraint_with_a_2020_12_keyword_refuses_json_schema() {
    let keyword = refused_keyword(serde_json::json! {{
        "type": "array",
        "prefixItems": [{ "type": "integer" }],
    }});
    assert_eq!(keyword, "prefixItems");
}

/// A keyword nested below the root is found the same way.
#[test]
fn json_schema_constraint_with_a_nested_unknown_keyword_refuses_json_schema() {
    let keyword = refused_keyword(serde_json::json! {{
        "type": "array",
        "items": { "type": "integer", "exclusiveMaximumValue": 3 },
    }});
    assert_eq!(keyword, "exclusiveMaximumValue");
}

/// A `$ref` points into the document the constraint came from, which
/// the reported schema does not carry. The reference here resolves, to
/// the schema itself, since one that did not would not compile.
#[test]
fn json_schema_constraint_with_a_ref_refuses_json_schema() {
    let keyword = refused_keyword(serde_json::json! {{
        "$ref": "#",
    }});
    assert_eq!(keyword, "$ref");
}

/// A `$schema` naming any draft but draft-07 is refused, since the
/// reported document is draft-07 whatever the constraint says.
#[test]
fn json_schema_constraint_naming_another_draft_refuses_json_schema() {
    let keyword = refused_keyword(serde_json::json! {{
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "array",
    }});
    assert_eq!(keyword, "$schema");
}

/// The same schema with `JsonSchema` merely desired finalizes; the
/// trait is withheld from the newtype and nothing else.
#[test]
fn json_schema_constraint_schemars_cannot_hold_withholds_desired_json_schema() {
    let builder = schema_constrained_pair(
        Settings::minimal().with_desired_trait(TypespaceTrait::JsonSchema),
        serde_json::json! {{
            "type": "array",
            "prefixItems": [{ "type": "integer" }],
        }},
    );
    let ts = builder
        .finalize(no_cycles)
        .expect("a desired trait is withheld, not refused");
    assert!(
        !ts.get_type(&"Pair".to_string())
            .has_impl(TypespaceTrait::JsonSchema)
    );
}

// `feasibility` in `trait_resolution.rs` answers `IfSomeChildren`
// for Display and FromStr on two kinds of type, and the renderer writes
// the impls that answer stands for:
//
// - a newtype struct ("A newtype's Display is always the inner value's
//   Display"); `NewtypeStruct::render` in `build/structs.rs` forwards
//   both traits to the inner type;
// - an untagged all-item-variant enum ("Display/FromStr forward to
//   whichever payload types the variants carry"); `Enum::render` in
//   `build/enums.rs` writes both from the variants' payloads.
//
// A trait granted this way must never reach `render_derives`
// (`lib.rs`), whose guard panics: "trying to derive Display which
// requires a manual implementation; this is a bug". The tests below
// pin the impls, so a renderer that dropped one would panic rather
// than emit a type missing the trait it was granted.

// `feasibility` answers `IfSomeChildren(inner)` for both traits,
// and required resolution grants them: the `String` inner satisfies the
// forwarded obligations.
#[test]
fn newtype_display_and_from_str_render() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Display)
            .with_required_trait(TypespaceTrait::FromStr),
        {
            struct Wrapper(String);
        }
    );
    let ts = builder
        .finalize(no_cycles)
        .expect("a newtype forwards Display and FromStr to its inner type");
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "Display", "Wrapper"),
        "no Display impl for Wrapper"
    );
    assert!(
        common::has_impl(&file, "FromStr", "Wrapper"),
        "no FromStr impl for Wrapper"
    );
}

// An unconstrained newtype's FromStr forwards to the inner type's,
// which is exactly the obligation `feasibility` hands back. The inner
// type here is `u32`, so a body that assumed a `String` inner would not
// compile; the snapshot puts it through the compiler.
#[test]
fn test_newtype_from_str_forwards_to_a_non_string_inner() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Debug)
            .with_required_trait(TypespaceTrait::PartialEq)
            .with_desired_trait(TypespaceTrait::Display)
            .with_desired_trait(TypespaceTrait::FromStr),
        {
            struct Port(u32);
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "Display", "Port"),
        "no Display impl for Port"
    );
    assert!(
        common::has_impl(&file, "FromStr", "Port"),
        "no FromStr impl for Port"
    );

    #[check_and_include(
        "tests/output/test_newtype_from_str_forwards_to_a_non_string_inner.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        assert_eq!("8080".parse::<Port>().unwrap(), Port(8080));
        assert!("not a port".parse::<Port>().is_err());
        assert_eq!(Port(8080).to_string(), "8080");
    }
}

// TYPIFY COMPAT: an unconstrained newtype directly over `String` takes
// the value verbatim, so its `FromStr` cannot fail and typify 1 writes
// no `TryFrom` impls beside it. The pinned form is `StringVersion` in
// typify 1's `various-enums.rs`.
#[test]
fn test_newtype_from_str_wraps_a_string_inner() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Debug)
            .with_required_trait(TypespaceTrait::PartialEq)
            .with_desired_trait(TypespaceTrait::Display)
            .with_desired_trait(TypespaceTrait::FromStr),
        {
            struct Wrapper(String);
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();
    let rendered = common::codespace(&ts).into_stream().to_string();

    assert!(
        !rendered.contains(&quote! { ::std::convert::TryFrom }.to_string()),
        "a String newtype carries no TryFrom impls:\n{rendered}"
    );

    #[check_and_include(
        "tests/output/test_newtype_from_str_wraps_a_string_inner.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        // The error type is `Infallible`, so every input parses.
        assert_eq!(
            "not a number".parse::<Wrapper>().unwrap(),
            Wrapper("not a number".to_string())
        );
        assert_eq!(Wrapper("hi".to_string()).to_string(), "hi");
    }
}

// `Settings::maximal` desires Display and FromStr, so the desired phase
// reads the same feasibility table and grants both to any newtype whose
// inner type has them. The preset that asks for the most renders the
// most ordinary wrapper type.
#[test]
fn maximal_settings_newtype_renders() {
    let builder = typespace_builder!(Settings::maximal(), {
        struct Wrapper(String);
    });
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        file.items
            .iter()
            .any(|item| matches!(item, syn::Item::Struct(s) if s.ident == "Wrapper")),
        "Wrapper missing from output"
    );
}

// `feasibility` answers `IfSomeChildren` with the payload types as
// obligations, and both payloads (`String`, `u32`) satisfy them, so
// finalization grants the trait and `Enum::render` writes the impl.
#[test]
fn untagged_enum_display_renders() {
    let builder = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::Display),
        {
            #[untagged]
            enum U {
                Text(String),
                Count(u32),
            }
        }
    );
    let ts = builder
        .finalize(no_cycles)
        .expect("an untagged item enum forwards Display to its payloads");
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "Display", "U"),
        "no Display impl for U"
    );
}

// The FromStr half of the same pair, on a single-variant enum so the
// intended parse is unambiguous.
#[test]
fn untagged_enum_from_str_renders() {
    let builder = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::FromStr),
        {
            #[untagged]
            enum Parsed {
                Count(u32),
            }
        }
    );
    let ts = builder
        .finalize(no_cycles)
        .expect("an untagged item enum forwards FromStr to its payloads");
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "FromStr", "Parsed"),
        "no FromStr impl for Parsed"
    );
}
// An untagged enum's generated `FromStr` is a first-match-wins chain, so
// a variant whose payload parses every string always wins and every
// later variant is dead code. `Display` keeps forwarding to the variant
// payloads; `FromStr` does not.
#[test]
fn untagged_enum_with_irrefutable_payload_loses_from_str() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_desired_trait(TypespaceTrait::Display)
            .with_desired_trait(TypespaceTrait::FromStr),
        {
            #[untagged]
            enum StrOrInt {
                Text(String),
                Count(u32),
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "Display", "StrOrInt"),
        "no Display impl for StrOrInt"
    );
    assert!(
        !common::has_impl(&file, "FromStr", "StrOrInt"),
        "StrOrInt implements FromStr, but its Text arm parses every \
         string, so Count is unreachable"
    );
}

// The same enum with the variants swapped. The answer does not depend on
// where the irrefutable payload sits in the variant list: typify 1 uses
// `.any()`, and its `IntOrStr` in `multiple-instance-types.rs` has the
// `String` variant last and still gets `Display` with no `FromStr`.
#[test]
fn untagged_enum_with_irrefutable_payload_last_loses_from_str() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_desired_trait(TypespaceTrait::Display)
            .with_desired_trait(TypespaceTrait::FromStr),
        {
            #[untagged]
            enum IntOrStr {
                Count(u32),
                Text(String),
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "Display", "IntOrStr"),
        "no Display impl for IntOrStr"
    );
    assert!(
        !common::has_impl(&file, "FromStr", "IntOrStr"),
        "IntOrStr implements FromStr, but its Text arm parses every \
         string, so Display and FromStr do not round-trip"
    );
}

// The property is syntactic, not semantic. A native declaring `FromStr`
// says nothing about which strings it accepts, and a newtype whose only
// pattern is `".*"` has a validation step between the `&str` and the
// constructed value even though the pattern accepts every string.
// Neither payload is irrefutable, so the enum keeps both traits. This is
// typify 1's `IdOrName` / `IdOrYolo`.
#[test]
fn untagged_enum_with_pattern_constrained_payload_keeps_from_str() {
    let mut builder = TypespaceBuilder::new(
        Settings::minimal()
            .with_desired_trait(TypespaceTrait::Display)
            .with_desired_trait(TypespaceTrait::FromStr),
    );

    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "::id::Id".to_string(),
            Type::Native(Native::new(
                "::id::Id",
                [TypespaceTrait::Display, TypespaceTrait::FromStr]
                    .into_iter()
                    .collect::<TypespaceTraitSet>(),
                Vec::new(),
            )),
        )
        .unwrap();
    builder
        .insert(
            "Yolo".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("Yolo")
                    .constraints(NewtypeConstraints::String {
                        min: None,
                        max: None,
                        patterns: vec![".*".to_string()],
                    }),
            ),
        )
        .unwrap();
    builder
        .insert(
            "IdOrYolo".to_string(),
            Enum::new()
                .name("IdOrYolo")
                .tag_type(EnumTagType::Untagged)
                .variants([
                    EnumVariant::new("Id", VariantDetails::Item("::id::Id".to_string())),
                    EnumVariant::new("Yolo", VariantDetails::Item("Yolo".to_string())),
                ])
                .build()
                .unwrap(),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "Display", "IdOrYolo"),
        "no Display impl for IdOrYolo"
    );
    assert!(
        common::has_impl(&file, "FromStr", "IdOrYolo"),
        "no FromStr impl for IdOrYolo: every payload validates, so no \
         arm swallows the rest"
    );
}

// The property is transitive through unconstrained newtypes, so an
// untagged enum over two separate `String` newtypes is in exactly the
// same position as one with a bare `String` payload: the first arm
// always wins. The newtypes keep their own `FromStr`; the enum does not.
// This is typify 1's `ReferencesObjectValue`.
#[test]
fn untagged_enum_over_string_newtypes_loses_from_str() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_desired_trait(TypespaceTrait::Display)
            .with_desired_trait(TypespaceTrait::FromStr),
        {
            struct Reference(String);
            struct Literal(String);

            #[untagged]
            enum ReferenceOrLiteral {
                Reference(Reference),
                Literal(Literal),
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();

    assert!(
        common::has_impl(&file, "FromStr", "Reference"),
        "no FromStr impl for Reference"
    );
    assert!(
        common::has_impl(&file, "Display", "ReferenceOrLiteral"),
        "no Display impl for ReferenceOrLiteral"
    );
    assert!(
        !common::has_impl(&file, "FromStr", "ReferenceOrLiteral"),
        "ReferenceOrLiteral implements FromStr, but its Reference arm \
         parses every string, so Literal is unreachable"
    );

    // The assertions above say why; the snapshot says what, and puts
    // the answer through the compiler: the spliced-in enum has no
    // `FromStr` for a dead `Literal` arm to hide in.
    #[check_and_include(
        "tests/output/untagged_enum_over_string_newtypes_loses_from_str.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        let traits = crate::implemented_traits!(ReferenceOrLiteral);
        assert!(traits.contains(&TypespaceTrait::Display));
        assert!(!traits.contains(&TypespaceTrait::FromStr));

        // Each newtype keeps the irrefutable FromStr of its own that
        // denies the enum its FromStr.
        assert_eq!("#/x".parse::<Reference>().unwrap().0, "#/x");
        assert_eq!("plain".parse::<Literal>().unwrap().0, "plain");

        // Display forwards to whichever payload the value holds.
        assert_eq!(
            ReferenceOrLiteral::Reference(Reference("#/x".to_string())).to_string(),
            "#/x"
        );
        assert_eq!(
            ReferenceOrLiteral::Literal(Literal("plain".to_string())).to_string(),
            "plain"
        );
    }
}

// A desired `FromStr` is dropped silently; a required one is a
// finalization error naming the variant whose payload swallows the rest.
#[test]
fn required_from_str_on_irrefutable_untagged_enum_conflicts() {
    let builder = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::FromStr),
        {
            #[untagged]
            enum StrOrInt {
                Text(String),
                Count(u32),
            }
        }
    );

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("finalization unexpectedly succeeded");
    };
    let message = err.to_string();
    let Error::TraitConflicts { conflicts } = err else {
        panic!("expected TraitConflicts, got: {message}");
    };

    assert_eq!(conflicts.len(), 1, "conflicts: {conflicts:#?}");
    let conflict = &conflicts[0];
    assert_eq!(conflict.required, TypespaceTrait::FromStr);
    assert!(matches!(conflict.origin, RequirementOrigin::GlobalSettings));
    assert_eq!(conflict.offender, "StrOrInt");
    assert!(
        matches!(
            &conflict.reason,
            OffenderReason::IrrefutableVariantPayload { variant } if variant == "Text"
        ),
        "reason: {:#?}",
        conflict.reason
    );
    assert!(
        message.contains("Text"),
        "the message does not name the offending variant:\n{message}"
    );
}

// A `String` constraint with no minimum, no maximum, and no patterns
// says nothing `NewtypeConstraints::None` does not already say, and it
// is the one case where "syntactically constrained" and "irrefutable"
// would disagree. Validation rejects it.
#[test]
fn vacuous_string_constraints_are_rejected() {
    let result = NewtypeStruct::new("string".to_string())
        .name("Vacuous")
        .constraints(NewtypeConstraints::String {
            min: None,
            max: None,
            patterns: Vec::new(),
        })
        .build();

    let Err(err) = result else {
        panic!("a String constraint with no bounds and no patterns is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::VacuousConstraints { name, kind }
                if name == "Vacuous" && *kind == "string"
        ),
        "expected VacuousConstraints, got: {err}"
    );
}

// An allow list with nothing on it admits no value at all, which is a
// mistake at the source rather than a type worth generating.
#[test]
fn empty_allow_list_constraints_are_rejected() {
    let result = NewtypeStruct::new("string".to_string())
        .name("Vacuous")
        .constraints(NewtypeConstraints::AllowList(Vec::new()))
        .build();

    let Err(err) = result else {
        panic!("an empty allow list is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::VacuousConstraints { name, kind }
                if name == "Vacuous" && *kind == "allow list"
        ),
        "expected VacuousConstraints, got: {err}"
    );
}

// A deny list with nothing on it denies nothing, so the newtype is the
// unconstrained one written the long way.
#[test]
fn empty_deny_list_constraints_are_rejected() {
    let result = NewtypeStruct::new("string".to_string())
        .name("Vacuous")
        .constraints(NewtypeConstraints::DenyList(Vec::new()))
        .build();

    let Err(err) = result else {
        panic!("an empty deny list is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::VacuousConstraints { name, kind }
                if name == "Vacuous" && *kind == "deny list"
        ),
        "expected VacuousConstraints, got: {err}"
    );
}

// An array constraint with neither a minimum nor a maximum admits
// every sequence, which is what the unconstrained newtype says.
#[test]
fn vacuous_array_constraints_are_rejected() {
    let result = NewtypeStruct::new("Vec<string>".to_string())
        .name("Vacuous")
        .constraints(NewtypeConstraints::Array {
            min: None,
            max: None,
        })
        .build();

    let Err(err) = result else {
        panic!("an array constraint with no bounds is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::VacuousConstraints { name, kind }
                if name == "Vacuous" && *kind == "array"
        ),
        "expected VacuousConstraints, got: {err}"
    );
}

// The same for an integer constraint that states no keyword at all.
#[test]
fn vacuous_integer_constraints_are_rejected() {
    let result = NewtypeStruct::new("u32".to_string())
        .name("Vacuous")
        .constraints(NewtypeConstraints::Integer {
            min: None,
            max: None,
            multiple_of: None,
        })
        .build();

    let Err(err) = result else {
        panic!("an integer constraint with no keywords is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::VacuousConstraints { name, kind }
                if name == "Vacuous" && *kind == "integer"
        ),
        "expected VacuousConstraints, got: {err}"
    );
}

// And for a float constraint.
#[test]
fn vacuous_float_constraints_are_rejected() {
    let result = NewtypeStruct::new("f64".to_string())
        .name("Vacuous")
        .constraints(NewtypeConstraints::Float {
            min: None,
            max: None,
            multiple_of: None,
        })
        .build();

    let Err(err) = result else {
        panic!("a float constraint with no keywords is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::VacuousConstraints { name, kind }
                if name == "Vacuous" && *kind == "float"
        ),
        "expected VacuousConstraints, got: {err}"
    );
}

// The multiple renders as `value % 0_u32`, which divides by zero.
#[test]
fn an_integer_multiple_of_zero_is_rejected() {
    let result = NewtypeStruct::new("u32".to_string())
        .name("Impossible")
        .constraints(NewtypeConstraints::Integer {
            min: None,
            max: None,
            multiple_of: Some(0),
        })
        .build();

    let Err(err) = result else {
        panic!("a multiple of zero is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::InvalidConstraints { name, kind, reason }
                if name == "Impossible" && *kind == "integer"
                    && reason.contains("the multiple is zero")
        ),
        "expected InvalidConstraints, got: {err}"
    );
}

// A float multiple divides as well, and a negative one admits every
// value a positive one does.
#[test]
fn a_float_multiple_must_be_positive() {
    for multiple in [0.0, -0.5] {
        let result = NewtypeStruct::new("f64".to_string())
            .name("Impossible")
            .constraints(NewtypeConstraints::Float {
                min: None,
                max: None,
                multiple_of: Some(multiple),
            })
            .build();

        let Err(err) = result else {
            panic!("a multiple of {multiple} is rejected");
        };
        assert!(
            matches!(
                &err,
                Error::InvalidConstraints { name, kind, reason }
                    if name == "Impossible" && *kind == "float"
                        && reason.contains("not positive")
            ),
            "expected InvalidConstraints, got: {err}"
        );
    }
}

// Neither a NaN nor an infinity has a literal to compare against.
#[test]
fn a_non_finite_bound_is_rejected() {
    for bound in [f64::INFINITY, f64::NAN] {
        let result = NewtypeStruct::new("f64".to_string())
            .name("Impossible")
            .constraints(NewtypeConstraints::Float {
                min: None,
                max: Some(FloatConstraint::Inclusive(bound)),
                multiple_of: None,
            })
            .build();

        let Err(err) = result else {
            panic!("a bound of {bound} is rejected");
        };
        assert!(
            matches!(
                &err,
                Error::InvalidConstraints { name, kind, reason }
                    if name == "Impossible" && *kind == "float"
                        && reason.contains("no literal form")
            ),
            "expected InvalidConstraints, got: {err}"
        );
    }
}

// An integer constraint compares the wrapped value against integer
// literals, which a `String` does not take.
#[test]
fn integer_constraints_need_an_integer_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::typical());
    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "counted".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("Counted")
                    .constraints(NewtypeConstraints::Integer {
                        min: Some(1),
                        max: None,
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("an integer constraint over a String is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::InvalidConstraints { name, kind, reason }
                if name == "Counted" && *kind == "integer"
                    && reason.contains("not an integer type")
        ),
        "expected InvalidConstraints, got: {err}"
    );
}

// A float constraint wants `f32` or `f64`; a `u32` is neither, even
// though both forms compare the wrapped value the same way.
#[test]
fn float_constraints_need_a_float_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::typical());
    builder
        .insert("u32".to_string(), Type::Integer("u32".to_string()))
        .unwrap();
    builder
        .insert(
            "ratio".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("u32".to_string())
                    .name("Ratio")
                    .constraints(NewtypeConstraints::Float {
                        min: Some(FloatConstraint::Inclusive(0.5)),
                        max: None,
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("a float constraint over a u32 is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::InvalidConstraints { name, kind, reason }
                if name == "Ratio" && *kind == "float"
                    && reason.contains("not a floating-point type")
        ),
        "expected InvalidConstraints, got: {err}"
    );
}

// A length constraint calls `len()`, which a scalar has not got.
#[test]
fn array_constraints_need_a_sequence_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::typical());
    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "tags".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("Tags")
                    .constraints(NewtypeConstraints::Array {
                        min: Some(1),
                        max: None,
                    }),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("an array constraint over a String is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::InvalidConstraints { name, kind, reason }
                if name == "Tags" && *kind == "array" && reason.contains("len()")
        ),
        "expected InvalidConstraints, got: {err}"
    );
}

// JSON Schema patterns carry ECMA-262 unicode semantics (the `u` flag),
// so a unicode property escape matches characters, not bytes, and a
// `\u{..}` escape names a code point.
#[test]
fn string_constraint_patterns_have_unicode_semantics() {
    let mut builder = TypespaceBuilder::new(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Debug)
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::JsonSchema),
    );
    builder.insert("string".to_string(), Type::String).unwrap();
    builder
        .insert(
            "Word".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("string".to_string())
                    .name("Word")
                    .constraints(NewtypeConstraints::String {
                        min: None,
                        max: None,
                        patterns: vec![r"^\p{Letter}+\u{1F354}?$".to_string()],
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();

    #[check_and_include(
        "tests/output/string_constraint_patterns_have_unicode_semantics.rs",
        out
    )]
    fn inner() {
        use import::*;

        let schema = schemars::schema_for!(Word);
        let compiled_schema =
            jsonschema::validator_for(&serde_json::to_value(&schema).unwrap()).unwrap();

        let valid = |s: &str| {
            let _x = Word::try_from(s).unwrap();
            let instance = serde_json::Value::String(s.to_string());
            assert!(
                compiled_schema.validate(&instance).is_ok(),
                "value does not validate against schema"
            );
        };
        let invalid = |s: &str| {
            let _x = Word::try_from(s).expect_err("nope");
            let instance = serde_json::Value::String(s.to_string());
            assert!(
                compiled_schema.validate(&instance).is_err(),
                "value should not validate against schema"
            );
        };

        valid("h\u{e9}llo");
        valid("h\u{e9}llo\u{1F354}");
        invalid("123");
        invalid("\u{1F354}");
    }
}

// A string constraint checks a `&str` and then constructs the inner value
// from it, which takes `String` or `FromStr`. A native that declares
// neither is rejected at finalize rather than in the consumer's build.
#[test]
fn string_constraints_need_a_string_or_from_str_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::minimal());
    builder
        .insert(
            "::some::Opaque".to_string(),
            Type::Native(Native::new(
                "::some::Opaque",
                TypespaceTraitSet::empty(),
                vec![],
            )),
        )
        .unwrap();
    builder
        .insert(
            "Anchored".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("::some::Opaque".to_string())
                    .name("Anchored")
                    .constraints(NewtypeConstraints::String {
                        min: None,
                        max: None,
                        patterns: vec!["^https://".to_string()],
                    }),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("a string constraint over a native without FromStr is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::InvalidConstraints { name, kind, reason }
                if name == "Anchored" && *kind == "string"
                    && reason.contains("`FromStr`")
        ),
        "expected InvalidConstraints, got: {err}"
    );
}

// A bound of 300 over a `u8` renders `300_u8`, which the consumer's
// build refuses. The multiple is checked the same way.
#[test]
fn an_integer_bound_must_fit_the_inner_type() {
    let cases = [(Some(300), None), (None, Some(300))];

    for (max, multiple_of) in cases {
        let mut builder = TypespaceBuilder::new(Settings::typical());
        builder
            .insert("u8".to_string(), Type::Integer("u8".to_string()))
            .unwrap();
        builder
            .insert(
                "bounded".to_string(),
                Type::NewtypeStruct(
                    NewtypeStruct::new("u8".to_string())
                        .name("Bounded")
                        .constraints(NewtypeConstraints::Integer {
                            min: None,
                            max,
                            multiple_of,
                        }),
                ),
            )
            .unwrap();

        let Err(err) = builder.finalize(no_cycles) else {
            panic!("a bound of 300 over a u8 is rejected");
        };
        assert!(
            matches!(
                &err,
                Error::InvalidConstraints { name, kind, reason }
                    if name == "Bounded" && *kind == "integer"
                        && reason.contains("the bound 300 is out of range for u8")
            ),
            "expected InvalidConstraints, got: {err}"
        );
    }
}

// `1e300` is past the end of an `f32`, so the literal would be an
// infinity the consumer's build refuses.
#[test]
fn a_float_bound_must_fit_the_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::typical());
    builder
        .insert("f32".to_string(), Type::Float("f32".to_string()))
        .unwrap();
    builder
        .insert(
            "bounded".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("f32".to_string())
                    .name("Bounded")
                    .constraints(NewtypeConstraints::Float {
                        min: None,
                        max: Some(FloatConstraint::Inclusive(1e300)),
                        multiple_of: None,
                    }),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("a bound of 1e300 over an f32 is rejected");
    };
    assert!(
        matches!(
            &err,
            Error::InvalidConstraints { name, kind, reason }
                if name == "Bounded" && *kind == "float"
                    && reason.contains("out of range for f32")
        ),
        "expected InvalidConstraints, got: {err}"
    );
}

// A minimum above the maximum admits nothing, whichever form states it.
#[test]
fn a_minimum_above_the_maximum_is_rejected() {
    let cases: [(&str, Type<String>, NewtypeConstraints); 3] = [
        (
            "array",
            Type::Vec("u32".to_string()),
            NewtypeConstraints::Array {
                min: Some(3),
                max: Some(2),
            },
        ),
        (
            "integer",
            Type::Integer("u32".to_string()),
            NewtypeConstraints::Integer {
                min: Some(3),
                max: Some(2),
                multiple_of: None,
            },
        ),
        (
            "float",
            Type::Float("f64".to_string()),
            NewtypeConstraints::Float {
                min: Some(FloatConstraint::Inclusive(3.0)),
                max: Some(FloatConstraint::Inclusive(2.0)),
                multiple_of: None,
            },
        ),
    ];

    for (kind, inner, constraints) in cases {
        let mut builder = TypespaceBuilder::new(Settings::typical());
        builder
            .insert("u32".to_string(), Type::Integer("u32".to_string()))
            .unwrap();
        builder.insert("inner".to_string(), inner).unwrap();
        let Err(err) = builder.insert(
            "bounded".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("inner".to_string())
                    .name("Bounded")
                    .constraints(constraints),
            ),
        ) else {
            panic!("a {kind} minimum above its maximum is rejected");
        };
        assert!(
            matches!(
                &err,
                Error::InvalidConstraints { name, kind: found, .. }
                    if name == "Bounded" && found == &kind
            ),
            "expected InvalidConstraints for {kind}, got: {err}"
        );
    }
}

// Float bounds that meet admit nothing when either side excludes the
// meeting point; two inclusive bounds that meet admit that one value.
#[test]
fn float_bounds_that_meet_are_empty_unless_both_include_the_point() {
    let cases = [
        (
            FloatConstraint::Inclusive(1.0),
            FloatConstraint::Exclusive(1.0),
            true,
        ),
        (
            FloatConstraint::Exclusive(1.0),
            FloatConstraint::Inclusive(1.0),
            true,
        ),
        (
            FloatConstraint::Exclusive(1.0),
            FloatConstraint::Exclusive(1.0),
            true,
        ),
        (
            FloatConstraint::Inclusive(1.0),
            FloatConstraint::Inclusive(1.0),
            false,
        ),
    ];

    for (min, max, empty) in cases {
        let mut builder = TypespaceBuilder::new(Settings::typical());
        builder
            .insert("f64".to_string(), Type::Float("f64".to_string()))
            .unwrap();
        let result = builder.insert(
            "bounded".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("f64".to_string())
                    .name("Bounded")
                    .constraints(NewtypeConstraints::Float {
                        min: Some(min),
                        max: Some(max),
                        multiple_of: None,
                    }),
            ),
        );
        assert_eq!(
            result.is_err(),
            empty,
            "bounds {min:?} and {max:?}: {:?}",
            result.err()
        );
    }
}

// The list tests below use the builder directly: the test macro has no
// syntax for allow and deny list constraints.

/// A value on an allow list must be a value of the inner type.
///
/// The list renders through the same walk as a default value, and that
/// walk assumes the value was checked; an unchecked value would panic at
/// render rather than report, and the checked one reports at finalize.
#[test]
fn allow_list_value_must_fit_the_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::minimal());
    builder
        .insert("u32".to_string(), Type::Integer("u32".to_string()))
        .unwrap();
    builder
        .insert(
            "count".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("u32".to_string())
                    .name("Count")
                    .constraints(NewtypeConstraints::AllowList(vec![
                        JsonValue(serde_json::json!(1)),
                        JsonValue(serde_json::json!("two")),
                    ])),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("an allow list value that is not a u32 is rejected");
    };
    assert!(
        matches!(&err, Error::InvalidDefault { value, id, .. }
            if *value == serde_json::json!("two") && id == "u32"),
        "{err:?}"
    );
}

/// A value on a deny list must be a value of the inner type, for the
/// same reason as an allow list value.
#[test]
fn deny_list_value_must_fit_the_inner_type() {
    let mut builder = TypespaceBuilder::new(Settings::minimal());
    builder
        .insert("u32".to_string(), Type::Integer("u32".to_string()))
        .unwrap();
    builder
        .insert(
            "count".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("u32".to_string())
                    .name("Count")
                    .constraints(NewtypeConstraints::DenyList(vec![JsonValue(
                        serde_json::json!(-1),
                    )])),
            ),
        )
        .unwrap();

    let Err(err) = builder.finalize(no_cycles) else {
        panic!("a deny list value that is not a u32 is rejected");
    };
    assert!(
        matches!(&err, Error::InvalidDefault { value, id, .. }
            if *value == serde_json::json!(-1) && id == "u32"),
        "{err:?}"
    );
}

/// A list value on a native is constructed in generated code by
/// deserializing it, inside a `TryFrom` impl the newtype always carries,
/// so the native must implement `Deserialize`. One declared without it
/// conflicts at finalize rather than rendering an impl that cannot work.
#[test]
fn allow_list_value_on_a_native_requires_deserialize() {
    let declared = [
        TypespaceTrait::Clone,
        TypespaceTrait::Debug,
        TypespaceTrait::Serialize,
    ]
    .into_iter()
    .collect::<TypespaceTraitSet>();

    let mut builder = TypespaceBuilder::new(Settings::minimal());
    builder
        .insert(
            "date".to_string(),
            Type::Native(Native::new("chrono::NaiveDate", declared, Vec::new())),
        )
        .unwrap();
    builder
        .insert(
            "holiday".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("date".to_string())
                    .name("Holiday")
                    .constraints(NewtypeConstraints::AllowList(vec![JsonValue(
                        serde_json::json!("2024-01-01"),
                    )])),
            ),
        )
        .unwrap();

    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("a list value on a native demands Deserialize of the native");
    };
    assert_eq!(conflicts.len(), 1, "{conflicts:#?}");
    let conflict = &conflicts[0];
    assert_eq!(conflict.required, TypespaceTrait::Deserialize);
    assert!(matches!(
        &conflict.reason,
        OffenderReason::NativeMissingImpl { type_name } if type_name == "chrono::NaiveDate"
    ));
}

// A JSON schema every value satisfies constrains nothing. Only the two
// schemas that say so outright are caught: whether a longer schema
// admits everything is not a question a check at this level can answer.
#[test]
fn vacuous_json_schema_constraints_are_rejected() {
    for schema in [serde_json::json!(true), serde_json::json!({})] {
        let result = NewtypeStruct::new("string".to_string())
            .name("Vacuous")
            .constraints(NewtypeConstraints::JsonSchema(JsonValue::new(
                schema.clone(),
            )))
            .build();

        let Err(err) = result else {
            panic!("the schema `{schema}` admits every value and is rejected");
        };
        assert!(
            matches!(
                &err,
                Error::VacuousConstraints { name, kind }
                    if name == "Vacuous" && *kind == "JSON schema"
            ),
            "expected VacuousConstraints, got: {err}"
        );
    }
}

#[test]
fn test_enum_derive_default() {
    let builder = typespace_builder!(
        Settings::minimal().with_desired_trait(TypespaceTrait::Default),
        {
            #[default = "Foo"]
            enum EnumExternal {
                Foo,
                Bar(String),
                Baz,
            }

            #[tag = "tag"]
            #[default = { tag: "Foo" }]
            enum EnumInternal {
                Foo,
                Bar(String),
                Baz,
            }

            #[tag = "tag", content = "content"]
            #[default = { tag: "Foo" }]
            enum EnumAdjacent {
                Foo,
                Bar(String),
                Baz,
            }

            #[untagged]
            #[default = null]
            enum EnumUntagged {
                Foo,
                Bar(String),
                Baz,
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_enum_derive_default.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        let instance = EnumExternal::default();
        assert!(matches!(instance, EnumExternal::Foo));

        let instance = EnumInternal::default();
        assert!(matches!(instance, EnumInternal::Foo));

        let instance = EnumAdjacent::default();
        assert!(matches!(instance, EnumAdjacent::Foo));

        let instance = EnumUntagged::default();
        assert!(matches!(instance, EnumUntagged::Foo));
    }
}

#[test]
fn test_enum_generate_default_for_typify() {
    let settings = Settings::minimal()
        .with_desired_trait(TypespaceTrait::Default)
        .with_typify_compat(true);
    let builder = typespace_builder!(settings,
        {
            #[default = "Foo"]
            enum EnumExternal {
                Foo,
                Bar(String),
                Baz,
            }

            #[tag = "tag"]
            #[default = { tag: "Foo" }]
            enum EnumInternal {
                Foo,
                Bar(String),
                Baz,
            }

            #[tag = "tag", content = "content"]
            #[default = { tag: "Foo" }]
            enum EnumAdjacent {
                Foo,
                Bar(String),
                Baz,
            }

            #[untagged]
            #[default = null]
            enum EnumUntagged {
                Foo,
                Bar(String),
                Baz,
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_enum_generate_default_for_typify.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        let instance = EnumExternal::default();
        assert!(matches!(instance, EnumExternal::Foo));

        let instance = EnumInternal::default();
        assert!(matches!(instance, EnumInternal::Foo));

        let instance = EnumAdjacent::default();
        assert!(matches!(instance, EnumAdjacent::Foo));

        let instance = EnumUntagged::default();
        assert!(matches!(instance, EnumUntagged::Foo));
    }
}

#[test]
fn test_enum_generate_default() {
    let builder = typespace_builder!(
        Settings::minimal().with_desired_trait(TypespaceTrait::Default),
        {
            #[default = { Bar: "None" }]
            enum EnumExternal {
                Foo,
                Bar(String),
                Baz,
            }

            #[tag = "tag"]
            #[default = { tag: "Bar", value: "None" }]
            enum EnumInternal {
                Foo,
                Bar { value: String },
                Baz,
            }

            #[tag = "tag", content = "content"]
            #[default = { tag: "Bar", content: "None" }]
            enum EnumAdjacent {
                Foo,
                Bar(String),
                Baz,
            }

            #[untagged]
            #[default = "None"]
            enum EnumUntagged {
                Foo,
                Bar(String),
                Baz,
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_enum_generate_default.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        let instance = EnumExternal::default();
        assert!(matches!(instance, EnumExternal::Bar(value) if value == "None"));

        let instance = EnumInternal::default();
        assert!(matches!(instance, EnumInternal::Bar { value } if value == "None"));

        let instance = EnumAdjacent::default();
        assert!(matches!(instance, EnumAdjacent::Bar(value) if value == "None"));

        let instance = EnumUntagged::default();
        assert!(matches!(instance, EnumUntagged::Bar(value) if value == "None"));
    }
}

#[test]
fn test_struct_defaults() {
    let builder = typespace_builder!(
        Settings::minimal().with_desired_trait(TypespaceTrait::Default),
        {

            #[default = { a: "x" }]
            struct StructAllDefault {
                a: String,
                b: Optional<String>,
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/test_struct_defaults.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        let instance = StructAllDefault::default();
        assert_eq!(instance.a, "x");
        assert_eq!(instance.b, None);
    }
}

// The contract for a struct with an attached default value: the
// hand-written impl takes each property the default value names from
// that value and fills the rest with `Default::default()`.
// `Struct::render` in `build/structs.rs` builds the impl body from the
// value walk in `default.rs`, so the attached value's contents are
// what the impl constructs.
#[test]
fn whole_type_default_value_populates_default_impl() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::Debug)
            .with_required_trait(TypespaceTrait::PartialEq)
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_desired_trait(TypespaceTrait::Default),
        {
            #[default = { b: 7, name: "bob" }]
            struct Config {
                #[default]
                b: u32,
                #[default]
                name: String,
            }
        }
    );
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/whole_type_default_value_populates_default_impl.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        assert_eq!(
            import::Config::default(),
            import::Config {
                b: 7,
                name: "bob".to_string(),
            }
        );
    }
}

/// The generated default functions group by their containing type, in
/// type-name order, not in function-name order.
///
/// A mod's items sort by the key they were added under, and each
/// default function is keyed by its containing type, so one type's
/// functions stay together and the groups follow the type names. typify
/// keys the same way, which is what makes the two agree.
///
/// The graph below is built so the two orderings disagree: by type name
/// `Density` precedes `DensityDistributionNormal`, while by function
/// name `density_distribution_normal_alpha` precedes `density_zeta`.
/// The context also has to be the type name in both the struct and the
/// enum-variant path, since a snake_case context on one side and a
/// CamelCase one on the other would sort every enum variant's functions
/// ahead of every struct's.
#[test]
fn test_default_fn_items_group_by_containing_type() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        struct Density {
            #[default = 1.5]
            zeta: f64,
        }

        enum DensityDistribution {
            Normal {
                #[default = 2.5]
                alpha: f64,
            },
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let rendered = prettyplease::unparse(&file);

    let density = rendered
        .find("fn density_zeta")
        .unwrap_or_else(|| panic!("no density_zeta in:\n{rendered}"));
    let distribution = rendered
        .find("fn density_distribution_normal_alpha")
        .unwrap_or_else(|| panic!("no density_distribution_normal_alpha in:\n{rendered}"));

    assert!(
        density < distribution,
        "`Density` sorts before `DensityDistributionNormal`, so its \
         default function comes first; ordering by function name or \
         mixing snake_case and CamelCase contexts would reverse it:\n{rendered}"
    );
}

#[test]
fn test_optional_nullable_custom_default() {
    let settings = Settings::minimal()
        .with_optional_nullable(OptionalNullable::CustomType(
            ContainerType::option().with_path("super::OptionField"),
        ))
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::Default)
        .with_required_trait(TypespaceTrait::JsonSchema);

    let builder = typespace_builder!(settings, {
        #[default = { piggy_a: "roast beef", piggy_c: null }]
        struct Piggies {
            piggy_a: OptionalNullable<String>,
            piggy_b: OptionalNullable<String>,
            piggy_c: OptionalNullable<String>,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();
    #[check_and_include(
        "tests/output/test_optional_nullable_custom_default.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        use import::*;

        let piggies = Piggies::default();

        assert_eq!(
            piggies.piggy_a,
            OptionField::Present("roast beef".to_string()),
        );
        assert_eq!(piggies.piggy_b, OptionField::Absent);
        assert_eq!(piggies.piggy_c, OptionField::Null);

        let schema = schemars::schema_for!(Piggies);
        let schema = serde_json::to_value(&schema).unwrap();
        let expected = serde_json::json!({
            "$schema": "http://json-schema.org/draft-07/schema#",
            "title": "Piggies",
            "type": "object",
            "properties": {
                "piggy_a": {
                    "type": ["string", "null"]
                },
                "piggy_b": {
                    "type": ["string", "null"]
                },
                "piggy_c": {
                    "type": ["string", "null"]
                }
            }
        });
        assert_eq!(
            schema,
            expected,
            "{}",
            serde_json::to_string_pretty(&schema).unwrap(),
        );
    }
}

// The remainder's element count is read by walking its type, and that
// walk follows aliases and boxes, so it can reach an id it already
// passed. `query_api`'s has_impl_survives_an_alias_cycle_through_a_box
// builds the same loop and finalize accepts it. Without a guard the
// walk never returns. No runtime coverage: `type A = Box<A>;` has no
// finite Rust value, so the rendered code cannot compile.
#[test]
fn test_tuple_struct_rest_cycles_through_a_box() {
    let builder = typespace_builder!(
        Settings::minimal().with_required_trait(TypespaceTrait::JsonSchema),
        {
            type A = Box<A>;
            struct T(String, #[flatten] A);
        }
    );
    let ts = builder
        .finalize(no_cycles)
        .expect("finalize accepts the graph");
    let rendered = common::codespace(&ts).into_stream().to_string();

    // The fixed field is still guaranteed; an unknown remainder count
    // leaves the upper end open.
    assert!(rendered.contains("min_items : Some (1u32)"));
    assert!(!rendered.contains("max_items"));
}

// A rest contributes its own element count to the tuple's bounds: a
// fixed-length array contributes exactly.
#[test]
fn test_tuple_struct_rest_bounds() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_std(Std::Unqualified)
            .with_required_trait(TypespaceTrait::JsonSchema),
        {
            struct Fixed(u32, #[flatten] [u32; 3]);
        }
    );
    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include(
        "tests/output/test_tuple_struct_rest_bounds.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        let array = schemars::schema_for!(import::Fixed).schema.array.unwrap();
        assert_eq!(array.min_items, Some(4));
        assert_eq!(array.max_items, Some(4));
    }
}

// A rest is a sequence of one element type: it is spliced in one element
// at a time and one `additionalItems` schema describes it. A tuple or a
// tuple struct of mixed types is positional, a unit struct's constant
// has to be an array, and a struct is not an array; each is refused at
// finalize.
#[test]
fn test_tuple_struct_rest_must_be_a_sequence() {
    for (name, builder) in [
        (
            "Labeled",
            typespace_builder!(Settings::minimal(), {
                struct Labeled(u32, #[flatten] (String, bool));
            }),
        ),
        (
            "Nested",
            typespace_builder!(Settings::minimal(), {
                struct Mixed(String, u32);
                struct Nested(String, #[flatten] Mixed);
            }),
        ),
        (
            "Tagged",
            typespace_builder!(Settings::minimal(), {
                #[json = "x"]
                struct Lone;
                struct Tagged(u32, #[flatten] Lone);
            }),
        ),
        (
            "Keyed",
            typespace_builder!(Settings::minimal(), {
                struct Point {
                    x: u32,
                }
                struct Keyed(u32, #[flatten] Point);
            }),
        ),
    ] {
        let Err(err) = builder.finalize(no_cycles) else {
            panic!("{name}: a rest that is not a sequence is rejected");
        };
        assert!(
            matches!(&err, Error::InvalidRest { name: offender } if offender == name),
            "{name}: {err}"
        );
    }
}

// A rest's element type is `additionalItems`, whatever sequence holds
// it and through any alias or newtype over that sequence. Each schema
// accepts the serializer's own output and rejects a rest of the wrong
// form, in particular the rest written as one nested array.
#[test]
fn test_tuple_struct_rest_items() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_std(Std::Unqualified)
            .with_required_trait(TypespaceTrait::Serialize)
            .with_required_trait(TypespaceTrait::Deserialize)
            .with_required_trait(TypespaceTrait::JsonSchema),
        {
            struct Tags(u32, #[flatten] Set<String>);
            struct Pair(u32, #[flatten] [bool; 2]);
            struct Rows(u32, #[flatten] Vec<Vec<String>>);
            struct Element {
                text: String,
            }
            struct Referenced(u32, #[flatten] Vec<Element>);
            struct Twice(u32, #[flatten] (String, String));
            struct Flags(bool, bool);
            struct Nested(u32, #[flatten] Flags);
            type Names = Vec<String>;
            struct Aliased(u32, #[flatten] Names);
            struct Wrapper(Vec<String>);
            struct Wrapped(u32, #[flatten] Wrapper);
        }
    );
    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include(
        "tests/output/test_tuple_struct_rest_items.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        // The schema accepts what the serializer writes, the value round
        // trips, and each invalid form is refused by both the schema and
        // the deserializer. Evaluates to the schema for further checks.
        macro_rules! schema_accepts {
            ($ty:ty, $value:expr, [$($invalid:tt),* $(,)?]) => {{
                let schema = serde_json::to_value(schemars::schema_for!($ty)).unwrap();
                let validator = jsonschema::draft7::new(&schema).unwrap();
                let json = serde_json::to_value(&$value).unwrap();
                assert!(validator.is_valid(&json), "{json}");
                let _: $ty = serde_json::from_value(json).unwrap();
                $(
                    let invalid = serde_json::json!($invalid);
                    assert!(!validator.is_valid(&invalid), "{invalid}");
                    assert!(serde_json::from_value::<$ty>(invalid).is_err());
                )*
                schema
            }};
        }

        let schema = schema_accepts!(
            import::Tags,
            import::Tags(1, ["a".to_string(), "b".to_string()].into_iter().collect()),
            [[1, ["a"]], [1, 2]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "string" })
        );
        assert_eq!(schema["minItems"], 1);
        assert!(schema.get("maxItems").is_none());

        let schema = schema_accepts!(
            import::Pair,
            import::Pair(1, [true, false]),
            [[1, true], [1, [true, false]], [1, true, false, true]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "boolean" })
        );
        assert_eq!(schema["minItems"], 3);
        assert_eq!(schema["maxItems"], 3);

        let schema = schema_accepts!(
            import::Rows,
            import::Rows(1, vec![vec!["a".to_string()], vec![]]),
            [[1, "a"], [1, [["a"]]]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "array", "items": { "type": "string" } })
        );

        let schema = schema_accepts!(
            import::Referenced,
            import::Referenced(
                1,
                vec![import::Element {
                    text: "a".to_string()
                }]
            ),
            [[1, { "text": 1 }], [1, [{ "text": "a" }]]]
        );
        assert_eq!(schema["additionalItems"]["$ref"], "#/definitions/Element");

        // A tuple or a tuple struct of one element type is that type a
        // fixed number of times.
        let schema = schema_accepts!(
            import::Twice,
            import::Twice(1, ("a".to_string(), "b".to_string())),
            [[1, "a"], [1, ["a", "b"]], [1, "a", "b", "c"], [1, "a", 2]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "string" })
        );
        assert_eq!(schema["minItems"], 3);
        assert_eq!(schema["maxItems"], 3);

        let schema = schema_accepts!(
            import::Nested,
            import::Nested(1, import::Flags(true, false)),
            [[1, true], [1, [true, false]], [1, true, 2]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "boolean" })
        );
        assert_eq!(schema["minItems"], 3);
        assert_eq!(schema["maxItems"], 3);

        let schema = schema_accepts!(
            import::Aliased,
            import::Aliased(1, vec!["a".to_string()]),
            [[1, ["a"]]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "string" })
        );

        let schema = schema_accepts!(
            import::Wrapped,
            import::Wrapped(1, import::Wrapper(vec!["a".to_string()])),
            [[1, ["a"]]]
        );
        assert_eq!(
            schema["additionalItems"],
            serde_json::json!({ "type": "string" })
        );
    }
}

// A rest the walk cannot see into leaves `additionalItems`
// unconstrained rather than wrong: a native type hides its elements, a
// container with a schema of its own may hold an element type with
// none, which no schema could name, and a unit struct's constant array
// holds values rather than types, though its length is exact.
#[test]
fn test_tuple_struct_rest_unknown_items() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_required_trait(TypespaceTrait::JsonSchema)
            .with_vec_type(
                ContainerType::new("super::OpaqueVec", [TypespaceTraitSet::empty()])
                    .with_provision(TypespaceTrait::JsonSchema, TraitProvision::Always),
            ),
        {
            native super::Opaque: JsonSchema;
            native super::NoSchema: !JsonSchema;
            struct Behind(u32, #[flatten] super::Opaque);
            struct Elementless(u32, #[flatten] Vec<super::NoSchema>);
            #[json = ["x", 2]]
            struct Tail;
            struct Constant(u32, #[flatten] Tail);
        }
    );
    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include(
        "tests/output/test_tuple_struct_rest_unknown_items.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        for schema in [
            serde_json::to_value(schemars::schema_for!(import::Behind)).unwrap(),
            serde_json::to_value(schemars::schema_for!(import::Elementless)).unwrap(),
        ] {
            assert_eq!(schema["additionalItems"], serde_json::json!(true));
            assert_eq!(schema["minItems"], 1);
            assert!(schema.get("maxItems").is_none());
        }

        let schema = serde_json::to_value(schemars::schema_for!(import::Constant)).unwrap();
        assert_eq!(schema["additionalItems"], serde_json::json!(true));
        assert_eq!(schema["minItems"], 3);
        assert_eq!(schema["maxItems"], 3);
    }
}

// A default value has to supply as many elements as the tuple accepts:
// exactly the fields when there is no remainder, and within the
// remainder's own bounds when there is one.
#[test]
fn test_tuple_struct_default_length_bounds() {
    let too_long = typespace_builder!(Settings::minimal(), {
        #[default = [1, 2, 3]]
        struct Pair(u32, u32);
    });
    assert!(matches!(
        too_long.finalize(no_cycles),
        Err(Error::InvalidDefault { ref reason, .. })
            if reason == "expected an array of length 2"
    ));

    let under = typespace_builder!(Settings::minimal(), {
        #[default = [1, 2]]
        struct Bounded(u32, #[flatten] [u32; 2]);
    });
    assert!(matches!(
        under.finalize(no_cycles),
        Err(Error::InvalidDefault { ref reason, .. })
            if reason == "expected an array of length 3"
    ));

    let over = typespace_builder!(Settings::minimal(), {
        #[default = [1, 2, 3, 4]]
        struct Bounded(u32, #[flatten] [u32; 2]);
    });
    assert!(matches!(
        over.finalize(no_cycles),
        Err(Error::InvalidDefault { .. })
    ));

    let just_right = typespace_builder!(Settings::minimal(), {
        #[default = [1, 2, 3]]
        struct Bounded(u32, #[flatten] [u32; 2]);
    });
    assert!(just_right.finalize(no_cycles).is_ok());
}

#[test]
fn flattened_default_value_supplies_the_flattened_property() {
    let builder = typespace_builder!(
        Settings::minimal().with_desired_trait(TypespaceTrait::Default),
        {
            #[default = { "bar": 1, "baz": 2 }]
            struct Foo {
                #[flatten]
                inner: Bar,
            }
            struct Bar {
                bar: u32,
                baz: u32,
            }
        }
    );
    let ts = builder.finalize(no_cycles).expect("finalize succeeds");
    assert!(
        ts.get_type(&"Foo".to_string())
            .has_impl(TypespaceTrait::Default),
        "Foo lost Default even though its default value supplies every field"
    );
}

// A default value only reaches generated code through an impl that
// trait resolution may never grant. A whole-type default renders
// inside a `Default` impl, so a type that never receives `Default`
// never constructs its value, and the natives inside that value are
// never deserialized.
//
// The value walk hands what constructing the value would oblige (here,
// `Deserialize` of the native) to `feasibility` as a conditional
// obligation, weighed only when `Default` itself is decided. Under
// `Settings::minimal()`, where nothing asks for `Default`, the
// obligation never fires and the graph finalizes.
#[test]
fn a_default_value_that_is_never_rendered_requires_nothing() {
    let builder = typespace_builder!(Settings::minimal(), {
        native ::ext::Thing: Clone + !Deserialize;

        #[default = ["x", 7]]
        struct Holder(::ext::Thing, u32);
    });

    let typespace = builder
        .finalize(no_cycles)
        .expect("Holder never gets Default, so its value is never constructed");

    let rendered = common::codespace(&typespace).into_stream().to_string();
    assert!(
        !rendered.contains("Default for Holder"),
        "nothing required Default of Holder, so no impl should be rendered"
    );
}

// A tuple struct's description reaches the schema as the `description`
// keyword, alongside the doc attribute that says the same thing to
// Rust.
#[test]
fn test_tuple_struct_schema_description() {
    let builder = typespace_builder!(
        Settings::minimal()
            .with_std(Std::Unqualified)
            .with_required_trait(TypespaceTrait::JsonSchema),
        {
            /// a widget
            struct Widget(String, u32);
        }
    );

    let ts = builder.finalize(no_cycles).expect("finalize typespace");

    #[check_and_include(
        "tests/output/test_tuple_struct_schema_description.rs",
        common::codespace(&ts).into_stream()
    )]
    fn inner() {
        let schema = serde_json::to_value(schemars::schema_for!(import::Widget)).unwrap();
        assert_eq!(
            schema["description"],
            serde_json::json!("a widget"),
            "{schema:#}"
        );
    }
}

// Facade modules for the crate-path override test: generated code
// reaches json-serde and regress through these rather than the
// canonical paths.
pub mod json_helpers {
    pub use json_serde::*;
}
pub mod regex_engine {
    pub use regress::*;
}

// The constrained newtype is inserted raw because the macro has no
// NewtypeConstraints syntax.
#[test]
fn test_crate_path_overrides() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_crate_path(GeneratedCrate::JsonSerde, "super::json_helpers")
        .with_crate_path(GeneratedCrate::Regress, "super::regex_engine");

    let mut builder = typespace_builder!(settings, {
        // `opt` deserializes through json-serde's deserialize_some and
        // `gone` renders as its Absent type; both paths come from the
        // override.
        struct Thing {
            opt: Optional<String>,
            gone: Optional<!>,
        }
    });

    builder
        .insert("code string".to_string(), Type::String)
        .unwrap();
    builder
        .insert(
            "code".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("code string".to_string())
                    .name("Code")
                    .constraints(NewtypeConstraints::String {
                        min: None,
                        max: None,
                        patterns: vec!["^x".to_string()],
                    }),
            ),
        )
        .unwrap();

    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();

    #[check_and_include("tests/output/test_crate_path_overrides.rs", out)]
    fn inner() {
        use import::*;

        // A missing optional property deserializes; an explicit null is
        // rejected by the deserializer reached through the facade path.
        let thing: Thing = serde_json::from_str("{}").unwrap();
        assert_eq!(thing.opt, None);
        assert!(matches!(thing.gone, json_helpers::Absent));
        serde_json::from_str::<Thing>(r#"{"opt": null}"#).unwrap_err();

        // Pattern validation runs through the facade regress path.
        let _ = Code::try_from("xyz").unwrap();
        let _ = Code::try_from("yz").unwrap_err();
    }
}

// Deny lists reject values through a nested `not`/`enum` schema. Verify that
// nested JSON survives structural construction through a custom serde_json
// path, without runtime parsing.
#[test]
fn test_render_constrained_newtype_deny_list() {
    let settings = Settings::minimal()
        .with_required_trait(TypespaceTrait::JsonSchema)
        .with_crate_path(GeneratedCrate::SerdeJson, "super::json_values");
    let value = serde_json::json!({
        "a": [-7, u64::MAX, 1.5, "quote\"\n", true, false, null, {}, []]
    });
    let mut builder = TypespaceBuilder::new(settings);
    builder.insert("json".to_string(), Type::JsonValue).unwrap();
    builder
        .insert(
            "denied".to_string(),
            Type::NewtypeStruct(
                NewtypeStruct::new("json".to_string())
                    .name("DeniedJson")
                    .constraints(NewtypeConstraints::DenyList(vec![JsonValue(value.clone())])),
            ),
        )
        .unwrap();
    let ts = builder.finalize(no_cycles).unwrap();
    let out = common::codespace(&ts).into_stream();
    assert!(!out.to_string().contains("from_str"));

    #[check_and_include("tests/output/test_render_constrained_newtype_deny_list.rs", out)]
    fn inner() {
        let schema = schemars::schema_for!(import::DeniedJson);
        let not = schema.schema.subschemas.unwrap().not.unwrap().into_object();
        assert_eq!(not.enum_values, Some(vec![value]));
    }
}

// A unit-typed property is initialized with `Ok(())` in both the
// builder's Default impl and its From impl. Passing a unit value to
// `Ok(..)` through `Default::default()` or `value.nothing` trips
// clippy's unit_arg lint in every consumer. The property carries
// #[default] because only a property with a default has the builder's
// Default impl construct a value for it; a required one starts as Err.
#[test]
fn test_builder_unit_property() {
    let settings = Settings::minimal()
        .with_struct_builder(true)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize);

    let builder = typespace_builder!(settings, {
        struct Holder {
            #[default]
            nothing: (),
            name: String,
        }
    });

    let ts = builder.finalize(no_cycles).unwrap();
    let rendered = common::codespace(&ts).into_stream().to_string();

    // The rendered initializer of the unit field, up to the next comma.
    let initializers = rendered
        .match_indices("nothing : Ok (")
        .map(|(start, _)| {
            let rest = &rendered[start..];
            rest[..rest.find(',').unwrap_or(rest.len())]
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>();

    // One in the Default impl and one in the From impl.
    assert_eq!(initializers.len(), 2, "initializers: {initializers:#?}");
    for initializer in &initializers {
        assert_eq!(
            initializer, "nothing : Ok (())",
            "unit property should be Ok(()), all initializers: {initializers:#?}"
        );
    }
}
