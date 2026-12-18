use redundancy::reimpl;

trait Animal {
    fn speak(&self);
    fn move_around(&self);
}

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

fn main() {
    Dog.speak();
    Dog.move_around();

    Eagle.speak();
    Eagle.move_around();
}
