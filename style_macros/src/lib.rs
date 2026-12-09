use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input, spanned::Spanned};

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

#[proc_macro_derive(FrameModifier)]
pub fn frame_modifier_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident; // 结构体名称，如 Style

    let fields = if let Data::Struct(data) = input.data {
        if let Fields::Named(fields) = data.fields {
            fields.named
        } else {
            panic!("FrameModifier 仅支持具名字段的结构体");
        }
    } else {
        panic!("FrameModifier 仅支持结构体");
    };

    let has_frame = fields.iter().any(|f| f.ident.as_ref().unwrap() == "frame");
    if !has_frame {
        panic!("结构体必须包含名为 'frame' 的字段才能使用 FrameModifier");
    }

    let expanded = quote! {
        impl #name {
            pub fn shadow(mut self, shadow: egui::Shadow) -> Self {
                self.frame.shadow = shadow;
                self
            }

            pub fn fill(mut self, fill: egui::Color32) -> Self {
                self.frame.fill = fill;
                self
            }

            pub fn stroke(mut self, stroke: egui::Stroke) -> Self {
                self.frame.stroke = stroke;
                self
            }

            pub fn inner_margin(mut self, inner_margin: egui::Margin) -> Self {
                self.frame.inner_margin = inner_margin;
                self
            }

            pub fn outer_margin(mut self, outer_margin: egui::Margin) -> Self {
                self.frame.outer_margin = outer_margin;
                self
            }

            pub fn corner_radius(mut self, corner_radius: egui::CornerRadius) -> Self {
                self.frame.corner_radius = corner_radius;
                self
            }
        }
    };

    TokenStream::from(expanded)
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
