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
    impl Animal for Dog using AnimalTemplate {
        fn speak(&self) {
            println!("Woof!");
        }
    }

    pub struct Bird;
    impl Animal for Bird using AnimalTemplate {
        fn move_around(&self) {
            println!("Flying");
        }
    }
}

fn main() {
    Dog.speak();
    Dog.move_around();

    Bird.speak();
    Bird.move_around();
}
