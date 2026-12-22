//! `#[derive(ecml::Bind)]` and `#[ecml::bind]`.
use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::{
    Attribute, Data, DeriveInput, Error, Expr, Field, Fields, FnArg, Ident, ImplItem, ImplItemFn,
    ItemImpl, LitStr, Meta, Result, ReturnType, Token, Type,
    ext::IdentExt,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
};

/// Every mark; [`FIELD`] and [`METHOD`] say where each goes.
const MARKS: [&str; 6] = ["model", "bind", "list", "key", "on", "validator"];
const FIELD: [&str; 4] = ["model", "bind", "list", "key"];
const METHOD: [&str; 4] = ["model", "bind", "on", "validator"];

/// A mark's parentheses: `("name", option = value)`.
#[derive(Default)]
struct Args {
    name: Option<LitStr>,
    options: Vec<(Ident, Expr)>,
}
impl Parse for Args {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut args = Self::default();
        if input.peek(LitStr) {
            args.name = Some(input.parse()?);
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        let options = Punctuated::<Assign, Token![,]>::parse_terminated(input)?;
        args.options = options.into_iter().map(|a| (a.name, a.value)).collect();
        Ok(args)
    }
}
struct Assign {
    name: Ident,
    value: Expr,
}
impl Parse for Assign {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = Ident::parse_any(input)?;
        input.parse::<Token![=]>()?;
        Ok(Self {
            name,
            value: input.parse()?,
        })
    }
}
fn args(attr: &Attribute) -> Result<Args> {
    match attr.meta {
        Meta::Path(_) => Ok(Args::default()),
        _ => attr.parse_args(),
    }
}
/// Takes the one option a mark may have.
fn option(args: &mut Args, allowed: Option<&str>) -> Result<Option<Expr>> {
    let mut found = None;
    for (name, value) in args.options.drain(..) {
        if allowed.is_none_or(|allowed| name != allowed) {
            return Err(Error::new(
                name.span(),
                match allowed {
                    Some(allowed) => {
                        format!("expected another name, `\"...\"`, or `{allowed} = a_function`")
                    }
                    None => "expected another name, `\"...\"`".to_owned(),
                },
            ));
        }
        if found.replace(value).is_some() {
            return Err(Error::new(name.span(), "this option is written twice"));
        }
    }
    Ok(found)
}
/// The mark an attribute is, if any.
fn mark(attr: &Attribute) -> Option<&'static str> {
    MARKS.into_iter().find(|mark| attr.path().is_ident(mark))
}
fn literal(ident: &Ident) -> LitStr {
    LitStr::new(&ident.unraw().to_string(), ident.span())
}
/// Tokens reported at `at`, whose names resolve as the macro's own.
fn span(at: impl Spanned) -> Span {
    Span::call_site().located_at(at.span())
}
fn registrations(span: Span) -> TokenStream {
    quote_spanned!(span=> ::egui_component::ecml::Registrations::<Self>)
}

pub(crate) fn derive(input: DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;
    if !input.generics.params.is_empty() {
        return Err(Error::new(
            input.generics.span(),
            "ecml::Bind takes a struct without generic parameters",
        ));
    }
    let named = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Some(&fields.named),
            _ => None,
        },
        _ => None,
    };
    let Some(fields) = named else {
        return Err(Error::new(
            name.span(),
            "ecml::Bind takes a struct with named fields",
        ));
    };
    let mut registered = constants(&input.attrs)?;
    let mut row = None;
    for field in fields {
        let marks = field_marks(field)?;
        if let Some(key) = marks.key {
            if row.is_some() {
                return Err(Error::new(
                    key.span(),
                    "a row has one #[key]; implement ecml::Row for a key made of several fields",
                ));
            }
            row = Some(row_impl(name, field));
        }
        if let Some((kind, attr)) = marks.value {
            registered.push(field_registration(field, kind, attr)?);
        }
    }
    Ok(quote! {
        impl ::egui_component::ecml::Bind for #name {
            fn register<R: ::egui_component::ecml::Registrations<Self>>(to: R) -> R {
                #[allow(unused_imports)]
                use ::egui_component::ecml::NoMethods as _;
                #(let to = #registered;)*
                Self::__ecml_bind_block(to)
            }
        }
        #row
    })
}

/// `#[bind(name = value)]` on the struct itself.
fn constants(attrs: &[Attribute]) -> Result<Vec<TokenStream>> {
    let mut registered = vec![];
    for attr in attrs {
        let Some(kind) = mark(attr) else { continue };
        if kind != "bind" {
            return Err(Error::new(
                attr.span(),
                format!("#[{kind}] goes on a field or a method"),
            ));
        }
        let args = args(attr)?;
        if args.name.is_some() || args.options.is_empty() {
            return Err(Error::new(
                attr.span(),
                "#[bind] on a struct lists constants, as #[bind(plus = lucide::PLUS)]",
            ));
        }
        for (name, value) in args.options {
            if let Expr::Closure(_) = value {
                return Err(Error::new(
                    value.span(),
                    "this takes a constant; write a computed value as a #[bind] method of the #[ecml::bind] block",
                ));
            }
            let (name, span) = (literal(&name), span(&value));
            let to = registrations(span);
            registered.push(quote_spanned!(span=> #to::add_bind(to, #name, |_| #value)));
        }
    }
    Ok(registered)
}

#[derive(Default)]
struct FieldMarks<'a> {
    key: Option<&'a Attribute>,
    /// The mark that registers the field.
    value: Option<(&'static str, &'a Attribute)>,
}
fn field_marks(field: &Field) -> Result<FieldMarks<'_>> {
    let mut marks = FieldMarks::default();
    for attr in &field.attrs {
        let Some(kind) = mark(attr) else { continue };
        if !FIELD.contains(&kind) {
            return Err(Error::new(
                attr.span(),
                format!("#[{kind}] goes on a method"),
            ));
        }
        if kind == "key" {
            attr.meta.require_path_only()?;
            if marks.key.replace(attr).is_some() {
                return Err(Error::new(attr.span(), "#[key] is written twice"));
            }
        } else if let Some((first, _)) = marks.value.replace((kind, attr)) {
            return Err(Error::new(attr.span(), one_mark(first)));
        }
    }
    match marks {
        FieldMarks {
            key: Some(_),
            value: Some((kind @ ("model" | "list"), attr)),
        } => Err(Error::new(
            attr.span(),
            match kind {
                "model" => {
                    "a #[key] cannot be a #[model]: editing it would make it another row; use #[bind]"
                }
                _ => "a #[key] cannot be a #[list]",
            },
        )),
        marks => Ok(marks),
    }
}
fn one_mark(first: &str) -> String {
    format!("one mark is enough, and this has #[{first}] already")
}

/// The expression that registers `field` on `to`.
fn field_registration(field: &Field, kind: &str, attr: &Attribute) -> Result<TokenStream> {
    let mut args = args(attr)?;
    let option = option(
        &mut args,
        match kind {
            "model" => Some("set"),
            "list" => Some("filter"),
            _ => None,
        },
    )?;
    let ident = field.ident.as_ref().expect("a named field");
    let ty = &field.ty;
    let name = match args.name {
        Some(name) if name.value().contains('.') => {
            return Err(Error::new(
                name.span(),
                "a field has a name, not a path; mark a field of a list's rows in their own type",
            ));
        }
        Some(name) => name,
        None => literal(ident),
    };
    // Calls are spanned to the field's type, where a wrong one is reported.
    let span = span(ty);
    let to = registrations(span);
    let get = quote_spanned!(span=> |s: &Self| <#ty as ::core::clone::Clone>::clone(&s.#ident));
    Ok(match kind {
        "model" => {
            let set = match option {
                Some(set) => quote!(#set),
                None => quote_spanned!(span=> |s: &mut Self, value| s.#ident = value),
            };
            quote_spanned!(span=> #to::add_model::<#ty>(to, #name, #get, #set))
        }
        "bind" => quote_spanned!(span=> #to::add_bind::<#ty>(to, #name, #get)),
        _ => {
            let filter = match option {
                Some(filter) => quote!(#filter),
                None => quote!(|_, _| true),
            };
            quote_spanned! {span=>
                #to::add_list(
                    to,
                    #name,
                    |s| ::std::boxed::Box::new(s.#ident.iter()),
                    |s| ::std::boxed::Box::new(s.#ident.iter_mut()),
                    #filter,
                )
            }
        }
    })
}

fn row_impl(name: &Ident, field: &Field) -> TokenStream {
    let ident = &field.ident;
    let ty = &field.ty;
    quote! {
        impl ::egui_component::ecml::Row for #name {
            type Key = #ty;
            fn key(&self) -> Self::Key {
                ::core::clone::Clone::clone(&self.#ident)
            }
        }
    }
}

/// The block without its marks, and with the function that registers them, or with what is
/// wrong: the methods stay either way, so one wrong mark does not hide them.
pub(crate) fn methods(args: TokenStream, mut block: ItemImpl) -> TokenStream {
    let registered = register_methods(args, &block);
    for item in &mut block.items {
        if let ImplItem::Fn(method) = item {
            let before = method.attrs.len();
            method.attrs.retain(|attr| mark(attr).is_none());
            if method.attrs.len() < before {
                // A handler takes a row's key as it is, `&String` too.
                method
                    .attrs
                    .push(syn::parse_quote!(#[allow(clippy::ptr_arg)]));
            }
        }
    }
    match registered {
        Ok(register) => {
            block.items.push(ImplItem::Verbatim(register));
            quote!(#block)
        }
        Err(error) => {
            let error = error.into_compile_error();
            quote!(#error #block)
        }
    }
}

/// The function that registers the block's marked methods.
fn register_methods(args: TokenStream, block: &ItemImpl) -> Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(args, "#[ecml::bind] takes no arguments"));
    }
    if let Some((_, path, _)) = &block.trait_ {
        return Err(Error::new(
            path.span(),
            "#[ecml::bind] goes on a type's own `impl` block, not a trait's",
        ));
    }
    if !block.generics.params.is_empty() {
        return Err(Error::new(
            block.generics.span(),
            "#[ecml::bind] takes an `impl` block without generic parameters",
        ));
    }
    let mut registered = vec![];
    for item in &block.items {
        let ImplItem::Fn(method) = item else {
            continue;
        };
        let mut found: Option<(&'static str, &Attribute)> = None;
        for attr in &method.attrs {
            let Some(kind) = mark(attr) else { continue };
            if !METHOD.contains(&kind) {
                return Err(Error::new(
                    attr.span(),
                    format!("#[{kind}] goes on a field"),
                ));
            }
            if let Some((first, _)) = &found {
                return Err(Error::new(attr.span(), one_mark(first)));
            }
            found = Some((kind, attr));
        }
        let Some((kind, attr)) = found else { continue };
        let cfgs = method.attrs.iter().filter(|a| a.path().is_ident("cfg"));
        let registration = method_registration(method, kind, attr)?;
        registered.push(quote!(#(#cfgs)* let to = #registration;));
    }
    // Reported at the type if another block defines it too.
    let span = span(&block.self_ty);
    Ok(quote_spanned! {span=>
        #[doc(hidden)]
        #[allow(dead_code)]
        pub(crate) fn __ecml_bind_block<R: ::egui_component::ecml::Registrations<Self>>(
            to: R,
        ) -> R {
            #(#registered)*
            to
        }
    })
}

/// The expression that registers `method` on `to`.
fn method_registration(method: &ImplItemFn, kind: &str, attr: &Attribute) -> Result<TokenStream> {
    let mut args = args(attr)?;
    let set = option(&mut args, (kind == "model").then_some("set"))?;
    let signature = &method.sig;
    let ident = &signature.ident;
    let name = args.name.unwrap_or_else(|| literal(ident));
    let path = name.value().contains('.');
    if name.value().split('.').any(str::is_empty) {
        return Err(Error::new(
            name.span(),
            "expected a name, or a path to a list's rows such as \"todos.remove\"",
        ));
    }
    if signature.asyncness.is_some() || !signature.generics.params.is_empty() {
        return Err(Error::new(
            ident.span(),
            "templates call this, so it cannot be async or generic",
        ));
    }
    let receiver = signature.receiver();
    let rest: Vec<_> = signature
        .inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Typed(input) => Some(&input.ty),
            FnArg::Receiver(_) => None,
        })
        .collect();
    let shape = match (kind, path) {
        ("on", false) => "fn(&mut self)",
        ("on", true) => "fn(&mut self, &Key), with the row's key",
        ("validator", false) => "fn(&self) -> Result<(), String>",
        ("validator", true) => "fn(&self, &Row) -> Result<(), String>",
        (_, false) => "fn(&self) -> Value",
        (_, true) => "fn(&self, &Row) -> Value",
    };
    let wrong = || {
        let what = if path { "with a path " } else { "" };
        let hint = if !path && rest.len() == 1 && kind != "model" {
            format!("; to take a row or its key, name the list, as #[{kind}(\"todos.{ident}\")]")
        } else {
            String::new()
        };
        let message = format!("#[{kind}] {what}goes on a {shape}{hint}");
        Error::new(ident.span(), message)
    };
    let by_reference = receiver.is_some_and(|r| {
        r.reference.is_some() && r.colon_token.is_none() && (kind == "on" || r.mutability.is_none())
    });
    if !by_reference || rest.len() != usize::from(path) {
        return Err(wrong());
    }
    // A row, or a row's key.
    let row = match rest.first().map(|ty| &***ty) {
        None => None,
        Some(Type::Reference(ty)) if ty.mutability.is_none() => Some(&ty.elem),
        Some(_) => return Err(wrong()),
    };
    let value = match (&signature.output, kind) {
        (ReturnType::Type(_, ty), _) if matches!(**ty, Type::Reference(_)) => {
            return Err(Error::new(
                ty.span(),
                "templates take values, not references: return a String or another owned value",
            ));
        }
        (ReturnType::Type(_, ty), _) => Some(ty),
        (ReturnType::Default, "on") => None,
        (ReturnType::Default, _) => return Err(wrong()),
    };
    let span = match value {
        Some(ty) => span(ty),
        None => span(ident),
    };
    let to = registrations(span);
    Ok(match (kind, row) {
        ("bind", None) => {
            quote_spanned!(span=> #to::add_bind::<#value>(to, #name, Self::#ident))
        }
        ("bind", Some(row)) => {
            quote_spanned!(span=> #to::add_row_bind::<#row, #value>(to, #name, Self::#ident))
        }
        ("on", None) => quote_spanned!(span=> #to::add_on(to, #name, Self::#ident)),
        ("on", Some(key)) => {
            quote_spanned!(span=> #to::add_row_on::<#key>(to, #name, Self::#ident))
        }
        ("validator", None) => quote_spanned!(span=> #to::add_validator(to, #name, Self::#ident)),
        ("validator", Some(row)) => {
            quote_spanned!(span=> #to::add_row_validator::<#row>(to, #name, Self::#ident))
        }
        (_, Some(_)) => {
            return Err(Error::new(
                name.span(),
                "a row's model goes in the row type's own #[ecml::bind] block",
            ));
        }
        (_, None) => {
            let Some(set) = set else {
                return Err(Error::new(
                    attr.span(),
                    format!(
                        "a computed model says how it is written, as #[model(set = Self::set_{})]; use #[bind] for a read-only value",
                        ident.unraw()
                    ),
                ));
            };
            quote_spanned!(span=> #to::add_model::<#value>(to, #name, Self::#ident, #set))
        }
    })
}
