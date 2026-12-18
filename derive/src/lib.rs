use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeSet;
use syn::{
    Data, DeriveInput, Fields, Generics, Ident, Lit, LitChar, Pat, Type, Visibility,
    parse::{Parse, ParseStream},
    parse_macro_input, parse_quote,
};

/// Derive [`TryFrom<char>`] and [`Display`][::core::fmt::Display] for an enum of
/// unit or single-field variants. Unit variants roundtrip as a single [`char`],
/// defined by the `#[pattern('c')]` helper attribute.
///
/// Every unit variant must have exactly one pattern containing a single, unique
/// character literal, so its `Display` implementation is unambiguous.
/// Single-field tuple and named variants delegate to the field's `TryFrom<char>`
/// and `Display` implementations. An optional `#[pattern(...)]` accepts any Rust
/// pattern on `char`, including ranges, alternatives, and wildcards, and limits
/// which characters are passed to that variant's inner parser.
/// The generated impls have independent bounds on the field types, in addition
/// to any existing generic bounds.
/// Unit characters take priority, followed by patterned nested variants, then
/// unannotated nested fallbacks. Each group is tried in declaration order until
/// one succeeds. Formatting delegates directly to the inner value.
///
/// Generates `Parse{Type}Error` with the same visibility as the enum. It has an
/// `Unrecognized(char)` variant, a variant named after each nested variant that
/// wraps its conversion error, and (when nested variants exist) an
/// `AllFailed` variant with a `character: char` field and a dedicated
/// `inner_error_N: Option<InnerErrorN>` field for each nested variant, indexed in
/// declaration order. Failed conversions retain their inner errors directly;
/// skipped parsers have `None`. Characters matching no pattern or fallback return
/// `Unrecognized`. Generated parsing and error aggregation do not allocate.
/// The error type is generic over the inner error types, not the inner values.
/// It implements `Debug`, `PartialEq`, `Eq`, `Display`, and `std::error::Error`
/// when the corresponding inner error bounds are satisfied.
/// Nested variant names `Unrecognized` and `AllFailed` are reserved.
///
/// ```
/// use derive::ParseChar;
///
/// #[derive(Debug, PartialEq, ParseChar)]
/// enum Cell {
///     #[pattern('.')]
///     Path,
///     #[pattern('#')]
///     Wall,
/// }
///
/// assert_eq!(Cell::try_from('.'), Ok(Cell::Path));
/// assert_eq!(Cell::Wall.to_string(), "#");
/// assert_eq!(Cell::try_from('?'), Err(ParseCellError::Unrecognized('?')));
///
/// #[derive(Debug, PartialEq, ParseChar)]
/// enum Nested {
///     #[pattern(' ')]
///     Empty,
///     #[pattern('0'..='9' | 'A'..='Z' | 'a'..='z')]
///     Alphanumeric(char),
///     Cell(Cell),
/// }
///
/// assert_eq!(Nested::try_from('#'), Ok(Nested::Cell(Cell::Wall)));
/// assert_eq!(Nested::try_from('A'), Ok(Nested::Alphanumeric('A')));
/// assert_eq!(Nested::Cell(Cell::Path).to_string(), ".");
/// ```
#[proc_macro_derive(ParseChar, attributes(pattern))]
pub fn derive_parse_char(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as Input);
    derive_parse_char_impl(input).into()
}

struct Input {
    ident: Ident,
    vis: Visibility,
    generics: Generics,
    characters: Vec<LitChar>,
    variants: Vec<Ident>,
    nested: Vec<NestedVariant>,
}

struct NestedVariant {
    ident: Ident,
    ty: Type,
    field: Option<Ident>,
    pattern: Option<Pat>,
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

        if let Some(attr) = input
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("pattern"))
        {
            return Err(syn::Error::new_spanned(
                attr,
                "#[pattern(...)] must be placed on a variant",
            ));
        }

        let mut characters = Vec::new();
        let mut variants = Vec::new();
        let mut nested = Vec::new();
        let mut seen = BTreeSet::new();
        for variant in data.variants {
            let mut attrs = variant
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("pattern"));
            let attr = attrs.next();
            if let Some(duplicate) = attrs.next() {
                return Err(syn::Error::new_spanned(
                    duplicate,
                    "expected at most one #[pattern(...)] attribute",
                ));
            }
            let pattern = attr
                .map(|attr| attr.parse_args_with(Pat::parse_multi_with_leading_vert))
                .transpose()?;

            if !matches!(variant.fields, Fields::Unit) {
                if variant.fields.len() != 1 {
                    return Err(syn::Error::new_spanned(
                        &variant.fields,
                        "ParseChar requires unit or single-field variants",
                    ));
                }
                if variant.ident == "Unrecognized" || variant.ident == "AllFailed" {
                    return Err(syn::Error::new_spanned(
                        &variant.ident,
                        "nested variant name is reserved for the generated parsing error",
                    ));
                }
                let field = variant.fields.into_iter().next().unwrap();
                if let Some(attr) = field
                    .attrs
                    .iter()
                    .find(|attr| attr.path().is_ident("pattern"))
                {
                    return Err(syn::Error::new_spanned(
                        attr,
                        "#[pattern(...)] must be placed on a variant",
                    ));
                }
                nested.push(NestedVariant {
                    ident: variant.ident,
                    ty: field.ty,
                    field: field.ident,
                    pattern,
                });
                continue;
            }

            let pattern = pattern.ok_or_else(|| {
                syn::Error::new_spanned(&variant.ident, "missing #[pattern('c')] attribute")
            })?;
            let mut literal_pattern = &pattern;
            while let Pat::Paren(paren) = literal_pattern {
                literal_pattern = &paren.pat;
            }
            let Pat::Lit(literal) = literal_pattern else {
                return Err(syn::Error::new_spanned(
                    &pattern,
                    "unit variants require a single character literal for Display",
                ));
            };
            let Lit::Char(character) = &literal.lit else {
                return Err(syn::Error::new_spanned(
                    &pattern,
                    "unit variants require a single character literal for Display",
                ));
            };
            if !seen.insert(character.value()) {
                return Err(syn::Error::new_spanned(
                    &character,
                    "duplicate character in ParseChar enum",
                ));
            }

            characters.push(character.clone());
            variants.push(variant.ident);
        }

        Ok(Self {
            ident: input.ident,
            vis: input.vis,
            generics: input.generics,
            characters,
            variants,
            nested,
        })
    }
}

fn derive_parse_char_impl(input: Input) -> TokenStream {
    let Input {
        ident: name,
        vis,
        generics,
        characters,
        variants,
        nested,
    } = input;
    let mut parse_generics = generics.clone();
    let mut display_generics = generics.clone();
    for variant in &nested {
        let ty = &variant.ty;
        parse_generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#ty: ::core::convert::TryFrom<::core::primitive::char>));
        display_generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#ty: ::core::fmt::Display));
    }
    let (parse_impl_generics, ty_generics, parse_where_clause) = parse_generics.split_for_impl();
    let (display_impl_generics, _, display_where_clause) = display_generics.split_for_impl();
    let error_name = format_ident!("Parse{}Error", name);
    let error_parameters: Vec<_> = (0..nested.len())
        .map(|index| format_ident!("InnerError{}", index))
        .collect();
    let error_types: Vec<_> = nested
        .iter()
        .map(|variant| {
            let ty = &variant.ty;
            quote!(<#ty as ::core::convert::TryFrom<::core::primitive::char>>::Error)
        })
        .collect();
    let mut error_generics = Generics::default();
    for parameter in &error_parameters {
        error_generics.params.push(parse_quote!(#parameter));
    }
    let (error_impl_generics, error_ty_generics, _) = error_generics.split_for_impl();
    let mut error_display_generics = error_generics.clone();
    let mut error_trait_generics = error_generics.clone();
    for parameter in &error_parameters {
        error_display_generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#parameter: ::core::fmt::Display));
        error_trait_generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#parameter: ::core::error::Error + 'static));
    }
    let (error_display_impl_generics, _, error_display_where_clause) =
        error_display_generics.split_for_impl();
    let (error_trait_impl_generics, _, error_trait_where_clause) =
        error_trait_generics.split_for_impl();
    let error_variants: Vec<_> = nested.iter().map(|variant| &variant.ident).collect();
    let error_bindings: Vec<_> = (0..nested.len())
        .map(|index| format_ident!("inner_error_{}", index))
        .collect();
    let associated_error = if nested.is_empty() {
        quote!(#error_name)
    } else {
        quote!(#error_name<#(#error_types),*>)
    };
    let (aggregate_variant, aggregate_display, failure) = if nested.is_empty() {
        (quote!(), quote!(), quote!(#error_name::Unrecognized(value)))
    } else {
        (
            quote! {
                AllFailed {
                    character: ::core::primitive::char,
                    #(#error_bindings: ::core::option::Option<#error_parameters>,)*
                },
            },
            quote! {
                Self::AllFailed { character, #(#error_bindings,)* } => {
                    ::core::write!(f, "failed to parse character {:?}", character)?;
                    #(if let ::core::option::Option::Some(error) = #error_bindings {
                        ::core::write!(
                            f, "; {}: {}", ::core::stringify!(#error_variants), error
                        )?;
                    })*
                    ::core::result::Result::Ok(())
                }
            },
            quote! {
                #error_name::AllFailed {
                    character: value,
                    #(#error_bindings,)*
                }
            },
        )
    };
    let mut parse_order: Vec<_> = nested.iter().zip(&error_bindings).collect();
    parse_order.sort_by_key(|(variant, _)| variant.pattern.is_none());
    let nested_parse = parse_order.into_iter().map(|(variant, binding)| {
        let NestedVariant {
            ident,
            ty,
            field,
            pattern,
        } = variant;
        let construct = match field {
            Some(field) => quote!(Self::#ident { #field: inner }),
            None => quote!(Self::#ident(inner)),
        };
        let attempt = quote! {
            match
                <#ty as ::core::convert::TryFrom<::core::primitive::char>>::try_from(value)
                    .map_err(::core::option::Option::Some)
            {
                ::core::result::Result::Ok(inner) =>
                    return ::core::result::Result::Ok(#construct),
                ::core::result::Result::Err(error) => error,
            }
        };
        match pattern {
            Some(pattern) => quote! {
                let #binding = if ::core::matches!(value, #pattern) {
                    #attempt
                } else {
                    ::core::option::Option::None
                };
            },
            None => quote!(let #binding = #attempt;),
        }
    });
    let check_errors = if nested.is_empty() {
        quote!()
    } else {
        quote! {
            if #(#error_bindings.is_none())&&* {
                return ::core::result::Result::Err(#error_name::Unrecognized(value));
            }
        }
    };
    let nested_display = nested.iter().map(|variant| {
        let NestedVariant { ident, field, .. } = variant;
        let pattern = match field {
            Some(field) => quote!(Self::#ident { #field: ref inner }),
            None => quote!(Self::#ident(ref inner)),
        };
        quote!(#pattern => ::core::fmt::Display::fmt(inner, f),)
    });
    quote! {
        #[derive(Debug, PartialEq, Eq)]
        #vis enum #error_name #error_impl_generics {
            Unrecognized(::core::primitive::char),
            #(#error_variants(#error_parameters),)*
            #aggregate_variant
        }

        impl #error_display_impl_generics ::core::fmt::Display
            for #error_name #error_ty_generics #error_display_where_clause
        {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                match self {
                    Self::Unrecognized(character) =>
                        ::core::write!(f, "unrecognized character {:?}", character),
                    #(Self::#error_variants(error) =>
                        ::core::write!(f, "{}: {}", ::core::stringify!(#error_variants), error),)*
                    #aggregate_display
                }
            }
        }

        impl #error_trait_impl_generics ::core::error::Error
            for #error_name #error_ty_generics #error_trait_where_clause
        {
            fn source(&self) -> ::core::option::Option<&(dyn ::core::error::Error + 'static)> {
                match self {
                    #(Self::#error_variants(error) => ::core::option::Option::Some(error),)*
                    _ => ::core::option::Option::None,
                }
            }
        }

        impl #parse_impl_generics ::core::convert::TryFrom<::core::primitive::char>
            for #name #ty_generics #parse_where_clause
        {
            type Error = #associated_error;

            fn try_from(value: ::core::primitive::char) -> ::core::result::Result<Self, Self::Error> {
                match value {
                    #(#characters => ::core::result::Result::Ok(Self::#variants),)*
                    value => {
                        #(#nested_parse)*
                        #check_errors
                        ::core::result::Result::Err(#failure)
                    }
                }
            }
        }

        impl #display_impl_generics ::core::fmt::Display
            for #name #ty_generics #display_where_clause
        {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                match *self {
                    #(Self::#variants => ::core::fmt::Display::fmt(&#characters, f),)*
                    #(#nested_display)*
                }
            }
        }
    }
}
