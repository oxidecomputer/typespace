// Copyright 2026 Oxide Computer Company

//! Helpers for reading generated code back as syntax.
//!
//! A test that cares what typespace emitted asks these rather than
//! matching on rendered characters, which change with formatting.

// Each integration test binary compiles this module on its own, so a
// helper only some of them use looks dead to the rest.
#![allow(dead_code)]

use quote::ToTokens;

/// The names a type's `derive` attributes carry.
pub fn derives_of(file: &syn::File, type_name: &str) -> Vec<String> {
    attrs_of(file, type_name)
        .iter()
        .filter(|attr| attr.path().is_ident("derive"))
        .flat_map(|attr| {
            attr.parse_args_with(
                syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
            )
            .unwrap()
        })
        .map(|path| path.segments.last().unwrap().ident.to_string())
        .collect()
}

/// The attributes on a named type.
pub fn attrs_of<'a>(file: &'a syn::File, type_name: &str) -> &'a [syn::Attribute] {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) if item.ident == type_name => Some(&item.attrs),
            syn::Item::Enum(item) if item.ident == type_name => Some(&item.attrs),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{type_name} is rendered"))
}

/// The names of traits that a type implements.
pub fn impls_of(file: &syn::File, type_name: &str) -> Vec<String> {
    file.items
        .iter()
        .filter_map(|item| {
            let syn::Item::Impl(syn::ItemImpl {
                trait_: Some((trait_, _)),
                self_ty,
                ..
            }) = item
            else {
                return None;
            };

            if self_ty.as_ref().to_token_stream().to_string() != type_name {
                return None;
            }

            let syn::PathSegment { ident, arguments } = trait_
                .segments
                .last()
                .expect("gotta be at least one segment to name a path");

            let mut out = ident.to_string();
            match arguments {
                syn::PathArguments::None => {}
                syn::PathArguments::AngleBracketed(syn::AngleBracketedGenericArguments {
                    args,
                    ..
                }) => {
                    out.push('<');
                    let args_str = args
                        .iter()
                        .filter_map(|arg| {
                            let syn::GenericArgument::Type(syn::Type::Path(syn::TypePath {
                                path: syn::Path { segments, .. },
                                ..
                            })) = arg
                            else {
                                return None;
                            };

                            Some(segments.last().unwrap().ident.to_string())
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    out.push_str(&args_str);
                    out.push('>');
                }
                syn::PathArguments::Parenthesized(_) => todo!(),
            }

            Some(out)
        })
        .collect()
}

/// Whether the file carries `impl <trait_name> for <type_name>`.
pub fn has_impl(file: &syn::File, trait_name: &str, type_name: &str) -> bool {
    file.items.iter().any(|item| match item {
        syn::Item::Impl(item) => {
            let Some((path, _for)) = &item.trait_ else {
                return false;
            };
            let names_trait = path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == trait_name);
            let syn::Type::Path(self_ty) = item.self_ty.as_ref() else {
                return false;
            };
            let names_type = self_ty
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == type_name);
            names_trait && names_type
        }
        _ => false,
    })
}

/// The name that rendered code uses for a trait: the last segment of its
/// canonical path, which is `JsonSchema` for both `JsonSchema08` and
/// `JsonSchema`.
pub fn rust_name(trait_: &typespace::TypespaceTrait) -> &'static str {
    trait_
        .canonical_path()
        .rsplit("::")
        .next()
        .expect("a path has a last segment")
}

/// Whether the rendered `type_name` carries `trait_name`, either as a
/// derive or as a generated impl.
pub fn implements(file: &syn::File, type_name: &str, trait_name: &str) -> bool {
    derives_of(file, type_name)
        .iter()
        .any(|name| name == trait_name)
        || has_impl(file, trait_name, type_name)
}

/// Ask the compiler whether a concrete Rust type implements one trait.
///
/// The inherent const applies only where the bound holds; the blanket
/// trait const answers for every other type, and resolution prefers the
/// inherent one. So `Probe::<T>::IMPLS` is true exactly when the impl
/// exists, in both directions: a false answer is the compiler saying
/// that code deriving the trait would not build.
macro_rules! trait_probe {
    ($name:ident, $($bound:tt)*) => {
        pub mod $name {
            pub struct Probe<T>(::std::marker::PhantomData<T>);
            pub trait Fallback {
                const IMPLS: bool = false;
            }
            impl<T> Fallback for Probe<T> {}
            impl<T: $($bound)*> Probe<T> {
                pub const IMPLS: bool = true;
            }
        }
    };
}

/// One [`trait_probe`] per trait typespace tracks.
pub mod probes {
    trait_probe!(clone, ::std::clone::Clone);
    trait_probe!(copy, ::std::marker::Copy);
    trait_probe!(debug, ::std::fmt::Debug);
    trait_probe!(serialize, ::serde::Serialize);
    trait_probe!(deserialize, for<'de> ::serde::Deserialize<'de>);
    trait_probe!(json_schema08, ::schemars::JsonSchema);
    trait_probe!(json_schema, ::schemars1::JsonSchema);
    trait_probe!(display, ::std::fmt::Display);
    trait_probe!(from_str, ::std::str::FromStr);
    trait_probe!(eq, ::std::cmp::Eq);
    trait_probe!(partial_eq, ::std::cmp::PartialEq);
    trait_probe!(ord, ::std::cmp::Ord);
    trait_probe!(partial_ord, ::std::cmp::PartialOrd);
    trait_probe!(hash, ::std::hash::Hash);
    trait_probe!(default, ::std::default::Default);
}

/// The traits a concrete Rust type implements, as a
/// [`TypespaceTraitSet`](typespace::TypespaceTraitSet).
///
/// The answer comes from the compiler, so a test can hold a container
/// declaration up against the container it describes.
#[macro_export]
macro_rules! implemented_traits {
    ($ty:ty) => {{
        use ::typespace::TypespaceTrait as T;
        // Where every probe's inherent const applies, no fallback is
        // consulted and the imports look unused.
        #[allow(unused_imports)]
        use $crate::common::probes::{
            clone::Fallback as _, copy::Fallback as _, debug::Fallback as _,
            default::Fallback as _, deserialize::Fallback as _, display::Fallback as _,
            eq::Fallback as _, from_str::Fallback as _, hash::Fallback as _,
            json_schema::Fallback as _, json_schema08::Fallback as _, ord::Fallback as _,
            partial_eq::Fallback as _, partial_ord::Fallback as _, serialize::Fallback as _, *,
        };
        [
            (T::Clone, <clone::Probe<$ty>>::IMPLS),
            (T::Copy, <copy::Probe<$ty>>::IMPLS),
            (T::Debug, <debug::Probe<$ty>>::IMPLS),
            (T::Serialize, <serialize::Probe<$ty>>::IMPLS),
            (T::Deserialize, <deserialize::Probe<$ty>>::IMPLS),
            (T::JsonSchema08, <json_schema08::Probe<$ty>>::IMPLS),
            (T::JsonSchema, <json_schema::Probe<$ty>>::IMPLS),
            (T::Display, <display::Probe<$ty>>::IMPLS),
            (T::FromStr, <from_str::Probe<$ty>>::IMPLS),
            (T::Eq, <eq::Probe<$ty>>::IMPLS),
            (T::PartialEq, <partial_eq::Probe<$ty>>::IMPLS),
            (T::Ord, <ord::Probe<$ty>>::IMPLS),
            (T::PartialOrd, <partial_ord::Probe<$ty>>::IMPLS),
            (T::Hash, <hash::Probe<$ty>>::IMPLS),
            (T::Default, <default::Probe<$ty>>::IMPLS),
        ]
        .into_iter()
        .filter(|(_, implemented)| *implemented)
        .map(|(trait_, _)| trait_)
        .collect::<::typespace::TypespaceTraitSet>()
    }};
}

/// Render `ts` through codespace, checking that the crates the rendered
/// code names are exactly the crates the codespace reports.
///
/// The code names a crate by a leading-`::` path, in code or inside the
/// string value of a serde attribute, or by the unrooted
/// `schemars::JsonSchema` derive. A native's crate is the consumer's to
/// report, not typespace's, so the crates of the natives declared in
/// `ts` are left out of the comparison.
pub fn codespace<Id>(ts: &typespace::Typespace<Id>) -> codespace::Codespace
where
    Id: Clone + Ord + std::fmt::Debug + std::fmt::Display,
{
    let cs = ts.to_codespace();
    let reported = cs
        .dependencies()
        .map(|dep| dep.ident())
        .collect::<std::collections::BTreeSet<_>>();
    let mut named = std::collections::BTreeSet::new();
    crates_named(&ts.to_codespace().into_stream(), &mut named);
    for typ in ts.iter_types() {
        if let typespace::view::TypeDetails::Builtin(path) = typ.details()
            && let Some(path) = path.strip_prefix("::")
        {
            let mut native = std::collections::BTreeSet::new();
            report_root(path, &mut native);
            for root in native {
                if !reported.contains(&root) {
                    named.remove(&root);
                }
            }
        }
    }
    if named != reported {
        let rendered = ts.to_codespace().into_stream().to_string();
        let mentions = named
            .symmetric_difference(&reported)
            .map(|krate| {
                let lines = rendered
                    .split(';')
                    .filter(|line| line.contains(krate.as_str()))
                    .map(|line| line.trim().chars().take(200).collect::<String>())
                    .collect::<Vec<_>>();
                format!("{krate}: {lines:#?}")
            })
            .collect::<Vec<_>>()
            .join("\n");
        panic!(
            "crates the rendered code names {named:?} differ from the crates the \
             codespace reports {reported:?}\n{mentions}"
        );
    }
    cs
}

/// Add to `out` the root of every crate path in `tokens`.
fn crates_named(tokens: &proc_macro2::TokenStream, out: &mut std::collections::BTreeSet<String>) {
    use proc_macro2::{Spacing, TokenTree};

    // Whether a `::` at this point starts a path: after nothing, a
    // keyword, or punctuation other than a generic-closing `>`.
    let mut open = true;
    let mut joint: Option<char> = None;
    let mut tokens = tokens.clone().into_iter().peekable();
    while let Some(token) = tokens.next() {
        let this_joint = match &token {
            TokenTree::Punct(punct) if punct.spacing() == Spacing::Joint => Some(punct.as_char()),
            _ => None,
        };
        match token {
            TokenTree::Group(group) => {
                crates_named(&group.stream(), out);
                open = false;
            }
            TokenTree::Ident(ident) => {
                let ident = ident.to_string();
                // The `::` arm below reads the ident after a leading `::`
                // as a crate root. The derive list writes
                // `schemars::JsonSchema` with no leading `::`, so the ident
                // `schemars` is a crate root when `::` follows it. In
                // `#[schemars(crate = "..")]` the same ident is the
                // attribute name, followed by `(`, and is not one; the
                // crate in that attribute is a string literal, which the
                // literal arm reads.
                let path_root = matches!(
                    tokens.peek(),
                    Some(TokenTree::Punct(next)) if next.as_char() == ':'
                );
                if ident == "schemars" && path_root {
                    out.insert(ident.clone());
                }
                open = !["self", "super", "crate", "Self"].contains(&ident.as_str())
                    && syn::parse_str::<syn::Ident>(&ident).is_err();
            }
            TokenTree::Literal(literal) => {
                if let Some(path) = literal.to_string().strip_prefix("\"::") {
                    report_root(path, out);
                }
                open = false;
            }
            TokenTree::Punct(punct) => {
                let is_separator = punct.as_char() == ':'
                    && punct.spacing() == Spacing::Joint
                    && matches!(
                        tokens.peek(),
                        Some(TokenTree::Punct(next)) if next.as_char() == ':'
                    );
                if is_separator {
                    tokens.next();
                    if let (true, Some(TokenTree::Ident(ident))) = (open, tokens.peek()) {
                        report_root(&ident.to_string(), out);
                    }
                    open = true;
                } else {
                    open = !(punct.as_char() == '>' && !matches!(joint, Some('-') | Some('=')));
                }
            }
        }
        joint = this_joint;
    }
}

/// Report the crate a path refers to, given the path after its leading
/// `::`; toolchain crates are not dependencies.
fn report_root(path: &str, out: &mut std::collections::BTreeSet<String>) {
    let root = path
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .unwrap_or("");
    if !root.is_empty() && !root.starts_with("r#") && !["std", "core", "alloc"].contains(&root) {
        out.insert(root.to_string());
    }
}
