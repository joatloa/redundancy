use redundancy::reimpl;

trait Animal {
    fn speak(&self) -> &'static str;
    fn move_around(&self) -> &'static str;
}

reimpl! {
    template AnimalTemplate {
        fn speak(&self) -> &'static str {
            "Generic animal sound"
        }

        fn move_around(&self) -> &'static str {
            "Generic animal movement"
        }
    }

    pub struct Dog;
    impl Animal for Dog using AnimalTemplate {
        fn speak(&self) -> &'static str {
            "Woof!"
        }
    }

    pub struct Bird;
    impl Animal for Bird using AnimalTemplate {
        fn move_around(&self) -> &'static str {
            "Flying"
        }
    }
}

fn main() {
    assert_eq!(Dog.speak(), "Woof!");
    assert_eq!(Dog.move_around(), "Generic animal movement");

    assert_eq!(Bird.speak(), "Generic animal sound");
    assert_eq!(Bird.move_around(), "Flying");
}
