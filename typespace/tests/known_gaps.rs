// Copyright 2026 Oxide Computer Company

//! Tests for defects typespace has not yet fixed.
//!
//! Every test here is `#[ignore]`d and asserts what SHOULD happen, so
//! it starts passing when the defect does. `cargo test -- --ignored`
//! runs the set. When one passes, move it to whichever file covers the
//! behavior and drop the attribute.

use typespace::{
    TypespaceTrait, no_cycles,
    settings::{ContainerType, Settings},
};
use typespace_test_macro::typespace_builder;

mod common;

// The desired phase must not grant a trait through a container whose
// blanket demand landed on a native that never promised it.
//
// The graph, roughly:
//
//     struct Holder { m: HashMap<::ext::NativeK, u32> }
//
// where NativeK declares Eq but leaves Hash UNKNOWN, the x-rust-type
// contour. HashMap demands Eq + Hash of its key. The requirement-side
// policy lets an unknown pass, deliberately, so finalization succeeds.
// The desired phase then reads that pass as possession and grants Eq to
// the map and to Holder. The derive it emits needs
// HashMap<NativeK, u32>: Eq, which needs NativeK: Hash, which nobody
// promised: if the real NativeK has no Hash, the output does not
// compile.
//
// TraitProvision's own doc says an unknown must never grant a
// desired trait. The fix is for the desired phase to read a
// container's blanket obligations, not just the trait it is asked
// about; it waits on the typify merge.
#[test]
#[ignore = "deferred until after the typify merge"]
fn desired_eq_not_granted_over_unknown_hash_key() {
    let settings = Settings::minimal()
        .with_map_type(ContainerType::hash_map())
        .with_desired_trait(TypespaceTrait::Eq);
    let builder = typespace_builder!(settings, {
        native ::ext::NativeK: Clone + Debug + Serialize + Deserialize + Eq + PartialEq + ..;

        struct Holder {
            m: Map<::ext::NativeK, u32>,
        }
    });

    let ts = builder.finalize(no_cycles).expect("an unknown passes");
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let derives = common::derives_of(&file, "Holder");

    assert!(
        !derives.iter().any(|name| name == "Eq"),
        "Eq was granted through a hash map whose key never promised \
         Hash: {derives:?}"
    );
}

// A requirement that reaches a generic native stops there when the
// native's declaration cannot answer for the trait, so a generated
// type sitting in its parameter is never asked for an impl it would
// have supplied.
//
// Required resolution reads an `Unknown` provision optimistically:
// `container_split` puts it in neither the conflict bucket nor the
// pass-through bucket, so the requirement is satisfied at the native
// and goes no further. For a parameterless native that is the whole
// story. For `::ext::Wrapper<Inner>`, where the truth is almost always
// `Wrapper<T>: Hash where T: Hash`, it means `Inner` never derives
// `Hash` and the emitted `HashSet<Wrapper<Inner>>` does not compile.
//
// Reading an unanswered trait as `IfParameters` rather than `Always`
// would push the requirement to `Inner`, refuse nothing, and cost
// nothing where the native has no parameters. Note ahl's estimate,
// 2026-09-12: a generic native with an unanswered trait is expected
// "very infrequently".
#[test]
#[ignore]
fn an_unknown_trait_on_a_generic_native_reaches_its_parameters() {
    let builder = typespace_builder!(
        Settings::minimal().with_set_type(ContainerType::hash_set()),
        {
            native ::ext::Wrapper<Inner>: Clone + ..;

            struct Inner {
                a: u32,
            }

            struct Holder {
                keys: Set<::ext::Wrapper<Inner>>,
            }
        }
    );

    let typespace = builder
        .finalize(no_cycles)
        .expect("an unknown provision satisfies a requirement");

    assert!(
        typespace
            .get_type(&"Inner".to_string())
            .has_impl(TypespaceTrait::Hash),
        "the set demands Hash of its element, so Inner has to derive it \
         for HashSet<Wrapper<Inner>> to compile"
    );
}

fn flatten_settings() -> Settings {
    Settings::minimal()
        .with_required_trait(TypespaceTrait::Debug)
        .with_required_trait(TypespaceTrait::PartialEq)
        .with_required_trait(TypespaceTrait::Serialize)
        .with_required_trait(TypespaceTrait::Deserialize)
        .with_desired_trait(TypespaceTrait::Default)
}

// A flattened property has no key of its own, so there is nothing for
// `null` to attach to: its type may not be an `Option`. Whether the inner
// keys may be missing is what `Optional` says. Today `flattens_as_object`
// looks through `Type::Option`, so this shape is accepted and the second
// `Option` is handed to `optional_nullable`.
#[test]
#[ignore = "finalize does not yet refuse an Option-typed flattened property"]
fn flattened_property_may_not_be_an_option() {
    let builder = typespace_builder!(flatten_settings(), {
        struct Inner {
            a: u32,
        }
        struct Outer {
            #[flatten]
            inner: Optional<Nullable<Inner>>,
        }
    });
    builder
        .finalize(no_cycles)
        .map(|_| ())
        .expect_err("a flattened property's type may not be an Option");
}

// An allow or deny list is a set of JSON documents, so membership is
// JSON equality: a wire value is on the list when it is one of the
// documents as written. The rendered check compares constructed values
// instead. `TryFrom<Inner>` builds each listed document into an `Inner`
// and tests whether the candidate equals one of them, and `Deserialize`
// reads an `Inner` first and then calls that `TryFrom`. Two documents
// that construct the same `Inner` are therefore the same to the
// rendered check. With
//
//     struct Inner { a: u32, b: u32 = 0 }
//     struct Listed(Inner) allowing [{"a": 1, "b": 0}]
//
// the generated code accepts the wire value `{"a": 1}`, which the list
// does not contain.
//
// Finalize already reads the list literally: `check_value` compares a
// default against the documents as written, so a default of `{"a": 1}`
// on `Listed` is refused even though the generated code would accept
// the same value at runtime. The rendered side has to become literal
// too: `TryFrom<Inner>` serializes the candidate with
// `serde_json::to_value` and compares documents, and `Deserialize`
// reads a `serde_json::Value`, checks it against the list, and only
// then converts it into an `Inner`. ahl, 2026-11-19: "we should treat
// the allow and deny list literally".
#[test]
#[ignore = "the rendered list check compares constructed values"]
fn list_membership_is_json_equality_in_rendered_code() {
    use typespace::error::Error;

    let settings = || Settings::minimal().with_required_trait(TypespaceTrait::Deserialize);

    // The impl block that starts with `header`, through its closing brace.
    fn impl_block<'a>(rendered: &'a str, header: &str) -> &'a str {
        let start = rendered
            .find(header)
            .unwrap_or_else(|| panic!("no `{header}` in:\n{rendered}"));
        let end = rendered[start..]
            .find("\n}\n")
            .map_or(rendered.len(), |n| start + n + 2);
        &rendered[start..end]
    }

    // Finalize reads the list literally.
    let err = typespace_builder!(settings(), {
        struct Inner {
            a: u32,
            #[default = 0]
            b: u32,
        }

        #[allow = [{ a: 1, b: 0 }]]
        struct Listed(Inner);

        struct Holder {
            #[default = { a: 1 }]
            value: Listed,
        }
    })
    .finalize(no_cycles)
    .err()
    .expect("a default the list does not contain");
    assert!(matches!(err, Error::InvalidDefault { .. }), "{err:?}");

    // The rendered impls do too.
    let ts = typespace_builder!(settings(), {
        struct Inner {
            a: u32,
            #[default = 0]
            b: u32,
        }

        #[allow = [{ a: 1, b: 0 }]]
        struct Listed(Inner);

        struct Holder {
            value: Listed,
        }
    })
    .finalize(no_cycles)
    .unwrap();
    let file = syn::parse2::<syn::File>(common::codespace(&ts).into_stream()).unwrap();
    let rendered = prettyplease::unparse(&file);

    let try_from = impl_block(&rendered, "impl ::std::convert::TryFrom<Inner> for Listed");
    assert!(
        try_from.contains("to_value"),
        "TryFrom compares constructed values, not documents:\n{try_from}"
    );
    let deserialize = impl_block(&rendered, "Deserialize<'de> for Listed");
    assert!(
        deserialize.contains("serde_json::Value"),
        "Deserialize reads an Inner before checking the list:\n{deserialize}"
    );
}

// schemars implements `JsonSchema` for `[T; N]` through N = 32, and for
// `[T; 0]` whatever `T` is, and for tuples through arity 16; serde's array
// impls stop at 32 as well. Trait resolution reads an array or a tuple as
// `IfParameters` at any length, so a struct with a `[u8; 33]` field is
// granted `JsonSchema` and the derive it emits does not compile. The
// provision should depend on the length.
#[test]
#[ignore = "trait resolution ignores array length and tuple arity"]
fn a_long_array_is_refused_json_schema() {
    let settings = Settings::minimal().with_required_trait(TypespaceTrait::JsonSchema);
    let builder = typespace_builder!(settings, {
        struct Long {
            data: [u8; 33],
        }
    });
    assert!(
        builder.finalize(no_cycles).is_err(),
        "schemars has no JsonSchema impl for a 33-element array"
    );
}

// A newtype's array constraint is written over the inner type's schema
// keyword by keyword. Over a fixed-length inner that can loosen the
// schema: `[u8; 4]` reports `maxItems: 4`, and `max_items = 8` replaces
// it, so the schema accepts five elements the deserializer refuses.
// Finalize should refuse a bound that disagrees with the inner's length,
// or the renderer should keep the tighter one.
#[test]
#[ignore = "an array constraint can loosen a fixed-length inner's schema"]
fn an_array_constraint_agrees_with_a_fixed_inner_length() {
    let settings = Settings::minimal().with_required_trait(TypespaceTrait::JsonSchema08);
    let builder = typespace_builder!(settings, {
        #[max_items = 8]
        struct Wide([u8; 4]);
    });
    assert!(
        builder.finalize(no_cycles).is_err(),
        "max_items 8 over [u8; 4] widens the schema past the type"
    );
}

// A hand-written `JsonSchema` impl writes `schema_name` and leaves
// `schema_id` to schemars's default, which returns the name; the derive
// writes a `schema_id` of `module_path!()::Name`. Two hand-written types
// with one name from two modules under one root schema therefore share
// one `$defs` entry, and the second's constraints are dropped without a
// report (reproduced against schemars 1.2: both `$ref`s reach the first
// definition). The impl should write a module-qualified `schema_id`.
#[test]
#[ignore = "hand-written JsonSchema impls write no schema_id"]
fn a_hand_written_json_schema_impl_writes_a_schema_id() {
    for trait_ in [TypespaceTrait::JsonSchema08, TypespaceTrait::JsonSchema] {
        let settings = Settings::minimal().with_required_trait(trait_);
        let builder = typespace_builder!(settings, {
            #[maximum = 10]
            struct Count(u32);
        });
        let ts = builder.finalize(no_cycles).unwrap();
        let rendered = common::codespace(&ts).into_stream().to_string();
        assert!(rendered.contains("fn schema_id"), "{trait_}: {rendered}");
    }
}
