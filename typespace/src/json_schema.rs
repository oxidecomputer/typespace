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

use crate::build::FloatConstraint;
use crate::output::Outputspace;
use crate::settings::{GeneratedCrate, Std};

/// A hand-written `JsonSchema` impl.
pub(crate) struct JsonSchemaImpl<'a> {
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
        rest: Option<RestElements>,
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

/// The elements of a tuple past its fixed ones.
pub(crate) enum RestElements {
    /// Elements of this type.
    Of(TokenStream),
    /// Elements of a type the schema cannot name.
    Unconstrained,
}

/// An attribute written for schemars 0.8.
enum Rendered {
    /// Statements that edit `schema`, the inner type's `SchemaObject`.
    Edits(TokenStream),
    /// Fields of a `SchemaObject` literal, after the statements that compute
    /// them.
    Fields {
        prelude: TokenStream,
        fields: TokenStream,
    },
    /// A schema of its own.
    Schema(TokenStream),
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
    /// The `vec!` macro.
    vec: TokenStream,
}

impl StdPaths {
    fn new(std: &Std) -> Self {
        match std {
            Std::FullyQualified => Self {
                some: quote! { ::std::option::Option::Some },
                box_new: quote! { ::std::boxed::Box::new },
                default_call: quote! { ::std::default::Default::default() },
                string: quote! { ::std::string::String },
                vec: quote! { ::std::vec! },
            },
            Std::Unqualified => Self {
                some: quote! { Some },
                box_new: quote! { Box::new },
                default_call: quote! { Default::default() },
                string: quote! { String },
                vec: quote! { vec! },
            },
        }
    }
}

impl JsonSchemaImpl<'_> {
    /// The impl, for schemars 0.8.
    pub(crate) fn render(self, out: &mut Outputspace) -> TokenStream {
        let Self {
            type_ident,
            name,
            base,
            attributes,
        } = self;
        let schemars = out.crate_path(GeneratedCrate::Schemars);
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
            vec,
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
                quote! {
                    let inner = g.subschema_for::<#inner_ident>();
                    let constraint = #constraint;
                    #schemars::schema::Schema::Object(
                        #schemars::schema::SchemaObject {
                            subschemas: #some(
                                #box_new(
                                    #schemars::schema::SubschemaValidation {
                                        all_of: #some(
                                            #vec[
                                                inner,
                                                constraint,
                                            ],
                                        ),
                                        ..#default_call
                                    },
                                ),
                            ),
                            ..#default_call
                        },
                    )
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
                    Some(RestElements::Of(element_ident)) => quote! {
                        additional_items: #some(#box_new(
                            g.subschema_for::<#element_ident>()
                        )),
                    },
                    Some(RestElements::Unconstrained) => quote! {
                        additional_items: #some(#box_new(
                            #schemars::schema::Schema::Bool(true)
                        )),
                    },
                };
                let min = *min as u32;
                let min_items = quote! { min_items: #some(#min), };
                let max_items = max
                    .map(|max| {
                        let max = max as u32;
                        quote! { max_items: #some(#max), }
                    })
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
                                #max_items
                                #min_items
                                ..#default_call
                            }
                        )),
                    },
                }
            }

            Attribute::StringLength { min, max } => {
                let min_length = min.map(|v| {
                    let v = v as u32;
                    quote! {
                        schema.string().min_length = #some(#v);
                    }
                });
                let max_length = max.map(|v| {
                    let v = v as u32;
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

            // schemars 0.8 represents an item count as a `u32`, so a bound
            // past that has no reported form.
            Attribute::ArrayLength { min, max } => Rendered::Edits(
                [(min, quote! { min_items }), (max, quote! { max_items })]
                    .into_iter()
                    .filter_map(|(bound, keyword)| {
                        let count = u32::try_from((*bound)?).ok()?;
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

            Attribute::Allow(value_tokens) => {
                let enum_values = enum_values(std_paths, value_tokens);
                Rendered::Edits(quote! {
                    schema.enum_values = #enum_values;
                })
            }

            Attribute::Deny(value_tokens) => {
                let enum_values = enum_values(std_paths, value_tokens);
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

// TODO 12/2/2026
// Isn't this a more generic concept? Maybe just the allOf for InnerAnd
/// The `enum_values` field of a `SchemaObject`, set to the listed values.
fn enum_values(std_paths: &StdPaths, value_tokens: &[TokenStream]) -> TokenStream {
    let some = &std_paths.some;
    quote! {
        #some([
            #( #value_tokens, )*
        ].into_iter().collect())
    }
}
