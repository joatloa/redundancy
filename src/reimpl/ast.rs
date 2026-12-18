use syn::{
    Error, Ident, ImplItem, ImplItemFn, Item, Path, Result, Type, braced,
    parse::{Parse, ParseStream},
};

// -------------------- AST --------------------

pub struct ReimplInput {
    pub entries: Vec<ReimplEntry>,
}

pub enum ReimplEntry {
    Template(Template),
    Implementation(ReimplImplementation),
    Item(Item),
}

#[derive(Clone)]
pub struct Template {
    pub name: Ident,
    pub methods: Vec<ImplItemFn>,
}

pub struct ReimplImplementation {
    pub trait_path: Path,
    pub self_ty: Type,
    pub template_name: Ident,
    pub overrides: Vec<ImplItemFn>,
}

// -------------------- Parsing --------------------

impl Parse for ReimplInput {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut entries = Vec::new();

        while !input.is_empty() {
            if is_keyword(input, "template") {
                entries.push(ReimplEntry::Template(input.parse()?));
            } else if is_reimpl_implementation(input) {
                entries.push(ReimplEntry::Implementation(input.parse()?));
            } else {
                entries.push(ReimplEntry::Item(input.parse()?));
            }
        }

        Ok(Self { entries })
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

fn is_reimpl_implementation(input: ParseStream<'_>) -> bool {
    let fork = input.fork();

    if fork.parse::<syn::Token![impl]>().is_err() {
        return false;
    }

    if fork.parse::<Path>().is_err() {
        return false;
    }

    if fork.parse::<syn::Token![for]>().is_err() {
        return false;
    }

    if fork.parse::<Type>().is_err() {
        return false;
    }

    is_keyword(&fork, "using")
}
