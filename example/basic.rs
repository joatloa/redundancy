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

fn main() {
    Dog.speak();
    Dog.move_around();

    Cat.speak();
    Cat.move_around();
}
