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

// -------------------- Method Merging --------------------

fn merge_methods(template: &Template, overrides: &[ImplItemFn]) -> Vec<ImplItemFn> {
    let mut methods = template.methods.clone();

    for override_method in overrides {
        let name = &override_method.sig.ident;

        if let Some(index) = methods.iter().position(|method| method.sig.ident == *name) {
            // Replace an existing template method.
            methods[index] = override_method.clone();
        } else {
            // Add a method that wasn't in the template.
            methods.push(override_method.clone());
        }
    }

    methods
}

// -------------------- Implementation Generation --------------------

fn generate_implementation(
    implementation: &ReimplImplementation,
    templates: &[Template],
) -> Result<TokenStream> {
    let template = find_template(templates, &implementation.template_name)?;
    let methods = merge_methods(template, &implementation.overrides);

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
