//! `#[derive(ecml::Bind)]`, `#[ecml::bind]` and `#[ecml::widgets]`.
use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::{
    Attribute, Data, DeriveInput, Error, Expr, Field, Fields, FnArg, GenericArgument, GenericParam,
    Generics, Ident, ImplItem, ImplItemFn, ItemImpl, LitStr, Meta, Pat, PatType, PathArguments,
    Result, ReturnType, Token, Type,
    ext::IdentExt,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
};

/// Every mark, and where it goes.
const MARKS: [(&str, &str); 8] = [
    ("model", "a field or a method"),
    ("bind", "a field, a method, or the struct for constants"),
    ("list", "a field or a method"),
    ("key", "a field"),
    ("on", "a method"),
    ("validator", "a method"),
    ("widget", "a method"),
    ("view", "the struct"),
];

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
impl Args {
    /// Takes the options, in the order of `allowed`.
    fn options<const N: usize>(&mut self, allowed: [&str; N]) -> Result<[Option<Expr>; N]> {
        let mut found = [const { None }; N];
        for (name, value) in self.options.drain(..) {
            let Some(at) = allowed.iter().position(|allowed| name == allowed) else {
                let mut expected = "expected another name, `\"...\"`".to_owned();
                for allowed in allowed {
                    expected += &format!(", or `{allowed} = a_function`");
                }
                return Err(Error::new(name.span(), expected));
            };
            if found[at].replace(value).is_some() {
                return Err(Error::new(name.span(), "this option is written twice"));
            }
        }
        Ok(found)
    }
}
/// The mark an attribute is, if any.
fn mark(attr: &Attribute) -> Option<&'static str> {
    let (kind, _) = MARKS.iter().find(|(kind, _)| attr.path().is_ident(kind))?;
    Some(kind)
}
fn misplaced(attr: &Attribute) -> Error {
    let (kind, on) = MARKS
        .iter()
        .find(|(kind, _)| attr.path().is_ident(kind))
        .expect("a mark");
    Error::new(attr.span(), format!("#[{kind}] goes on {on}"))
}
fn literal(ident: &Ident) -> LitStr {
    LitStr::new(&ident.unraw().to_string(), ident.span())
}
/// Tokens reported at `at`, whose names resolve as the macro's own.
fn span(at: impl Spanned) -> Span {
    Span::call_site().located_at(at.span())
}
fn registrations(span: Span) -> TokenStream {
    quote_spanned!(span=> ::egui_component::ecml::derive::Registrations::<Self>)
}
/// The conditions under which a type with `generics` is `'static`, as a view's state and rows
/// are, or nothing for a type without generics.
fn is_static(generics: &Generics) -> Result<TokenStream> {
    let mut types = vec![];
    for param in &generics.params {
        match param {
            GenericParam::Type(param) => types.push(&param.ident),
            GenericParam::Const(_) => {}
            GenericParam::Lifetime(param) => {
                return Err(Error::new(
                    param.span(),
                    "a view keeps no borrows: its state and rows own their values",
                ));
            }
        }
    }
    Ok(quote!(#(#types: 'static,)*))
}

pub(crate) fn derive(input: DeriveInput) -> Result<TokenStream> {
    let name = &input.ident;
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
    let mut registered = struct_marks(&input.attrs)?;
    let mut keys = vec![];
    for field in fields {
        let marks = field_marks(field)?;
        if marks.key.is_some() {
            keys.push((&field.ident, &field.ty));
        }
        if let Some((kind, attr)) = marks.value {
            registered.push(field_registration(field, kind, attr)?);
        }
    }
    let is_static = is_static(&input.generics)?;
    let (generics, arguments, bounds) = input.generics.split_for_impl();
    let bounds = match bounds {
        Some(bounds) => {
            let bounds = bounds.predicates.iter();
            quote!(where #is_static #(#bounds),*)
        }
        None => quote!(where #is_static),
    };
    // Without a block of methods, the name is the trait's, which registers nothing. A block
    // with bounds the struct lacks would be passed over for it as silently, so a type that can
    // have such bounds needs a block.
    let no_methods = input.generics.params.is_empty().then(|| {
        quote! {
            #[allow(unused_imports)]
            use ::egui_component::ecml::derive::NoMethods as _;
        }
    });
    let row = (!keys.is_empty()).then(|| {
        let (idents, types): (Vec<_>, Vec<_>) = keys.into_iter().unzip();
        let (key, value) = match (&idents[..], &types[..]) {
            ([ident], [ty]) => (
                quote!(#ty),
                quote!(::core::clone::Clone::clone(&self.#ident)),
            ),
            _ => (
                quote!((#(#types),*)),
                quote!((#(::core::clone::Clone::clone(&self.#idents)),*)),
            ),
        };
        quote! {
            impl #generics ::egui_component::ecml::Row for #name #arguments #bounds {
                type Key = #key;
                fn key(&self) -> Self::Key {
                    #value
                }
            }
        }
    });
    Ok(quote! {
        impl #generics ::egui_component::ecml::Bind for #name #arguments #bounds {
            fn register<R: ::egui_component::ecml::derive::Registrations<Self>>(to: R) -> R {
                #no_methods
                #(let to = #registered;)*
                Self::__ecml_bind_block(to)
            }
        }
        #row
    })
}

/// The marks on the struct itself: `#[bind(name = CONSTANT)]` and `#[view(option = value)]`.
fn struct_marks(attrs: &[Attribute]) -> Result<Vec<TokenStream>> {
    let mut registered = vec![];
    for attr in attrs {
        let Some(kind) = mark(attr) else { continue };
        if kind == "view" {
            registered.push(view(attr)?);
            continue;
        }
        if kind != "bind" {
            return Err(misplaced(attr));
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
        if !["model", "bind", "list", "key"].contains(&kind) {
            return Err(misplaced(attr));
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

/// `#[view(package = ..., enum_type = ...)]`: the builder's methods that belong to no field.
fn view(attr: &Attribute) -> Result<TokenStream> {
    let set = attr.parse_args_with(|input: ParseStream| {
        let mut set = vec![];
        while !input.is_empty() {
            let name = Ident::parse_any(input)?;
            input.parse::<Token![=]>()?;
            // The builder's method is reported at the value, if that has the wrong type.
            set.push(match name.to_string().as_str() {
                "enum_type" => {
                    let ty: Type = input.parse()?;
                    let span = span(&ty);
                    quote_spanned!(span=> let to = to.enum_type::<#ty>();)
                }
                "package" | "error_window" | "markdown_options" => {
                    let value: Expr = input.parse()?;
                    let span = span(&value);
                    let method = Ident::new(&name.to_string(), span);
                    quote_spanned!(span=> let to = to.#method(#value);)
                }
                "markdown_element" => {
                    let value: Expr = input.parse()?;
                    let span = span(&value);
                    quote_spanned! {span=>
                        let (element, source) = #value;
                        let to = to.markdown_element(element, source);
                    }
                }
                _ => {
                    return Err(Error::new(
                        name.span(),
                        "expected package, enum_type, error_window, markdown_options or markdown_element, which the builder's methods of these names describe",
                    ));
                }
            });
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(set)
    })?;
    let span = span(attr);
    let to = registrations(span);
    Ok(quote_spanned! {span=>
        #to::view(to, "#[view]", |to| {
            #(#set)*
            to
        })
    })
}

/// The expression that registers `field` on `to`.
fn field_registration(field: &Field, kind: &str, attr: &Attribute) -> Result<TokenStream> {
    let mut args = args(attr)?;
    if kind == "list" {
        return field_list(field, args);
    }
    let set = match kind {
        "model" => {
            let [set] = args.options(["set"])?;
            set
        }
        _ => {
            let [] = args.options([])?;
            None
        }
    };
    let ident = field.ident.as_ref().expect("a named field");
    let ty = &field.ty;
    let name = field_name(args.name, ident)?;
    // Calls are spanned to the field's type, where a wrong one is reported.
    let span = span(ty);
    let to = registrations(span);
    let get = quote_spanned!(span=> |s: &Self| <#ty as ::core::clone::Clone>::clone(&s.#ident));
    Ok(match kind {
        "model" => {
            let set = match set {
                Some(set) => quote!(#set),
                None => quote_spanned!(span=> |s: &mut Self, value| s.#ident = value),
            };
            quote_spanned!(span=> #to::add_model::<#ty>(to, #name, #get, #set))
        }
        _ => quote_spanned!(span=> #to::add_bind::<#ty>(to, #name, #get)),
    })
}
fn field_name(name: Option<LitStr>, ident: &Ident) -> Result<LitStr> {
    match name {
        Some(name) if name.value().contains('.') => Err(Error::new(
            name.span(),
            "a field has a name, not a path; mark a field of a list's rows in their own type",
        )),
        Some(name) => Ok(name),
        None => Ok(literal(ident)),
    }
}
/// A field whose `iter()` and `iter_mut()` yield rows.
fn field_list(field: &Field, mut args: Args) -> Result<TokenStream> {
    let [filter, find, key] = args.options(["filter", "find", "key"])?;
    let ident = field.ident.as_ref().expect("a named field");
    let name = field_name(args.name, ident)?;
    let span = span(&field.ty);
    let derive = quote_spanned!(span=> ::egui_component::ecml::derive);
    let filter = match filter {
        Some(filter) => quote!(#filter),
        None => quote!(|_, _| true),
    };
    let read = quote_spanned! {span=>
        #derive::filtered(|s: &Self| ::std::boxed::Box::new(s.#ident.iter()), #filter)
    };
    let find = match (find, &key) {
        (Some(find), _) => quote!(#find),
        (None, key) => {
            let key = match key {
                Some(key) => quote!(#key),
                None => quote_spanned!(span=> ::egui_component::ecml::Row::key),
            };
            quote_spanned! {span=>
                #derive::by_key(|s: &mut Self| ::std::boxed::Box::new(s.#ident.iter_mut()), #key)
            }
        }
    };
    Ok(add_list(span, &name, read, find, key))
}
fn add_list(
    span: Span,
    name: &LitStr,
    read: TokenStream,
    find: TokenStream,
    key: Option<Expr>,
) -> TokenStream {
    let to = registrations(span);
    match key {
        Some(key) => quote_spanned!(span=> #to::add_plain_list(to, #name, #read, #find, #key)),
        None => quote_spanned!(span=> #to::add_list(to, #name, #read, #find)),
    }
}

/// The block without its marks, and with the function that registers them, or with what is
/// wrong: the methods stay either way, so one wrong mark does not hide them.
pub(crate) fn methods(args: TokenStream, block: ItemImpl) -> TokenStream {
    let registered = register_methods(args, &block);
    without_marks(block, registered)
}
/// [`methods`] for a package's widgets.
pub(crate) fn widgets(args: TokenStream, block: ItemImpl) -> TokenStream {
    let name = block.self_ty.clone();
    let package = package(args, &block);
    let failed = package.is_err();
    let block = without_marks(block, package);
    if !failed {
        return block;
    }
    // The error is enough: calls of the package are not wrong too.
    quote! {
        #block
        impl #name {
            pub fn package<S: 'static>() -> ::egui_component::ecml::Package<S> {
                ::core::unreachable!()
            }
        }
    }
}
fn without_marks(mut block: ItemImpl, registered: Result<TokenStream>) -> TokenStream {
    for item in &mut block.items {
        if let ImplItem::Fn(method) = item {
            let before = method.attrs.len();
            method.attrs.retain(|attr| mark(attr).is_none());
            if method.attrs.len() < before {
                // A handler takes a row's key as it is, `&String` too, and a widget's
                // parameters are its props.
                method
                    .attrs
                    .push(syn::parse_quote!(#[allow(clippy::ptr_arg, clippy::too_many_arguments)]));
                for input in &mut method.sig.inputs {
                    if let FnArg::Typed(input) = input {
                        input.attrs.retain(|attr| mark(attr).is_none());
                    }
                }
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
    let is_static = is_static(&block.generics)?;
    let mut registered = vec![];
    for item in &block.items {
        let ImplItem::Fn(method) = item else {
            continue;
        };
        let mut found: Option<(&'static str, &Attribute)> = None;
        for attr in &method.attrs {
            let Some(kind) = mark(attr) else { continue };
            if ["key", "view"].contains(&kind) {
                return Err(misplaced(attr));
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
        pub(crate) fn __ecml_bind_block<R: ::egui_component::ecml::derive::Registrations<Self>>(
            to: R,
        ) -> R
        where
            #is_static
        {
            #(#registered)*
            to
        }
    })
}

/// The expression that registers `method` on `to`.
fn method_registration(method: &ImplItemFn, kind: &str, attr: &Attribute) -> Result<TokenStream> {
    let signature = &method.sig;
    let generics = &signature.generics;
    if signature.asyncness.is_some()
        || generics.type_params().next().is_some()
        || generics.const_params().next().is_some()
    {
        return Err(Error::new(
            signature.ident.span(),
            "templates call this, so it cannot be async or generic",
        ));
    }
    if kind == "widget" {
        let Widget {
            name,
            path,
            declare,
            span,
        } = widget(method, attr, false)?;
        let to = registrations(span);
        return Ok(if path {
            quote_spanned!(span=> #to::add_row_widget(to, #name, #declare))
        } else {
            let mark = format!("#[widget] '{}'", name.value());
            quote_spanned!(span=> #to::view(to, #mark, |to| to.widget(#name, #declare)))
        });
    }
    let mut args = args(attr)?;
    if kind == "list" {
        return method_list(method, attr, args);
    }
    let set = match kind {
        "model" => {
            let [set] = args.options(["set"])?;
            set
        }
        _ => {
            let [] = args.options([])?;
            None
        }
    };
    let ident = &signature.ident;
    let (name, path) = method_name(args.name, ident)?;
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
/// The name a method is registered under, and whether it is a path to a list's rows.
fn method_name(name: Option<LitStr>, ident: &Ident) -> Result<(LitStr, bool)> {
    let name = name.unwrap_or_else(|| literal(ident));
    if name.value().split('.').any(str::is_empty) {
        return Err(Error::new(
            name.span(),
            "expected a name, or a path to a list's rows such as \"todos.remove\"",
        ));
    }
    let path = name.value().contains('.');
    Ok((name, path))
}
/// `fn(&self) -> rows`, or `fn(&self, &State) -> rows` in a row's type.
fn method_list(method: &ImplItemFn, attr: &Attribute, mut args: Args) -> Result<TokenStream> {
    let ident = &method.sig.ident;
    let [find, key] = args.options(["find", "key"])?;
    let (name, path) = method_name(args.name, ident)?;
    if path {
        return Err(Error::new(
            name.span(),
            "a list that each row has goes in the row type's own #[ecml::bind] block, where its fn(&self, &State) can also read the state",
        ));
    }
    let wrong = || {
        let shape =
            "fn(&self) -> impl Iterator<Item = &Row>, or in a row's type also fn(&self, &State)";
        Error::new(ident.span(), format!("#[list] goes on a {shape}"))
    };
    let mut inputs = method.sig.inputs.iter();
    match inputs.next() {
        Some(FnArg::Receiver(r))
            if r.reference.is_some() && r.colon_token.is_none() && r.mutability.is_none() => {}
        _ => return Err(wrong()),
    }
    let state = match inputs.next() {
        None => None,
        Some(FnArg::Typed(input)) => match &*input.ty {
            Type::Reference(ty) if ty.mutability.is_none() => Some(&ty.elem),
            _ => return Err(wrong()),
        },
        Some(FnArg::Receiver(_)) => return Err(wrong()),
    };
    let ReturnType::Type(_, rows) = &method.sig.output else {
        return Err(wrong());
    };
    if inputs.next().is_some() {
        return Err(wrong());
    }
    let Some(find) = find else {
        return Err(Error::new(
            attr.span(),
            format!(
                "a computed list says how to find the row to write to, as #[list(find = Self::find_{})] with a fn(&mut self, &Key) -> Option<&mut Row>",
                ident.unraw()
            ),
        ));
    };
    let span = span(rows);
    let rows = |state, arguments| {
        quote_spanned! {span=>
            |s, #state| ::std::boxed::Box::new(
                ::core::iter::IntoIterator::into_iter(Self::#ident(#arguments)),
            )
        }
    };
    let read = match state {
        Some(state) => rows(
            quote_spanned!(span=> state: &#state),
            quote_spanned!(span=> s, state),
        ),
        None => rows(quote_spanned!(span=> _: &()), quote_spanned!(span=> s)),
    };
    Ok(add_list(span, &name, read, quote!(#find), key))
}

/// A widget mark's parentheses: `("path", slots("default"), handlers(on_pick: fn()))`.
#[derive(Default)]
struct WidgetArgs {
    name: Option<LitStr>,
    slots: Vec<LitStr>,
    handlers: Vec<(Ident, Type)>,
}
impl Parse for WidgetArgs {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut args = Self::default();
        if input.peek(LitStr) {
            args.name = Some(input.parse()?);
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        while !input.is_empty() {
            let option = Ident::parse_any(input)?;
            let expected = "expected another name, `\"...\"`, or `slots(\"default\")`, or `handlers(on_pick: fn())`; props are the function's parameters";
            if option != "slots" && option != "handlers" || !input.peek(syn::token::Paren) {
                return Err(Error::new(option.span(), expected));
            }
            let content;
            syn::parenthesized!(content in input);
            if option == "slots" {
                args.slots
                    .extend(Punctuated::<LitStr, Token![,]>::parse_terminated(&content)?);
            } else {
                while !content.is_empty() {
                    let name = Ident::parse_any(&content)?;
                    content.parse::<Token![:]>()?;
                    args.handlers.push((name, content.parse()?));
                    if !content.is_empty() {
                        content.parse::<Token![,]>()?;
                    }
                }
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(args)
    }
}
/// `#[ecml::widgets(dir = "ecml", depends = ..., enum_type = ...)]`: the function that makes
/// the package, with the block's widgets.
fn package(args: TokenStream, block: &ItemImpl) -> Result<TokenStream> {
    let at = span(&block.self_ty);
    let mut dir = None;
    let mut set = vec![];
    let options = |input: ParseStream| {
        while !input.is_empty() {
            let name = Ident::parse_any(input)?;
            input.parse::<Token![=]>()?;
            match name.to_string().as_str() {
                "dir" => {
                    if dir.replace(input.parse::<LitStr>()?).is_some() {
                        return Err(Error::new(name.span(), "this option is written twice"));
                    }
                }
                "depends" => {
                    let value: Expr = input.parse()?;
                    let span = span(&value);
                    set.push(quote_spanned!(span=> let package = package.depends(#value);));
                }
                "enum_type" => {
                    let ty: Type = input.parse()?;
                    let span = span(&ty);
                    set.push(quote_spanned!(span=> let package = package.enum_type::<#ty>();));
                }
                _ => {
                    return Err(Error::new(
                        name.span(),
                        "expected dir, depends or enum_type",
                    ));
                }
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(())
    };
    syn::parse::Parser::parse2(options, args)?;
    let Some(dir) = dir else {
        return Err(Error::new(
            at,
            "say which folder of the crate has the package's .ecml files, as #[ecml::widgets(dir = \"ecml\")]",
        ));
    };
    if let Some((_, path, _)) = &block.trait_ {
        return Err(Error::new(
            path.span(),
            "#[ecml::widgets] goes on a type's own `impl` block, not a trait's",
        ));
    }
    if !block.generics.params.is_empty() {
        return Err(Error::new(
            block.generics.span(),
            "#[ecml::widgets] goes on a type without generic parameters, which only names the package",
        ));
    }
    for item in &block.items {
        let ImplItem::Fn(method) = item else {
            continue;
        };
        let mut found = false;
        for attr in &method.attrs {
            let Some(kind) = mark(attr) else { continue };
            if kind != "widget" {
                return Err(Error::new(
                    attr.span(),
                    "a package registers widgets only: it does not know the application's state, which it is passed as props",
                ));
            }
            if found {
                return Err(Error::new(attr.span(), one_mark("widget")));
            }
            found = true;
            let cfgs = method.attrs.iter().filter(|a| a.path().is_ident("cfg"));
            let Widget {
                name,
                declare,
                span,
                ..
            } = widget(method, attr, true)?;
            set.push(quote_spanned! {span=>
                #(#cfgs)*
                let package = package.widget(#name, #declare);
            });
        }
    }
    Ok(quote_spanned! {at=>
        /// The package: its files, and the widgets of this block.
        pub fn package<S: 'static>() -> ::egui_component::ecml::Package<S> {
            let package = ::egui_component::ecml::package!(#dir);
            #(#set)*
            package
        }
    })
}

/// A `#[widget]` function: `declare` is what `.widget(name, declare)` takes.
struct Widget {
    name: LitStr,
    /// Whether `name` is a path to a list's rows.
    path: bool,
    declare: TokenStream,
    span: Span,
}
/// `fn(ui: &mut Ui, cx: &mut Cx<Self>, prop: T, ...) -> Response`, or with a path and a
/// `RowCx`. A widget of a `package` has a `Cx` of any state.
fn widget(method: &ImplItemFn, attr: &Attribute, package: bool) -> Result<Widget> {
    let args = match attr.meta {
        Meta::Path(_) => WidgetArgs::default(),
        _ => attr.parse_args()?,
    };
    let ident = &method.sig.ident;
    let (name, path) = method_name(args.name, ident)?;
    if package && path {
        return Err(Error::new(
            name.span(),
            "a package has no lists: a row's widget belongs to the application",
        ));
    }
    if method.sig.asyncness.is_some() {
        return Err(Error::new(ident.span(), "a widget cannot be async"));
    }
    let wrong = |span: Span| {
        let shape = if package {
            "goes on a fn(ui: &mut Ui, cx: &mut Cx<impl Any>, props...) -> Response"
        } else if path {
            "with a path goes on a fn(ui: &mut Ui, cx: &mut RowCx<Self, Row, Key>, props...) -> Response"
        } else {
            "goes on a fn(ui: &mut Ui, cx: &mut Cx<Self>, props...) -> Response"
        };
        Error::new(span, format!("#[widget] {shape}, without self"))
    };
    let mut inputs = vec![];
    for input in &method.sig.inputs {
        match input {
            FnArg::Typed(input) => inputs.push(input),
            FnArg::Receiver(receiver) => {
                return Err(Error::new(
                    receiver.span(),
                    if package {
                        "a package's widget has no self: it is passed what it needs as props"
                    } else {
                        "a widget is given the state by `cx`: read it with cx.state() and change it with cx.update(...)"
                    },
                ));
            }
        }
    }
    let [_, cx, props @ ..] = &inputs[..] else {
        return Err(wrong(ident.span()));
    };
    let Type::Reference(cx) = &*cx.ty else {
        return Err(wrong(cx.ty.span()));
    };
    if let Type::Path(ty) = &*cx.elem
        && let Some(last) = ty.path.segments.last()
    {
        if package {
            // `Cx<impl Any>`, or a type parameter of the function.
            let state = match &last.arguments {
                PathArguments::AngleBracketed(arguments) => arguments.args.last(),
                _ => None,
            };
            let any = match state {
                Some(GenericArgument::Type(Type::Path(state))) => method
                    .sig
                    .generics
                    .type_params()
                    .any(|param| state.path.is_ident(&param.ident)),
                Some(GenericArgument::Type(Type::ImplTrait(_))) | None => true,
                Some(_) => false,
            };
            if last.ident == "RowCx" || !any {
                return Err(Error::new(
                    ty.span(),
                    "a package does not know the application's state: take a Cx<impl Any>",
                ));
            }
        } else if last.ident == "RowCx" && !path {
            return Err(Error::new(
                ty.span(),
                format!("a row's widget names its list, as #[widget(\"todos.{ident}\")]"),
            ));
        }
        if last.ident == "Cx" && path {
            return Err(wrong(ty.span()));
        }
    }
    let ReturnType::Type(_, response) = &method.sig.output else {
        return Err(wrong(ident.span()));
    };
    let mut declared = vec![];
    let mut values = vec![];
    for prop in props {
        let (declare, value) = widget_prop(prop)?;
        declared.push(declare);
        values.push(value);
    }
    for (name, ty) in &args.handlers {
        let (name, span) = (literal(name), span(ty));
        declared.push(quote_spanned!(span=> .handler::<#ty>(#name)));
    }
    let slots = &args.slots;
    if !slots.is_empty() {
        declared.push(quote!(.slots([#(#slots),*])));
    }
    let span = span(response);
    let props: Vec<_> = (0..values.len())
        .map(|i| Ident::new(&format!("prop{i}"), span))
        .collect();
    let show = if values.is_empty() {
        quote_spanned!(span=> Self::#ident)
    } else {
        quote_spanned!(span=> |ui, cx| {
            // Read first: the call borrows `cx`.
            #(let #props = #values;)*
            Self::#ident(ui, cx, #(#props),*)
        })
    };
    Ok(Widget {
        name,
        path,
        declare: quote_spanned!(span=> |w| w #(#declared)* .show(#show)),
        span,
    })
}
/// How a parameter is declared as a prop, and how its value is read.
fn widget_prop(prop: &PatType) -> Result<(TokenStream, TokenStream)> {
    let Pat::Ident(pat) = &*prop.pat else {
        return Err(Error::new(
            prop.pat.span(),
            "a widget's parameter is a prop, so it needs a name",
        ));
    };
    let mut method = Ident::new("prop", Span::call_site());
    for attr in &prop.attrs {
        match mark(attr) {
            Some("model") => {
                attr.meta.require_path_only()?;
                method = Ident::new("model", attr.span());
            }
            Some(_) => {
                return Err(Error::new(
                    attr.span(),
                    "a prop is marked #[model] if the widget writes it, and otherwise not at all",
                ));
            }
            None => {}
        }
    }
    let ty = &prop.ty;
    if let Type::Reference(_) = **ty {
        return Err(Error::new(
            ty.span(),
            "a prop is given by value: take a String, or mark a value the widget writes #[model] and write it with cx.set(...)",
        ));
    }
    // `_dropped` is the prop `dropped`, for a value the widget only writes.
    let name = pat.ident.unraw().to_string();
    let name = name.strip_prefix('_').unwrap_or(&name);
    let (name, span) = (LitStr::new(name, pat.ident.span()), span(ty));
    let method = Ident::new(&method.to_string(), span);
    Ok((
        quote_spanned!(span=> .#method::<#ty>(#name)),
        quote_spanned!(span=> cx.prop::<#ty>(#name)),
    ))
}
