// Copyright 2026 Oxide Computer Company

//! Render with `TypespaceTrait::JsonSchema`, compile the output against
//! schemars 1.x, and assert the schemas it produces.

// This test binary's `schemars` is 0.8, which the other tests build
// against, and a crate has one extern prelude, so the 1.x crate is the
// renamed dependency `schemars1` and the output is rendered under that
// crate path. The snapshots therefore show what a consumer that names
// schemars 1.x `schemars1` gets: `::schemars1::` paths and a
// `#[schemars(crate = "::schemars1")]` attribute on every derive. The
// default `::schemars` form is pinned by trait_request's canonical_path
// assertions.

use typespace::error::{Error, OffenderReason};
use typespace::settings::{GeneratedCrate, Settings};
use typespace::{TypespaceTrait, no_cycles};
use typespace_test_macro::{check_and_include, typespace_builder};

/// `Serialize`, `Deserialize`, and the schemars 1.x `JsonSchema` required.
fn settings() -> Settings {
    Settings::minimal()
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_required_trait(TypespaceTrait::JsonSchema)
        .with_crate_path(GeneratedCrate::Schemars, "::schemars1")
}

/// The schema schemars 1.x reports for a type, as a JSON value.
macro_rules! schema_of {
    ($ty:ty) => {
        serde_json::to_value(schemars1::schema_for!($ty)).unwrap()
    };
}

// The derive is the same under both schemars versions; this pins that
// derived output compiles against 1.x and produces a usable schema.
#[test]
fn derived() {
    let builder = typespace_builder!(settings(), {
        struct Widget {
            count: u32,
            label: String,
        }

        enum Coin {
            Heads,
            Tails,
        }
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include("tests/output/schemars1_derived.rs", ts.to_codespace().into_stream())]
    fn inner() {
        let schema = schema_of!(import::Widget);
        assert!(schema["properties"]["count"].is_object());
        assert!(schema["properties"]["label"].is_object());

        let schema = schema_of!(import::Coin);
        assert_eq!(schema["enum"], serde_json::json!(["Heads", "Tails"]));
    }
}

// A tuple struct reports a schema of its own: 2020-12 `prefixItems` for
// the fixed elements, `items` for the rest, and the element count bounds.
#[test]
fn tuple_structs() {
    let builder = typespace_builder!(settings(), {
        /// A pair with an attached default value.
        #[default = [7, "x"]]
        struct FixedTuple(u32, String);

        struct OpenTuple(u32, #[flatten] Vec<u32>);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/schemars1_tuple_structs.rs",
        ts.to_codespace().into_stream()
    )]
    fn inner() {
        let schema = schema_of!(import::FixedTuple);
        assert_eq!(schema["type"], serde_json::json!("array"));
        assert_eq!(schema["prefixItems"].as_array().unwrap().len(), 2);
        assert!(schema.get("items").is_none());
        assert_eq!(schema["minItems"], serde_json::json!(2));
        assert_eq!(schema["maxItems"], serde_json::json!(2));
        assert_eq!(schema["default"], serde_json::json!([7, "x"]));
        assert_eq!(
            schema["description"],
            serde_json::json!("A pair with an attached default value.")
        );

        let schema = schema_of!(import::OpenTuple);
        assert_eq!(schema["type"], serde_json::json!("array"));
        assert_eq!(schema["prefixItems"].as_array().unwrap().len(), 1);
        assert_eq!(schema["items"]["type"], serde_json::json!("integer"));
        assert_eq!(schema["minItems"], serde_json::json!(1));
        assert!(schema.get("maxItems").is_none());

        // The impls behave, not just parse: the default round-trips.
        let value: import::FixedTuple = serde_json::from_str("[7, \"x\"]").unwrap();
        assert_eq!(
            serde_json::to_value(&value).unwrap(),
            serde_json::json!([7, "x"])
        );
    }
}

// A string newtype applies `minLength` and `maxLength`, a lone `pattern`,
// or an `allOf` of one `pattern` subschema each to the inner schema.
#[test]
fn string_constraints() {
    let builder = typespace_builder!(settings(), {
        #[min_length = 2, max_length = 5]
        struct Bounded(String);

        #[pattern = "^a"]
        struct OnePattern(String);

        #[pattern = "^a", pattern = "z$"]
        struct TwoPatterns(String);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/schemars1_string_constraints.rs",
        ts.to_codespace().into_stream()
    )]
    fn inner() {
        let schema = schema_of!(import::Bounded);
        assert_eq!(schema["type"], serde_json::json!("string"));
        assert_eq!(schema["minLength"], serde_json::json!(2));
        assert_eq!(schema["maxLength"], serde_json::json!(5));
        assert!(schema.get("pattern").is_none());

        let schema = schema_of!(import::OnePattern);
        assert_eq!(schema["pattern"], serde_json::json!("^a"));
        assert!(schema.get("allOf").is_none());

        let schema = schema_of!(import::TwoPatterns);
        assert!(schema.get("pattern").is_none());
        assert_eq!(
            schema["allOf"],
            serde_json::json!([{ "pattern": "^a" }, { "pattern": "z$" }])
        );

        // The constraint itself still holds at runtime.
        assert!(import::Bounded::try_from("abc").is_ok());
        assert!(import::Bounded::try_from("a").is_err());
        assert!(import::TwoPatterns::try_from("abz").is_ok());
        assert!(import::TwoPatterns::try_from("abc").is_err());
    }
}

// An array newtype applies `minItems` and `maxItems` to the inner schema.
#[test]
fn array_constraints() {
    let builder = typespace_builder!(settings(), {
        #[min_items = 1, max_items = 3]
        struct Tags(Vec<String>);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/schemars1_array_constraints.rs",
        ts.to_codespace().into_stream()
    )]
    fn inner() {
        let schema = schema_of!(import::Tags);
        assert_eq!(schema["type"], serde_json::json!("array"));
        assert_eq!(schema["minItems"], serde_json::json!(1));
        assert_eq!(schema["maxItems"], serde_json::json!(3));
        assert_eq!(schema["items"]["type"], serde_json::json!("string"));
    }
}

// An integer newtype applies `minimum`, `maximum`, and `multipleOf` to the
// inner schema, as exact integers.
#[test]
fn integer_constraints() {
    let builder = typespace_builder!(settings(), {
        #[minimum = 5, maximum = 100, multiple_of = 5]
        struct Count(u32);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/schemars1_integer_constraints.rs",
        ts.to_codespace().into_stream()
    )]
    fn inner() {
        let schema = schema_of!(import::Count);
        assert_eq!(schema["type"], serde_json::json!("integer"));
        assert_eq!(schema["minimum"], serde_json::json!(5));
        assert_eq!(schema["maximum"], serde_json::json!(100));
        assert_eq!(schema["multipleOf"], serde_json::json!(5));
        assert!(schema["minimum"].is_u64());
    }
}

// A float newtype applies its bounds to the inner schema; an exclusive
// bound is the `exclusiveMinimum` or `exclusiveMaximum` number.
#[test]
fn float_constraints() {
    let builder = typespace_builder!(settings(), {
        #[exclusive_minimum = 0.0, exclusive_maximum = 1.0]
        struct Open(f64);

        #[minimum = -1.0, maximum = 1.0, multiple_of = 0.5]
        struct Closed(f64);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/schemars1_float_constraints.rs",
        ts.to_codespace().into_stream()
    )]
    fn inner() {
        let schema = schema_of!(import::Open);
        assert_eq!(schema["type"], serde_json::json!("number"));
        assert_eq!(schema["exclusiveMinimum"], serde_json::json!(0.0));
        assert_eq!(schema["exclusiveMaximum"], serde_json::json!(1.0));
        assert!(schema.get("minimum").is_none());

        let schema = schema_of!(import::Closed);
        assert_eq!(schema["minimum"], serde_json::json!(-1.0));
        assert_eq!(schema["maximum"], serde_json::json!(1.0));
        assert_eq!(schema["multipleOf"], serde_json::json!(0.5));
    }
}

// An allow list is the inner schema with `enum`; a deny list is the inner
// schema with `not.enum`.
#[test]
fn value_lists() {
    let builder = typespace_builder!(settings(), {
        #[allow = ["tomax", "xamot"]]
        struct Allowed(String);

        #[deny = ["zartan"]]
        struct Denied(String);
    });
    let ts = builder.finalize(no_cycles).unwrap();

    #[check_and_include(
        "tests/output/schemars1_value_lists.rs",
        ts.to_codespace().into_stream()
    )]
    fn inner() {
        let schema = schema_of!(import::Allowed);
        assert_eq!(schema["type"], serde_json::json!("string"));
        assert_eq!(schema["enum"], serde_json::json!(["tomax", "xamot"]));

        let schema = schema_of!(import::Denied);
        assert_eq!(schema["type"], serde_json::json!("string"));
        assert_eq!(schema["not"]["enum"], serde_json::json!(["zartan"]));

        // The constraint itself still holds at runtime.
        assert!(import::Allowed::try_from("tomax".to_string()).is_ok());
        assert!(import::Allowed::try_from("zartan".to_string()).is_err());
        assert!(import::Denied::try_from("zartan".to_string()).is_err());
    }
}

// A newtype constrained by a JSON schema cannot ask for the 1.x trait: the
// constraint is written in draft-07 and the impl would report a 2020-12
// document. Finalize refuses the pairing rather than report it wrong.
#[test]
fn json_schema_constraint_is_refused() {
    let builder = typespace_builder!(settings(), {
        struct Coords {
            x: i64,
            y: i64,
        }

        #[schema = {
            "$schema": "http://json-schema.org/draft-07/schema#",
            "type": "object",
            properties: {
                x: { "type": "integer", multipleOf: 2 },
                y: { "type": "integer" },
            },
            required: ["x", "y"],
        }]
        struct EvenCoords(Coords);
    });
    let Err(Error::TraitConflicts { conflicts }) = builder.finalize(no_cycles) else {
        panic!("expected finalize to refuse the 1.x trait on a schema constraint");
    };
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].offender, "EvenCoords");
    assert_eq!(conflicts[0].required, TypespaceTrait::JsonSchema);
    assert!(matches!(
        conflicts[0].reason,
        OffenderReason::SchemaConstraintUnderSchemars1
    ));
}
