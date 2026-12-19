use redundancy::reimpl;

trait Animal {
    fn speak(&self) -> &'static str;
    fn move_around(&self) -> &'static str;
}

reimpl! {
    template LandAnimal {
        fn speak(&self) -> &'static str {
            "Land animal sound"
        }

        fn move_around(&self) -> &'static str {
            "Walking"
        }
    }

    template FlyingAnimal {
        fn speak(&self) -> &'static str {
            "Flying animal sound"
        }

        fn move_around(&self) -> &'static str {
            "Flying"
        }
    }

    pub struct Dog;
    impl Animal for Dog using LandAnimal {}

    pub struct Eagle;
    impl Animal for Eagle using FlyingAnimal {}
}

fn main() {
    assert_eq!(Dog.speak(), "Land animal sound");
    assert_eq!(Dog.move_around(), "Walking");

    assert_eq!(Eagle.speak(), "Flying animal sound");
    assert_eq!(Eagle.move_around(), "Flying");
}
