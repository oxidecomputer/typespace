// Copyright 2026 Oxide Computer Company

//! The gate for every `#[serde(..)]` attribute typespace emits.
//!
//! serde's derive macros are what read `#[serde(..)]`. An attribute on
//! an item that derives neither `Serialize` nor `Deserialize` has
//! nothing to consume it, and the compiler rejects it as an unknown
//! attribute. The rule for renderers, then: never write the tokens
//! `#[serde(..)]`. Push each option into a [`SerdeAttrs`], which
//! carries the item's [`SerdeDerives`] and renders to nothing when no
//! derive would read what it holds. This module is the one place that
//! writes the attribute, so a new option is gated by having been
//! pushed.
//!
//! A derive's expansion refers to its crate by the path in the item's
//! `#[serde(crate = "..")]` or `#[schemars(crate = "..")]` option. An
//! item whose derive's crate path is overridden gets that option from
//! [`SerdeDerives::item_attrs`]; under the canonical paths it renders
//! nothing.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use crate::output::Outputspace;
use crate::settings::GeneratedCrate;
use crate::{TypespaceTrait, TypespaceTraitSet};

/// The serde derives an item carries.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SerdeDerives {
    serialize: bool,
    deserialize: bool,
    /// The `JsonSchema` trait derived, naming its schemars version.
    json_schema: Option<TypespaceTrait>,
}

impl SerdeDerives {
    /// Read the serde derives from the trait set a renderer passes to
    /// `render_derives`.
    ///
    /// Read them from that set and no other: a renderer that writes its
    /// own `Serialize` or `Deserialize` impl takes the trait out of the
    /// set first, and a hand-written impl reads no attributes.
    pub(crate) fn new(traits: &TypespaceTraitSet) -> Self {
        Self {
            serialize: traits.contains(&TypespaceTrait::Serialize),
            deserialize: traits.contains(&TypespaceTrait::Deserialize),
            json_schema: match traits.json_schema().as_deref() {
                None => None,
                Some([json_schema]) => Some(*json_schema),
                Some(_) => unreachable!(
                    "finalize refuses a typespace that requests both JsonSchema traits"
                ),
            },
        }
    }

    /// Whether the item derives `Deserialize`.
    ///
    /// serde parses the whole attribute in either derive and ignores
    /// what the other one reads, so an option rarely wants a finer gate
    /// than [`SerdeAttrs`] already applies. `deny_unknown_fields` takes
    /// this one: it says nothing on a `Serialize`-only item.
    pub(crate) fn deserialize(self) -> bool {
        self.deserialize
    }

    /// Whether any of the derives are set.
    pub(crate) fn any(self) -> bool {
        self.serialize || self.deserialize || self.json_schema.is_some()
    }

    /// The option list for a field of an item with these derives. It
    /// starts empty.
    pub(crate) fn field_attrs(self) -> SerdeAttrs {
        SerdeAttrs {
            derives: self,
            serde_crate: None,
            schemars_crate: None,
            options: Vec::new(),
        }
    }

    /// The option list for a variant of an item with these derives. It
    /// starts empty.
    pub(crate) fn variant_attrs(self) -> SerdeAttrs {
        SerdeAttrs {
            derives: self,
            serde_crate: None,
            schemars_crate: None,
            options: Vec::new(),
        }
    }

    /// The option list for the item itself: the `crate` option for each
    /// derive whose crate path is overridden, so the derive's expansion
    /// refers to the crate by the configured path.
    pub(crate) fn item_attrs(self, out: &Outputspace) -> SerdeAttrs {
        let crate_paths = &out.settings().crate_paths;
        let serde_crate = (self.serialize || self.deserialize)
            .then(|| crate_paths.override_text(GeneratedCrate::Serde))
            .flatten();
        let schemars_crate = self
            .json_schema
            .and_then(|trait_| crate_paths.override_text(trait_.schemars_crate()));
        SerdeAttrs {
            derives: self,
            serde_crate,
            schemars_crate,
            options: Vec::new(),
        }
    }
}

/// The `#[serde(..)]` options collected for one item or one field.
///
/// Renders as the attribute holding every option pushed into it, or as
/// nothing when it is empty or the item has no serde derive to read it.
#[derive(Debug)]
pub(crate) struct SerdeAttrs {
    derives: SerdeDerives,
    /// The overridden serde crate path, as the `crate` option's value.
    serde_crate: Option<String>,
    /// The overridden schemars crate path, as the `crate` option's value.
    schemars_crate: Option<String>,
    options: Vec<TokenStream>,
}

impl SerdeAttrs {
    /// Add one option, such as `rename = "my-field"`.
    pub(crate) fn push(&mut self, option: TokenStream) {
        self.options.push(option);
    }

    /// The path an option refers to `krate` by, recorded as a dependency
    /// only if the attribute renders at all.
    pub(crate) fn crate_path_text(&self, out: &mut Outputspace, krate: GeneratedCrate) -> String {
        if self.derives.any() {
            out.crate_path_text(krate)
        } else {
            out.settings().crate_paths.text(krate)
        }
    }
}

impl Extend<TokenStream> for SerdeAttrs {
    fn extend<T: IntoIterator<Item = TokenStream>>(&mut self, options: T) {
        self.options.extend(options);
    }
}

impl ToTokens for SerdeAttrs {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self {
            derives,
            serde_crate,
            schemars_crate,
            options,
        } = self;
        let crate_option = |path: &String| quote! { crate = #path };
        if derives.serialize || derives.deserialize {
            // The schemars derive reads serde's options too, and its own
            // crate from its own attribute.
            let options = serde_crate
                .iter()
                .map(crate_option)
                .chain(options.iter().cloned())
                .collect::<Vec<_>>();
            if !options.is_empty() {
                tokens.extend(quote! {
                    #[serde(
                        #( #options ),*
                    )]
                });
            }
            if let Some(path) = schemars_crate {
                let crate_option = crate_option(path);
                tokens.extend(quote! {
                    #[schemars(#crate_option)]
                });
            }
        } else if derives.json_schema.is_some() {
            let options = schemars_crate
                .iter()
                .map(crate_option)
                .chain(options.iter().cloned())
                .collect::<Vec<_>>();
            if !options.is_empty() {
                tokens.extend(quote! {
                    #[schemars(
                        #( #options ),*
                    )]
                });
            }
        }
    }
}
