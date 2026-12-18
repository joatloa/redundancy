use std::collections::HashMap;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Ident, ImplItemFn, Result};

use crate::reimpl::ast::{ReimplEntry, ReimplImplementation, ReimplInput, Template};

// -------------------- Template Lookup --------------------

fn find_template<'a>(templates: &'a [Template], name: &Ident) -> Result<&'a Template> {
    let mut matches = templates.iter().filter(|template| template.name == *name);

    let template = matches
        .next()
        .ok_or_else(|| Error::new_spanned(name, format!("unknown reimpl template `{name}`")))?;

    if matches.next().is_some() {
        return Err(Error::new_spanned(
            name,
            format!("duplicate reimpl template `{name}`"),
        ));
    }

    Ok(template)
}

// -------------------- Method Indexing --------------------

fn index_methods(methods: &[ImplItemFn]) -> Result<HashMap<String, ImplItemFn>> {
    let mut indexed = HashMap::new();

    for method in methods {
        let name = method.sig.ident.to_string();

        if indexed.insert(name.clone(), method.clone()).is_some() {
            return Err(Error::new_spanned(
                &method.sig.ident,
                format!("duplicate method `{name}`"),
            ));
        }
    }

    Ok(indexed)
}

// -------------------- Method Merging --------------------

fn merge_methods(template: &Template, overrides: &[ImplItemFn]) -> Result<Vec<ImplItemFn>> {
    let mut methods = index_methods(&template.methods)?;
    let overrides = index_methods(overrides)?;

    // ----- Validate Overrides

    for (name, method) in &overrides {
        if !methods.contains_key(name) {
            return Err(Error::new_spanned(
                &method.sig.ident,
                format!(
                    "method `{name}` does not exist in template `{}`",
                    template.name
                ),
            ));
        }
    }

    // ----- Apply Overrides

    for (name, method) in overrides {
        methods.insert(name, method);
    }

    // ----- Preserve Template Method Order

    Ok(template
        .methods
        .iter()
        .map(|method| {
            methods
                .get(&method.sig.ident.to_string())
                .expect("template method must exist")
                .clone()
        })
        .collect())
}

// -------------------- Implementation Generation --------------------

fn generate_implementation(
    implementation: &ReimplImplementation,
    templates: &[Template],
) -> Result<TokenStream> {
    let template = find_template(templates, &implementation.template_name)?;
    let methods = merge_methods(template, &implementation.overrides)?;

    let trait_path = &implementation.trait_path;
    let self_ty = &implementation.self_ty;

    Ok(quote! {
        impl #trait_path for #self_ty {
            #(#methods)*
        }
    })
}

// -------------------- Code Generation --------------------

pub fn generate(input: ReimplInput) -> Result<TokenStream> {
    let templates: Vec<Template> = input
        .entries
        .iter()
        .filter_map(|entry| match entry {
            ReimplEntry::Template(template) => Some(template.clone()),
            _ => None,
        })
        .collect();

    let mut output = TokenStream::new();

    for entry in &input.entries {
        match entry {
            ReimplEntry::Template(_) => {}

            ReimplEntry::Implementation(implementation) => {
                output.extend(generate_implementation(implementation, &templates)?);
            }

            ReimplEntry::Item(item) => {
                output.extend(quote! { #item });
            }
        }
    }

    Ok(output)
}
