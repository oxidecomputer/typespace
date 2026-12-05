# Changelog

## Next

* `JsonSchema` is refused for a tuple struct whose rest elements it cannot
  describe, rather than emitted with `additionalItems: true`
* `Settings` loses `serde::Deserialize`
* `Default` is no longer claimed for `::std::num::NonZero*` integers (because
  they don't implement it)
* A string length or item count bound past `u32::MAX`, which schemars 0.8
  cannot represent, is omitted from the `JsonSchema` impl rather than
  truncated
* `TypespaceTrait::JsonSchema` is now `TypespaceTrait::JsonSchema08`, naming
  schemars 0.8's `JsonSchema` trait, and `GeneratedCrate::Schemars` is now
  `GeneratedCrate::Schemars08`. This breaks typespace's API: the variants and
  the `TraitSpec` string (`JsonSchema`, now `JsonSchema08`) change. A derive
  written as `schemars::JsonSchema` is still recognized, and generated output
  is unchanged.
* `TypespaceTraitSet::json_schema` lists the `JsonSchema` traits in a set and
  `remove_json_schema` removes and returns them. A bare `JsonSchema` is a
  modeled trait, not a foreign derive.
* `TypespaceTrait::JsonSchema` is schemars 1.x's `JsonSchema` trait. A type
  that requests it derives `JsonSchema` from a schemars 1.x crate, and a
  constrained newtype or tuple struct gets a hand-written 1.x impl, written in
  draft 2020-12 (a tuple's fixed elements are `prefixItems` and its rest is
  `items`). Note the name flip from the rename above: the `TraitSpec` string
  `JsonSchema` means schemars 1.x and `JsonSchema08` means schemars 0.8. The
  path `::schemars::JsonSchema` is read as `JsonSchema` too; a consumer that
  targets schemars 0.8 translates the request to `JsonSchema08` itself.
* A newtype with a JSON schema constraint cannot request `JsonSchema`
  (schemars 1.x): the constraint is written in draft-07 and the 1.x impl
  reports a 2020-12 document, which typespace does not translate between.
  Finalize refuses the pairing; `JsonSchema08` works as before.
* `GeneratedCrate::Schemars` is the schemars 1.x crate. Its canonical path is
  `::schemars`, as `Schemars08`'s is, so
  a typespace that requests both `JsonSchema` traits overrides at least one.
* Requesting both `JsonSchema` and `JsonSchema08` on one typespace fails
  `finalize`: `Error::JsonSchemaPathsCoincide` when both render schemars under
  one path, and otherwise `Error::BothJsonSchemaTraits`, since a type carries
  one `#[schemars(crate = "..")]` attribute and the 0.8 derive has no
  `schemars08` helper attribute of its own. The second refusal goes when it
  does.
* A JSON schema constraint reported under `JsonSchema` (1.x) is embedded as
  supplied; no keyword is checked against the 2020-12 vocabulary. The
  `JsonSchema08` check is unchanged.
* A type that derives from an overridden `serde` or schemars crate path
  carries the derive's `#[serde(crate = "..")]` or `#[schemars(crate = "..")]`
  attribute, so the derive's expansion compiles against the configured path.
  Output under the canonical paths is unchanged.

## [0.1.4] - 2026-11-23

* Lower the MSRV to 1.88: the newest compiler the crate itself needs (for
  `let` chains), and what its `regress` dependency needs.
* `TypespaceTrait::from_path` compares parsed paths, so a derive written with
  spaced separators (`schemars :: JsonSchema`) is recognized as the trait.
* An `Optional` whose type is a container (`Vec`, `Set`, `Map`) or the
  unit type (`()`) have settings (`optional_container` and `optional_unit`--to
  join `optional_nullable` for `Optional` `Option` types) that govern whether
  they are rendered as raw types with `#[serde(default)]` or with an `Option`
  wrapper.
* `Optional` more formally allows for absent to be distinguished from the
  default value for the type depending on settings; `Default` or `DefaultValue`
  for a struct field expressly means that the default value is equivalent to
  the absence of the field.
* A flattened property renders as its type, or as a plain `Option` of that type
  when `Optional`, with `flatten` as its only serde attribute; the settings
  for absent keyed fields do not apply.
* A flattened property in the `Default` or `DefaultValue` state is refused at
  finalize (`Error::FlattenWithDefault`): serde never finds a flattened
  property missing, so a default would never apply.
* A generated `Default` impl requires `Default` of every field it assigns
  `Default::default()`, which includes an `Optional` container or unit left
  unwrapped by `optional_container` or `optional_unit`. A `vec_type`, `set_type`,
  or `map_type` declared without `Default` now refuses `Default` on such a struct
  rather than deriving an impl that does not compile.
* A `Default`-state property of type `JsonValue` renders with `#[serde(default)]`
  (an absent key reads as `null`) instead of panicking.
* A default value for a constrained newtype, whether the type's own or a
  property's, is checked against the constraints at `finalize`, as the
  rendered `TryFrom` would check it.

## [0.1.3] - 2026-11-18

* String-constrained newtypes gets hand-written `JsonSchema` impls
* An allow-list or deny-list newtype whose inner type implements `FromStr`
  implements it too; `Display` forwards to the inner type.
* `#[serde(default)]` properties and property default values put their
  `Default` and `Deserialize` requirements on other types only when the owning
  type itself deserializes. A type nothing deserializes no longer fails
  `finalize` over them
* `Box<T>` implements `Display` when `T` does, so a newtype that contains a
  `Box` can satisfy that requirement.
* Default values and allow/deny list values are constructed directly rather
  than deserialized at runtime.
* An `i128` default value accepts anything up to `u64::MAX`.
* Generated code for a struct fields of type `()` no longer trip
  `clippy::unit_arg`

## [0.1.2] - 2026-11-16

* The default set container is a plain `Vec` with no element obligation. A
  set whose elements cannot be compared no longer fails at `finalize` unless
  the settings name a real set container such as `BTreeSet` or `HashSet`
* A tuple struct's schema describes its rest's elements as `additionalItems`
  for a `Vec`, `Set`, fixed array, or one-type tuple or tuple struct rest,
  through any alias, newtype, or `Box`; elements it cannot describe are left
  unconstrained
* A tuple struct whose rest is not a sequence of one element type is rejected
  at `finalize` (`Error::InvalidRest`)

## [0.1.1] - 2026-11-15

* Fixes `TryFrom<&str>` for a string-constrained newtype over a string-like native type
* A string constraint's patterns are compiled with the ECMA-262 `u` flag, as
  JSON Schema specifies, so `\p{..}` and `\u{..}` escapes work; a pattern with
  an identity escape the `u` flag forbids now fails in the consumer's build
* A string-constrained newtype whose inner type is neither `String` nor
  `FromStr` is rejected at `finalize` rather than in the consumer's build
* Schemas for tuple structs with a direct standard `Vec` remainder now describe
  each trailing element instead of the vector container. This changes schema
  validation without changing the generated Rust representation or Serde behavior.

## [0.1.0] - 2026-11-07

* Initial stable release
* `Type::details()` identifies a `Never` as `::json_serde::Never` rather than
  `::json_serde::Absent`
* codespace to 0.1 and json-serde to 1.0

## [0.0.1-alpha.4] - 2026-10-14

* Under `typify_compat`, a comparison trait the consumer required explicitly, or
  specified in a type's extra derives, is derived retained; only the derives
  that typify chose on its own are excluded (#26)

## [0.0.1-alpha.3] - 2026-10-04

* Adds `NewtypeConstraints` for `Array`, `Integer`, and `Number` (#19)
* A newtype's constraints are checked against the type it wraps at
  finalization, reported as `Error::InvalidConstraints` (#19)
* Allow a foreign derive to be a bare (unscoped) name (#18)
* The codespace from `Typespace::to_codespace` tracks the crates its code
  depends on (`Codespace::dependencies`), including those a consumer records
  for its native types with `TypespaceBuilder::add_dependency` (#22)
* Re-export `codespace` (#22)

## [0.0.1-alpha.2] - 2026-09-28

* `Settings::with_derive` takes a `ForeignTrait`; a derive that names a
  trait typespace models is a required trait, not a derive. Consumers with a
  trait name in hand use `TraitSpec::parse` and
  `Settings::with_extra_required_trait`, which routes either way. A foreign
  derive must carry its crate path and may declare the traits it requires (#16)
* `Settings::with_crate_path` overrides the path by which generated code refers
  to a particular crate (#12)
* `Settings` derives `Clone` (#11)
* `NewtypeConstraints::JsonSchema` renders: values are validated
  against the schema at construction and deserialization, and a `JsonSchema`
  impl reports the constraint through schemars's typed fields, so the trait is
  refused for a schema schemars cannot hold. A schema that names no draft is
  validated as draft-07 (#14)
* A flattened property's type must be one serde can flatten (a struct, an enum,
  or a map); finalization rejects the rest, on a struct or a struct-style enum
  variant (#13)
* Allow and deny list values are checked against the inner type at
  finalization (#9)
* Integer and float default values are checked against the type's range (#8)
* `make_box_id` is called at most once for any id during finalization (#10)
* A tuple struct's description no longer leaks its doc attribute into the
  reported schema (#7)

## [0.0.1-alpha.1] - 2026-09-19

* Initial release

[0.1.4]: https://github.com/oxidecomputer/typespace/releases/v0.1.4
[0.1.3]: https://github.com/oxidecomputer/typespace/releases/v0.1.3
[0.1.2]: https://github.com/oxidecomputer/typespace/releases/v0.1.2
[0.1.1]: https://github.com/oxidecomputer/typespace/releases/v0.1.1
[0.1.0]: https://github.com/oxidecomputer/typespace/releases/v0.1.0
[0.0.1-alpha.4]: https://github.com/oxidecomputer/typespace/releases/v0.0.1-alpha.4
[0.0.1-alpha.3]: https://github.com/oxidecomputer/typespace/releases/v0.0.1-alpha.3
[0.0.1-alpha.2]: https://github.com/oxidecomputer/typespace/releases/v0.0.1-alpha.2
[0.0.1-alpha.1]: https://github.com/oxidecomputer/typespace/releases/v0.0.1-alpha.1
