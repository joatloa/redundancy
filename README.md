# redundancy

A collection of Rust procedural macros designed to reduce code duplication and repetitive code.

## Macros

### `reimpl`

`reimpl` provides reusable templates for trait method implementations, allowing multiple types to share implementations without repeating method bodies.

#### Usage

Define a trait and a reusable implementation template:

```rust
use redundancy::reimpl;

trait Animal {
    fn speak(&self);
    fn move_around(&self);
}

reimpl! {
    template AnimalTemplate {
        fn speak(&self) {
            println!("Generic animal sound");
        }

        fn move_around(&self) {
            println!("Generic animal movement");
        }
    }

    pub struct Dog;
    impl Animal for Dog using AnimalTemplate {}

    pub struct Cat;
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

    pub struct Dog;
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

    pub struct Dog;
    impl Animal for Dog using LandAnimal {}

    pub struct Eagle;
    impl Animal for Eagle using FlyingAnimal {}
}
```

#### How it works

`reimpl` is a compile-time procedural macro that expands templates into ordinary Rust trait implementations. It introduces no additional traits or runtime abstractions.

Templates and their usages must appear within the same `reimpl!` invocation.

## Examples

The repository includes examples demonstrating the available macros:

- `basic` — defining and reusing templates.
- `overrides` — overriding individual methods.
- `multiple_templates` — using multiple templates.

## License

This project is licensed under the [MIT License](LICENSE).
