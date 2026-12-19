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
    impl Animal for Dog using AnimalTemplate {}

    pub struct Cat;
    impl Animal for Cat using AnimalTemplate {}
}

fn main() {
    assert_eq!(Dog.speak(), "Generic animal sound");
    assert_eq!(Dog.move_around(), "Generic animal movement");

    assert_eq!(Cat.speak(), "Generic animal sound");
    assert_eq!(Cat.move_around(), "Generic animal movement");
}
