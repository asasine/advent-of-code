use proc_macro2::TokenStream;
use quote::quote;
use std::collections::BTreeSet;
use syn::{
    Data, DeriveInput, Fields, Generics, Ident, LitChar,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

/// Derive [`TryFrom<char>`] and [`Display`][::core::fmt::Display] for an enum of
/// unit variants. Each variant roundtrips as a single [`char`], defined by the
/// `#[char('c')]` helper attribute.
///
/// Every variant must have exactly one attribute with a unique character.
/// Unrecognized characters are returned unchanged as the conversion error.
///
/// ```
/// use derive::ParseChar;
///
/// #[derive(Debug, PartialEq, ParseChar)]
/// enum Cell {
///     #[char('.')]
///     Path,
///     #[char('#')]
///     Wall,
/// }
///
/// assert_eq!(Cell::try_from('.'), Ok(Cell::Path));
/// assert_eq!(Cell::Wall.to_string(), "#");
/// assert_eq!(Cell::try_from('?'), Err('?'));
/// ```
#[proc_macro_derive(ParseChar, attributes(char))]
pub fn derive_parse_char(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as Input);
    derive_parse_char_impl(input).into()
}

struct Input {
    ident: Ident,
    generics: Generics,
    characters: Vec<LitChar>,
    variants: Vec<Ident>,
}

impl Parse for Input {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let input: DeriveInput = input.parse()?;
        let Data::Enum(data) = input.data else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "ParseChar can only be derived for enums",
            ));
        };

        if let Some(attr) = input.attrs.iter().find(|attr| attr.path().is_ident("char")) {
            return Err(syn::Error::new_spanned(
                attr,
                "#[char('c')] must be placed on a variant",
            ));
        }

        let mut characters = Vec::new();
        let mut variants = Vec::new();
        let mut seen = BTreeSet::new();
        for variant in data.variants {
            if !matches!(variant.fields, Fields::Unit) {
                return Err(syn::Error::new_spanned(
                    &variant.fields,
                    "ParseChar requires unit variants",
                ));
            }

            let mut attrs = variant
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("char"));

            let attr = attrs.next().ok_or_else(|| {
                syn::Error::new_spanned(&variant.ident, "missing #[char('c')] attribute")
            })?;

            if let Some(duplicate) = attrs.next() {
                return Err(syn::Error::new_spanned(
                    duplicate,
                    "expected exactly one #[char('c')] attribute",
                ));
            }

            let character: LitChar = attr.parse_args()?;
            if !seen.insert(character.value()) {
                return Err(syn::Error::new_spanned(
                    &character,
                    "duplicate character in ParseChar enum",
                ));
            }

            characters.push(character);
            variants.push(variant.ident);
        }

        Ok(Self {
            ident: input.ident,
            generics: input.generics,
            characters,
            variants,
        })
    }
}

fn derive_parse_char_impl(input: Input) -> TokenStream {
    let Input {
        ident: name,
        generics,
        characters,
        variants,
    } = input;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    quote! {
        impl #impl_generics ::core::convert::TryFrom<::core::primitive::char>
            for #name #ty_generics #where_clause
        {
            type Error = ::core::primitive::char;

            fn try_from(value: ::core::primitive::char) -> ::core::result::Result<Self, Self::Error> {
                match value {
                    #(#characters => ::core::result::Result::Ok(Self::#variants),)*
                    value => ::core::result::Result::Err(value),
                }
            }
        }

        impl #impl_generics ::core::fmt::Display for #name #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                let character: ::core::primitive::char = match *self {
                    #(Self::#variants => #characters,)*
                };

                ::core::fmt::Display::fmt(&character, f)
            }
        }
    }
}
