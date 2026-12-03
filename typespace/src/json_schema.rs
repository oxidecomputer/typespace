// Copyright 2026 Oxide Computer Company

//! Hand-written `JsonSchema` impls.
//!
//! A constrained newtype or a tuple struct reports a schema that no derive
//! produces, so typespace writes the impl itself. The details of the impl
//! depend on the specific version of schemars being used. 0.8 returns a
//! structured form while 1.0 returns more raw JSON.
//!
//! An [`Attribute`] is something typespace knows about the type's values: a
//! length, a bound, the values allowed or excluded, the elements of a tuple.
//! It's not a JSON Schema keyword per se. The renderer picks the keyword and
//! the schemars type it is set through.

use proc_macro2::{Ident, TokenStream};
use quote::quote;

use crate::TypespaceTrait;
use crate::build::FloatConstraint;
use crate::output::Outputspace;
use crate::settings::{GeneratedCrate, Std};

/// Inputs for a hand-written `JsonSchema` impl.
pub(crate) struct JsonSchemaRepr<'a> {
    /// The type the impl is for.
    pub type_ident: &'a Ident,
    /// The name `schema_name` reports.
    pub name: &'a str,
    /// The schema the attributes apply to.
    pub base: Base<'a>,
    /// What the impl says about the type's values, in the order it says it.
    pub attributes: Vec<Attribute<'a>>,
}

/// How the reported schema relates to the inner type's.
pub(crate) enum Base<'a> {
    /// The inner type's schema with the attributes applied to it.
    Inner(&'a TokenStream),
    /// The inner type's schema and a schema of the attributes; a value
    /// satisfies both.
    InnerAnd(&'a TokenStream),
    /// A schema of the attributes alone.
    Fresh,
}

/// What an impl says about the type's values.
pub(crate) enum Attribute<'a> {
    /// The type's title, description, and default value, the last as the
    /// tokens that construct it.
    Metadata {
        title: Option<&'a str>,
        description: Option<&'a str>,
        default: Option<TokenStream>,
    },
    /// A tuple: the fixed elements' types in order, what follows them, and
    /// the bounds on the element count in all.
    Tuple {
        fields: &'a [TokenStream],
        rest: Option<TokenStream>,
        min: usize,
        max: Option<usize>,
    },
    /// Bounds on a string's length.
    StringLength {
        min: Option<usize>,
        max: Option<usize>,
    },
    /// Regular expressions a string matches, all of them.
    Patterns(&'a [String]),
    /// Bounds on an array's element count.
    ArrayLength {
        min: Option<usize>,
        max: Option<usize>,
    },
    /// Inclusive bounds on an integer and a value it divides evenly by.
    Integer {
        min: Option<i128>,
        max: Option<i128>,
        multiple_of: Option<u128>,
    },
    /// Bounds on a float and a value it divides evenly by.
    Float {
        min: Option<FloatConstraint>,
        max: Option<FloatConstraint>,
        multiple_of: Option<f64>,
    },
    /// The values the type takes, as the tokens that construct each.
    Allow(Vec<TokenStream>),
    /// The values the type excludes, as the tokens that construct each.
    Deny(Vec<TokenStream>),
    /// A JSON Schema the values satisfy, as the consumer supplied it.
    Fragment(&'a serde_json::Value),
}

/// An attribute as one schemars version states it.
enum Rendered {
    /// schemars 0.8: statements that edit `schema`, the inner type's
    /// `SchemaObject`.
    Edits(TokenStream),
    /// schemars 0.8: fields of a `SchemaObject` literal, after the
    /// statements that compute them.
    Fields {
        prelude: TokenStream,
        fields: TokenStream,
    },
    /// schemars 0.8: a schema of its own.
    Schema(TokenStream),
    /// schemars 1.x: the keywords the attribute sets, each with the tokens
    /// of its `serde_json::Value`, inserted into the schema's object.
    Inserts(Vec<(String, TokenStream)>),
}

/// The paths an impl writes for prelude items, per the [`Std`] setting.
struct StdPaths {
    /// `Option::Some`.
    some: TokenStream,
    /// `Box::new`.
    box_new: TokenStream,
    /// The call `Default::default()`.
    default_call: TokenStream,
    /// `String`.
    string: TokenStream,
}

impl StdPaths {
    fn new(std: &Std) -> Self {
        match std {
            Std::FullyQualified => Self {
                some: quote! { ::std::option::Option::Some },
                box_new: quote! { ::std::boxed::Box::new },
                default_call: quote! { ::std::default::Default::default() },
                string: quote! { ::std::string::String },
            },
            Std::Unqualified => Self {
                some: quote! { Some },
                box_new: quote! { Box::new },
                default_call: quote! { Default::default() },
                string: quote! { String },
            },
        }
    }
}

impl JsonSchemaRepr<'_> {
    /// One impl per `JsonSchema` trait in `traits`.
    pub(crate) fn render(self, traits: Vec<TypespaceTrait>, out: &mut Outputspace) -> TokenStream {
        let impls = traits.into_iter().map(|trait_| match trait_ {
            TypespaceTrait::JsonSchema08 => self.render_08(out),
            TypespaceTrait::JsonSchema => self.render_1(out),
            _ => unreachable!("{trait_} is not a JsonSchema trait"),
        });
        quote! {
            #( #impls )*
        }
    }

    /// The impl, for schemars 1.x.
    ///
    /// A 1.x `Schema` is a `serde_json::Value`, so every attribute is a set
    /// of keyword insertions into `schema`, and each [`Base`] decides which
    /// object `schema` is.
    fn render_1(&self, out: &mut Outputspace) -> TokenStream {
        let Self {
            type_ident,
            name,
            base,
            attributes,
        } = self;
        let schemars = out.crate_path(GeneratedCrate::Schemars);
        let inserts = attributes
            .iter()
            .flat_map(|attribute| match attribute.render_1(out) {
                Rendered::Inserts(inserts) => inserts,
                _ => unreachable!("a schemars 1.x attribute is a set of inserts"),
            })
            .map(|(keyword, value)| {
                quote! {
                    schema.insert(#keyword.to_string(), #value);
                }
            })
            .collect::<Vec<_>>();

        let body = match base {
            Base::Inner(inner_ident) => quote! {
                let mut schema =
                    <#inner_ident as #schemars::JsonSchema>
                        ::json_schema(g);
                #( #inserts )*
                schema
            },

            Base::InnerAnd(inner_ident) => {
                let serde_json = out.crate_path(GeneratedCrate::SerdeJson);
                quote! {
                    let inner = g.subschema_for::<#inner_ident>();
                    let constraint = {
                        let mut schema = #schemars::Schema::default();
                        #( #inserts )*
                        schema
                    };
                    let mut schema = #schemars::Schema::default();
                    schema.insert(
                        "allOf".to_string(),
                        #serde_json::Value::Array(
                            [inner.to_value(), constraint.to_value()]
                                .into_iter()
                                .collect(),
                        ),
                    );
                    schema
                }
            }

            Base::Fresh => quote! {
                let mut schema = #schemars::Schema::default();
                #( #inserts )*
                schema
            },
        };

        quote! {
            impl #schemars::JsonSchema for #type_ident {
                fn schema_name() -> ::std::borrow::Cow<'static, str> {
                    ::std::borrow::Cow::Borrowed(#name)
                }

                fn json_schema(
                    g: &mut #schemars::SchemaGenerator
                ) -> #schemars::Schema {
                    #body
                }
            }
        }
    }

    /// The impl, for schemars 0.8.
    fn render_08(&self, out: &mut Outputspace) -> TokenStream {
        let Self {
            type_ident,
            name,
            base,
            attributes,
        } = self;
        let schemars = out.crate_path(GeneratedCrate::Schemars08);
        let std_paths = StdPaths::new(&out.settings().std);
        let rendered = attributes
            .iter()
            .map(|attribute| attribute.render_08(&schemars, &std_paths, out))
            .collect::<Vec<_>>();
        let StdPaths {
            some,
            box_new,
            default_call,
            string,
        } = &std_paths;

        let body = match base {
            Base::Inner(inner_ident) => {
                let edits = rendered.iter().map(|rendered| match rendered {
                    Rendered::Edits(edits) => edits,
                    _ => unreachable!("an attribute applied to the inner type's schema edits it"),
                });
                quote! {
                    let mut schema =
                        <#inner_ident as #schemars::JsonSchema>
                            ::json_schema(g)
                            .into_object();
                    #( #edits )*
                    schema.into()
                }
            }

            Base::InnerAnd(inner_ident) => {
                let [Rendered::Schema(constraint)] = rendered.as_slice() else {
                    unreachable!(
                        "an attribute beside the inner type's schema is one schema of its own"
                    )
                };
                let all_of = some_vec(&std_paths, &[quote! { inner }, quote! { constraint }]);
                quote! {
                    let inner = g.subschema_for::<#inner_ident>();
                    let constraint = #constraint;
                    #schemars::schema::SchemaObject {
                        subschemas: #some(
                            #box_new(
                                #schemars::schema::SubschemaValidation {
                                    all_of: #all_of,
                                    ..#default_call
                                },
                            ),
                        ),
                        ..#default_call
                    }
                    .into()
                }
            }

            Base::Fresh => {
                let (preludes, fields) = rendered
                    .iter()
                    .map(|rendered| match rendered {
                        Rendered::Fields { prelude, fields } => (prelude, fields),
                        _ => unreachable!("an attribute in a schema of its own is a field of it"),
                    })
                    .unzip::<_, _, Vec<_>, Vec<_>>();
                quote! {
                    #( #preludes )*
                    #schemars::schema::SchemaObject {
                        #( #fields )*
                        ..#default_call
                    }
                    .into()
                }
            }
        };

        quote! {
            impl #schemars::JsonSchema for #type_ident {
                fn schema_name() -> #string {
                    #name.to_string()
                }

                fn json_schema(
                    g: &mut #schemars::r#gen::SchemaGenerator
                ) -> #schemars::schema::Schema {
                    #body
                }
            }
        }
    }
}

impl Attribute<'_> {
    /// The attribute as schemars 0.8 states it.
    fn render_08(
        &self,
        schemars: &TokenStream,
        std_paths: &StdPaths,
        out: &mut Outputspace,
    ) -> Rendered {
        let StdPaths {
            some,
            box_new,
            default_call,
            ..
        } = std_paths;
        match self {
            Attribute::Metadata {
                title,
                description,
                default,
            } => {
                let title = title.map(|title| {
                    quote! {
                        title: #some(#title.to_string()),
                    }
                });
                let description = description.map(|desc| {
                    quote! {
                        description: #some(#desc.to_string()),
                    }
                });
                let default = default.as_ref().map(|value| {
                    quote! {
                        default: #some(#value),
                    }
                });
                Rendered::Fields {
                    prelude: TokenStream::new(),
                    fields: quote! {
                        metadata: #some(#box_new(
                            #schemars::schema::Metadata {
                                #title
                                #description
                                #default
                                ..#default_call
                            }
                        )),
                    },
                }
            }

            Attribute::Tuple {
                fields,
                rest,
                min,
                max,
            } => {
                let additional_items = match rest {
                    None => TokenStream::new(),
                    Some(element_ident) => quote! {
                        additional_items: #some(#box_new(
                            g.subschema_for::<#element_ident>()
                        )),
                    },
                };
                let min_items = length_bound(Some(*min))
                    .map(|min| quote! { min_items: #some(#min), })
                    .unwrap_or_default();
                let max_items = length_bound(*max)
                    .map(|max| quote! { max_items: #some(#max), })
                    .unwrap_or_default();
                Rendered::Fields {
                    prelude: quote! {
                        let fields = [
                            #(
                                g.subschema_for::<#fields>(),
                            )*
                        ].into_iter().collect();
                    },
                    fields: quote! {
                        instance_type: #some(
                            #schemars::schema::SingleOrVec::Single(
                                #box_new(
                                    #schemars::schema::InstanceType::Array,
                                )
                            )
                        ),
                        array: #some(#box_new(
                            #schemars::schema::ArrayValidation {
                                items: #some(
                                    #schemars::schema::SingleOrVec::Vec(fields)
                                ),
                                #additional_items
                                #min_items
                                #max_items
                                ..#default_call
                            }
                        )),
                    },
                }
            }

            Attribute::StringLength { min, max } => {
                let min_length = length_bound(*min).map(|v| {
                    quote! {
                        schema.string().min_length = #some(#v);
                    }
                });
                let max_length = length_bound(*max).map(|v| {
                    quote! {
                        schema.string().max_length = #some(#v);
                    }
                });
                Rendered::Edits(quote! {
                    #min_length
                    #max_length
                })
            }

            Attribute::Patterns(patterns) => Rendered::Edits(match patterns {
                [] => TokenStream::new(),

                [solo] => {
                    // For a single pattern, we can simply set the
                    // pattern field.
                    quote! {
                        schema.string().pattern =
                            #some(#solo.to_string());
                    }
                }

                many => {
                    // With multiple patterns, we need to put each in a
                    // subschema within an allOf.
                    let pattern_subschema = many.iter().map(|p| {
                        quote! {
                            #schemars::schema::SchemaObject {
                                string: #some(
                                    #box_new(
                                        #schemars::schema::StringValidation {
                                            pattern: #some(
                                                #p.to_string()
                                            ),
                                            ..#default_call
                                        }
                                    )
                                ),
                                ..#default_call
                            }.into()
                        }
                    });
                    quote! {
                        schema.subschemas().all_of = #some(
                            [
                                #( #pattern_subschema, )*
                            ].into_iter().collect()
                        );
                    }
                }
            }),

            Attribute::ArrayLength { min, max } => Rendered::Edits(
                [(min, quote! { min_items }), (max, quote! { max_items })]
                    .into_iter()
                    .filter_map(|(bound, keyword)| {
                        let count = length_bound(*bound)?;
                        Some(quote! {
                            schema.array().#keyword =
                                #some(#count);
                        })
                    })
                    .collect(),
            ),

            // schemars 0.8 represents every numeric keyword as an `f64`, so an
            // integer bound past its 53 bit mantissa reports as the nearest
            // `f64`. Note that this can be a real problem for schemas that
            // want to save u64::MAX!
            Attribute::Integer {
                min,
                max,
                multiple_of,
            } => numeric_edits(
                std_paths,
                vec![
                    min.map(|value| (value as f64, quote! { minimum })),
                    max.map(|value| (value as f64, quote! { maximum })),
                    multiple_of.map(|value| (value as f64, quote! { multiple_of })),
                ],
            ),

            Attribute::Float {
                min,
                max,
                multiple_of,
            } => numeric_edits(
                std_paths,
                vec![
                    min.map(|bound| match bound {
                        FloatConstraint::Inclusive(value) => (value, quote! { minimum }),
                        FloatConstraint::Exclusive(value) => (value, quote! { exclusive_minimum }),
                    }),
                    max.map(|bound| match bound {
                        FloatConstraint::Inclusive(value) => (value, quote! { maximum }),
                        FloatConstraint::Exclusive(value) => (value, quote! { exclusive_maximum }),
                    }),
                    multiple_of.map(|value| (value, quote! { multiple_of })),
                ],
            ),

            Attribute::Allow(values) => {
                let enum_values = some_vec(std_paths, values);
                Rendered::Edits(quote! {
                    schema.enum_values = #enum_values;
                })
            }

            Attribute::Deny(values) => {
                let enum_values = some_vec(std_paths, values);
                Rendered::Edits(quote! {
                    let not = #schemars::schema::SchemaObject {
                        enum_values: #enum_values,
                        ..#default_call
                    };
                    schema.subschemas().not = #some(
                        #box_new(not.into())
                    );
                })
            }

            // The stored schema is read into schemars's typed fields.
            // Note that we've already validated compatibility with its
            // structures during trait resolution (see
            // `schemars_unrepresentable`).
            Attribute::Fragment(schema) => {
                let reported = match schema {
                    serde_json::Value::Object(map) => {
                        let mut map = map.clone();
                        // A `$schema` naming draft-07 is dropped, since the
                        // reported document declares its draft at the root.
                        map.remove("$schema");
                        serde_json::Value::Object(map)
                    }
                    other => serde_json::Value::clone(other),
                };
                // TODO 12/2/2026
                // This seems lousy--why not turn it into structures?
                let reported_string = serde_json::to_string(&reported).unwrap();
                let serde_json = out.crate_path(GeneratedCrate::SerdeJson);
                Rendered::Schema(quote! {
                    #serde_json::from_str::<
                        #schemars::schema::Schema>(
                            #reported_string
                        ).unwrap()
                })
            }
        }
    }
}

impl Attribute<'_> {
    /// The attribute as schemars 1.x states it: the keywords it sets, with
    /// their values constructed as `serde_json::Value`s.
    fn render_1(&self, out: &mut Outputspace) -> Rendered {
        let serde_json = out.settings().crate_paths.tokens(GeneratedCrate::SerdeJson);
        let value =
            |value: serde_json::Value| crate::value_tokens::value_tokens(&value, &serde_json);
        let keyword = |keyword: &str, tokens: TokenStream| (keyword.to_string(), tokens);
        let array = |items: &[TokenStream]| {
            quote! {
                #serde_json::Value::Array([
                    #( #items, )*
                ].into_iter().collect())
            }
        };

        let inserts = match self {
            Attribute::Metadata {
                title,
                description,
                default,
            } => [
                title.map(|title| keyword("title", value(title.into()))),
                description.map(|desc| keyword("description", value(desc.into()))),
                default.clone().map(|default| keyword("default", default)),
            ]
            .into_iter()
            .flatten()
            .collect(),

            // 2020-12 lists the fixed elements under `prefixItems` and
            // describes what follows them with `items`.
            Attribute::Tuple {
                fields,
                rest,
                min,
                max,
            } => {
                let fields = fields
                    .iter()
                    .map(|field| quote! { g.subschema_for::<#field>().to_value() })
                    .collect::<Vec<_>>();
                let items = rest.as_ref().map(|element_ident| {
                    keyword(
                        "items",
                        quote! { g.subschema_for::<#element_ident>().to_value() },
                    )
                });
                [
                    Some(keyword("type", value("array".into()))),
                    Some(keyword("prefixItems", array(&fields))),
                    items,
                    Some(keyword("minItems", value(count(*min)))),
                    max.map(|max| keyword("maxItems", value(count(max)))),
                ]
                .into_iter()
                .flatten()
                .collect()
            }

            Attribute::StringLength { min, max } => [
                min.map(|min| keyword("minLength", value(count(min)))),
                max.map(|max| keyword("maxLength", value(count(max)))),
            ]
            .into_iter()
            .flatten()
            .collect(),

            Attribute::Patterns(patterns) => match patterns {
                [] => Vec::new(),

                // As under 0.8, a single pattern is the `pattern` keyword.
                [solo] => vec![keyword("pattern", value(solo.as_str().into()))],

                // As under 0.8, each of several patterns is a subschema of
                // an `allOf`.
                many => {
                    let subschemas = many
                        .iter()
                        .map(|pattern| serde_json::json!({ "pattern": pattern }))
                        .collect::<Vec<_>>();
                    vec![keyword("allOf", value(subschemas.into()))]
                }
            },

            Attribute::ArrayLength { min, max } => [
                min.map(|min| keyword("minItems", value(count(min)))),
                max.map(|max| keyword("maxItems", value(count(max)))),
            ]
            .into_iter()
            .flatten()
            .collect(),

            // A bound that fits a `serde_json::Number` is reported exactly;
            // one past `u64::MAX` or below `i64::MIN` is reported as the
            // nearest `f64`, as it is under 0.8.
            Attribute::Integer {
                min,
                max,
                multiple_of,
            } => [
                min.map(|min| keyword("minimum", value(signed(min)))),
                max.map(|max| keyword("maximum", value(signed(max)))),
                multiple_of.map(|multiple_of| keyword("multipleOf", value(unsigned(multiple_of)))),
            ]
            .into_iter()
            .flatten()
            .collect(),

            Attribute::Float {
                min,
                max,
                multiple_of,
            } => [
                min.map(|bound| match bound {
                    FloatConstraint::Inclusive(min) => keyword("minimum", value(min.into())),
                    FloatConstraint::Exclusive(min) => {
                        keyword("exclusiveMinimum", value(min.into()))
                    }
                }),
                max.map(|bound| match bound {
                    FloatConstraint::Inclusive(max) => keyword("maximum", value(max.into())),
                    FloatConstraint::Exclusive(max) => {
                        keyword("exclusiveMaximum", value(max.into()))
                    }
                }),
                multiple_of.map(|multiple_of| keyword("multipleOf", value(multiple_of.into()))),
            ]
            .into_iter()
            .flatten()
            .collect(),

            Attribute::Allow(values) => vec![keyword("enum", array(values))],

            Attribute::Deny(values) => {
                let enum_values = array(values);
                vec![keyword(
                    "not",
                    quote! {
                        #serde_json::Value::Object(
                            #serde_json::Map::from_iter([
                                ("enum".to_string(), #enum_values)
                            ])
                        )
                    },
                )]
            }

            // The stored schema is reported keyword by keyword, as supplied.
            // No keyword is checked against the 2020-12 vocabulary.
            Attribute::Fragment(schema) => match schema {
                serde_json::Value::Object(map) => map
                    .iter()
                    // A `$schema` naming draft-07 is dropped, since the
                    // reported document declares its draft at the root.
                    .filter(|(key, _)| *key != "$schema")
                    .map(|(key, keyword_value)| keyword(key, value(keyword_value.clone())))
                    .collect(),
                // `true` is the empty object; `false` is the schema nothing
                // satisfies.
                serde_json::Value::Bool(true) => Vec::new(),
                serde_json::Value::Bool(false) => {
                    vec![keyword("not", value(serde_json::json!({})))]
                }
                _ => unreachable!("check_constraints compiled the schema, an object or a boolean"),
            },
        };
        if !inserts.is_empty() {
            out.crate_path(GeneratedCrate::SerdeJson);
        }
        Rendered::Inserts(inserts)
    }
}

/// A length or item count as schemars 1.x reports it.
fn count(count: usize) -> serde_json::Value {
    (count as u64).into()
}

/// A signed integer bound as schemars 1.x reports it.
fn signed(bound: i128) -> serde_json::Value {
    serde_json::Number::from_i128(bound)
        .map(serde_json::Value::Number)
        .unwrap_or_else(|| (bound as f64).into())
}

/// An unsigned integer bound as schemars 1.x reports it.
fn unsigned(bound: u128) -> serde_json::Value {
    serde_json::Number::from_u128(bound)
        .map(serde_json::Value::Number)
        .unwrap_or_else(|| (bound as f64).into())
}

/// A length or item count as schemars 0.8 reports it: a `u32`, so a bound
/// past `u32::MAX` has no reported form and is omitted.
fn length_bound(bound: Option<usize>) -> Option<u32> {
    u32::try_from(bound?).ok()
}

/// The keyword assignments an integer or float constraint reports in its
/// `JsonSchema` impl, one per bound it states.
fn numeric_edits(std_paths: &StdPaths, bounds: Vec<Option<(f64, TokenStream)>>) -> Rendered {
    let some = &std_paths.some;
    Rendered::Edits(
        bounds
            .into_iter()
            .flatten()
            .map(|(value, keyword)| {
                quote! {
                    schema.number().#keyword =
                        #some(#value);
                }
            })
            .collect(),
    )
}

/// `Some` of a `Vec` of the listed items.
fn some_vec(std_paths: &StdPaths, items: &[TokenStream]) -> TokenStream {
    let some = &std_paths.some;
    quote! {
        #some([
            #( #items, )*
        ].into_iter().collect())
    }
}
