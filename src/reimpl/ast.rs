use syn::{
    Error, Ident, ImplItem, ImplItemFn, ItemStruct, Path, Result, Type, braced,
    parse::{Parse, ParseStream},
};

// -------------------- AST --------------------

pub struct ReimplInput {
    pub templates: Vec<Template>,
    pub implementations: Vec<ReimplImplementation>,
}

pub struct Template {
    pub name: Ident,
    pub methods: Vec<ImplItemFn>,
}

pub struct ReimplImplementation {
    pub item: ItemStruct,
    pub trait_path: Path,
    pub self_ty: Type,
    pub template_name: Ident,
    pub overrides: Vec<ImplItemFn>,
}

// -------------------- Parsing --------------------

impl Parse for ReimplInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut templates = Vec::new();
        let mut implementations = Vec::new();

        while !input.is_empty() {
            if is_keyword(input, "template") {
                templates.push(input.parse()?);
            } else {
                implementations.push(input.parse()?);
            }
        }

        Ok(Self {
            templates,
            implementations,
        })
    }
}

impl Parse for Template {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let keyword: Ident = input.parse()?;

        if keyword != "template" {
            return Err(Error::new_spanned(keyword, "expected `template`"));
        }

        let name: Ident = input.parse()?;

        let content;
        braced!(content in input);

        let methods = parse_methods(&content)?;

        Ok(Self { name, methods })
    }
}

impl Parse for ReimplImplementation {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let item: ItemStruct = input.parse()?;

        input.parse::<syn::Token![impl]>()?;

        let trait_path: Path = input.parse()?;

        input.parse::<syn::Token![for]>()?;

        let self_ty: Type = input.parse()?;

        let keyword: Ident = input.parse()?;

        if keyword != "using" {
            return Err(Error::new_spanned(keyword, "expected `using`"));
        }

        let template_name: Ident = input.parse()?;

        let content;
        braced!(content in input);

        let overrides = parse_methods(&content)?;

        Ok(Self {
            item,
            trait_path,
            self_ty,
            template_name,
            overrides,
        })
    }
}

// -------------------- Helpers --------------------

fn parse_methods(input: ParseStream<'_>) -> Result<Vec<ImplItemFn>> {
    let mut methods = Vec::new();

    while !input.is_empty() {
        let item: ImplItem = input.parse()?;

        match item {
            ImplItem::Fn(method) => methods.push(method),
            other => {
                return Err(Error::new_spanned(
                    other,
                    "only methods are supported in reimpl templates and overrides",
                ));
            }
        }
    }

    Ok(methods)
}

fn is_keyword(input: ParseStream<'_>, keyword: &str) -> bool {
    input.peek(Ident)
        && input
            .fork()
            .parse::<Ident>()
            .is_ok_and(|ident| ident == keyword)
}
