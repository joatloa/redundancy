# redundancy

A collection of Rust procedural macros designed to reduce code duplication and repetitive code.

## Macros

### `reimpl`

`reimpl` provides reusable templates for trait method implementations, allowing multiple types to share implementations without repeating method bodies.

#### Usage

Define a trait, declare the types, and create a reusable implementation template:

```rust
use redundancy::reimpl;

trait Animal {
    fn speak(&self);
    fn move_around(&self);
}

pub struct Dog;
pub struct Cat;

reimpl! {
    template AnimalTemplate {
        fn speak(&self) {
            println!("Generic animal sound");
        }

        fn move_around(&self) {
            println!("Generic animal movement");
        }
    }

    impl Animal for Dog using AnimalTemplate {}
    impl Animal for Cat using AnimalTemplate {}
}
```

Both `Dog` and `Cat` receive the implementations defined in `AnimalTemplate`.

#### Overriding methods

Individual implementations can override methods from their selected template:

```rust
reimpl! {
    template AnimalTemplate {
        fn speak(&self) {
            println!("Generic animal sound");
        }

        fn move_around(&self) {
            println!("Generic animal movement");
        }
    }

    impl Animal for Dog using AnimalTemplate {
        fn speak(&self) {
            println!("Woof!");
        }
    }
}
```

`Dog` uses the template's `move_around` implementation while providing its own `speak` implementation.

#### Multiple templates

Multiple templates can be defined and reused within the same invocation:

```rust
reimpl! {
    template LandAnimal {
        fn speak(&self) {
            println!("Land animal sound");
        }

        fn move_around(&self) {
            println!("Walking");
        }
    }

    template FlyingAnimal {
        fn speak(&self) {
            println!("Flying animal sound");
        }

        fn move_around(&self) {
            println!("Flying");
        }
    }

    impl Animal for Dog using LandAnimal {}
    impl Animal for Eagle using FlyingAnimal {}
}
```

#### Unrelated Rust items

Ordinary Rust items can appear inside `reimpl!` and are passed through unchanged.

This includes imports, structs, enums, type aliases, constants, and ordinary `impl` blocks.

```rust
reimpl! {
    use crate::animal::Animal;

    pub struct Dog;

    impl Dog {
        pub fn new() -> Self {
            Self
        }
    }

    template AnimalTemplate {
        fn speak(&self) {
            println!("Generic animal sound");
        }

        fn move_around(&self) {
            println!("Generic animal movement");
        }
    }

    impl Animal for Dog using AnimalTemplate {}
}
```

Types must be declared separately. The macro generates only trait implementations, not type declarations.

## Examples

The repository includes examples demonstrating the available macros:

- `basic` — defining and reusing templates.
- `overrides` — overriding individual methods.
- `multiple_templates` — using multiple templates.

## License

This project is licensed under the [MIT License](LICENSE).
