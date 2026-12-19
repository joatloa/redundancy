//! # Trait Reimplementation Macros
//!
//! Procedural macros for reusing trait method implementations across multiple
//! types without repeating method bodies.
//!
//! This crate provides [`reimpl!`], which introduces named implementation
//! templates that can be applied to existing types and selectively overridden.
//!
//! ## Example
//!
//! ```ignore
//! trait Animal {
//!     fn do_something(&self) {
//!         println!("Does something generic");
//!     }
//!
//!     fn do_something_else(&self) {
//!         println!("Does something else");
//!     }
//! }
//!
//! pub struct Bird;
//! pub struct Vulture;
//! pub struct Worm;
//!
//! reimpl! {
//!     template TerrifyingAnimal {
//!         fn do_something(&self) {
//!             println!("Flies terrifyingly");
//!         }
//!
//!         fn do_something_else(&self) {
//!             println!("Does something else");
//!         }
//!     }
//!
//!     impl Animal for Bird using TerrifyingAnimal {}
//!
//!     impl Animal for Vulture using TerrifyingAnimal {
//!         fn do_something_else(&self) {
//!             println!("Does something else else");
//!         }
//!     }
//! }
//!
//! impl Animal for Worm {
//!     fn do_something(&self) {
//!         println!("Wiggle");
//!     }
//! }
//! ```
//!
//! `Bird` receives the complete template implementation, while `Vulture`
//! overrides one method. `Worm` remains unaffected.
//!
//! ## Design
//!
//! Templates are compile-time constructs. Their methods are copied into
//! ordinary Rust trait implementations; no additional traits or runtime
//! abstractions are generated.
//!
//! Types must be declared separately. The macro generates only trait
//! implementations, not struct declarations.
//!
//! Templates and their uses must appear in the same `reimpl!` invocation.
//! Other ordinary Rust items are passed through unchanged.
//!
//! The macro does not inspect trait declarations or validate method names.
//! It composes the template methods and overrides, leaving the Rust compiler
//! to validate the resulting trait implementations.
//!
//! [`reimpl!`]: crate::reimpl

use proc_macro::TokenStream;
use syn::{Error, parse_macro_input};

mod reimpl;

/// Generates trait implementations from reusable method implementation templates.
///
/// A template defines reusable method implementations that can be composed
/// into trait implementations.
/// Multiple existing types can use the same template, with individual methods
/// overridden where necessary.
///
/// Ordinary Rust items can also appear inside the macro invocation. They are
/// preserved and emitted unchanged.
///
/// # Syntax
///
/// ```ignore
/// reimpl! {
///     use crate::some_module::*;
///
///     pub struct SomeType;
///
///     template TemplateName {
///         // Shared implementation.
///     }
///
///     impl SomeTrait for SomeType using TemplateName {
///         // Optional overrides.
///     }
/// }
/// ```
///
/// # Defining a template
///
/// A template can contain any number of method implementations. It does not
/// need to implement every method of the target trait.
///
/// The Rust compiler validates the final generated implementation, including
/// whether all required trait methods have been implemented.
///
/// ```ignore
/// template DefaultAnimal {
///     fn do_something(&self) {
///         println!("Does something");
///     }
///
///     fn do_something_else(&self) {
///         println!("Does something else");
///     }
/// }
/// ```
///
/// # Applying a template
///
/// Use `impl Trait for Type using TemplateName` to generate a complete
/// implementation for an existing type:
///
/// ```ignore
/// pub struct Bird;
///
/// impl Animal for Bird using DefaultAnimal {}
/// ```
///
/// # Overriding methods
///
/// Provide method implementations inside the generated implementation to
/// replace the corresponding template methods:
///
/// ```ignore
/// pub struct Vulture;
///
/// impl Animal for Vulture using DefaultAnimal {
///     fn do_something_else(&self) {
///         println!("A different implementation");
///     }
/// }
/// ```
///
/// Matching methods replace their template implementations. Methods that do
/// not exist in the template are appended to the generated implementation.
/// The Rust compiler validates whether those methods belong to the trait.
///
/// # Generated code
///
/// The macro expands into ordinary Rust trait implementations. For example:
///
/// ```ignore
/// impl Animal for Bird {
///     fn do_something(&self) {
///         println!("Does something");
///     }
///
///     fn do_something_else(&self) {
///         println!("Does something else");
///     }
/// }
/// ```
#[proc_macro]
pub fn reimpl(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as reimpl::ReimplInput);

    match reimpl::generate(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => Error::into_compile_error(error).into(),
    }
}
