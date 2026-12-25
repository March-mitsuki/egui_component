use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input, spanned::Spanned};

mod bind;
mod ecml;

/// The default ECML source for a template path relative to the calling crate's
/// `Cargo.toml`: in native debug builds the file, reloaded with every file it imports after
/// saves; in release and WASM builds the file and everything it imports, embedded. Use it
/// as `egui_component::ecml::source!`.
#[proc_macro]
pub fn ecml_source(input: TokenStream) -> TokenStream {
    ecml::source(input)
}

/// [`ecml_source`] for every `.ecml` and `.md` file in a folder relative to the calling
/// crate's `Cargo.toml`, such as a documentation site's pages: in native debug builds the
/// folder, read when a file is asked for; in release and WASM builds every such file in
/// it and everything each one imports or shows, embedded. Use it as
/// `egui_component::ecml::sources!`.
#[proc_macro]
pub fn ecml_sources(input: TokenStream) -> TokenStream {
    ecml::sources(input)
}

/// The ECML package in a folder relative to the calling crate's `Cargo.toml`, named after
/// the crate (`CARGO_CRATE_NAME`): in native debug builds its files are read from the
/// folder and reloaded after saves; in release and WASM builds every `.ecml` file in it is
/// embedded. Use it as `egui_component::ecml::package!`.
#[proc_macro]
pub fn ecml_package(input: TokenStream) -> TokenStream {
    ecml::package(input)
}

/// Implements `egui_component::ecml::Enum` for an enum whose variants have no fields, so
/// ECML templates can use it once `Builder::enum_type` registers it. Use it as
/// `#[derive(egui_component::ecml::Enum)]`.
#[proc_macro_derive(EcmlEnum)]
pub fn ecml_enum_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fail = |span: proc_macro2::Span, message: &str| {
        syn::Error::new(span, message).to_compile_error().into()
    };
    if !input.generics.params.is_empty() {
        return fail(
            input.generics.span(),
            "ecml::Enum takes an enum without generic parameters",
        );
    }
    let Data::Enum(data) = &input.data else {
        return fail(name.span(), "ecml::Enum takes an enum");
    };
    if data.variants.is_empty() {
        return fail(
            name.span(),
            "ecml::Enum takes an enum with at least one variant",
        );
    }
    let mut variants = vec![];
    for variant in &data.variants {
        if !matches!(variant.fields, Fields::Unit) {
            return fail(
                variant.ident.span(),
                "ecml::Enum takes variants without fields, as templates write them by name",
            );
        }
        variants.push(&variant.ident);
    }
    let names: Vec<String> = variants.iter().map(|v| v.to_string()).collect();
    let indices = 0..variants.len();
    let indices_back = 0..variants.len();
    let type_name = name.to_string();
    quote! {
        impl ::egui_component::ecml::Enum for #name {
            const INFO: &'static ::egui_component::ecml::EnumInfo =
                &::egui_component::ecml::EnumInfo::new(#type_name, &[#(#names),*]);
            fn variant(self) -> usize {
                match self {
                    #(Self::#variants => #indices,)*
                }
            }
            fn from_variant(index: usize) -> Self {
                match index {
                    #(#indices_back => Self::#variants,)*
                    _ => unreachable!("a variant index from EnumInfo::variants"),
                }
            }
        }
    }
    .into()
}

/// Implements `egui_component::ecml::Bind` for a struct: `View::derived` then registers the
/// fields marked `#[model]`, `#[bind]` or `#[list]`, and fields marked `#[key]` make the
/// struct a list's row, `egui_component::ecml::Row`. Use it as
/// `#[derive(egui_component::ecml::Bind)]`.
#[proc_macro_derive(
    EcmlBind,
    attributes(model, bind, list, key, on, validator, widget, view)
)]
pub fn ecml_bind_derive(input: TokenStream) -> TokenStream {
    bind::derive(parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Registers the methods an `impl` block marks `#[bind]`, `#[model(set = f)]`, `#[on]`,
/// `#[validator]`, `#[list(find = f)]` or `#[widget]`, with the fields of the type, which
/// derives `egui_component::ecml::Bind`. Use it as `#[egui_component::ecml::bind]`; that
/// trait documents the marks.
#[proc_macro_attribute]
pub fn ecml_bind(args: TokenStream, input: TokenStream) -> TokenStream {
    bind::methods(args.into(), parse_macro_input!(input as syn::ItemImpl)).into()
}

/// Makes an ECML package of a folder of `.ecml` files and an `impl` block of Rust widgets:
/// it adds a `package()` to the type, which has no other use. Use it as
/// `#[egui_component::ecml::widgets(dir = "ecml")]`; `egui_component::ecml::Package`
/// documents it.
#[proc_macro_attribute]
pub fn ecml_widgets(args: TokenStream, input: TokenStream) -> TokenStream {
    bind::widgets(args.into(), parse_macro_input!(input as syn::ItemImpl)).into()
}
