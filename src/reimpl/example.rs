trait Animal {
    fn do_something(&self) {
        println!("Does something generic");
    }
    fn do_something_else(&self) {
        println!("does something else");
    }
}

pub struct Worm;
impl Animal for Worm {
    fn do_something(&self) {
        print!("Wiggle")
    }
}

reimpl! {
    // In all templates you must provide all the methods the orignal trait has and implement them
    template TerifyingAnimal {
        fn do_something(&self) {
            println("Flies teryfingly")
        }
        fn do_something_else(&self) {
            println!("does something else");
        }
    }

    pub struct Bird;
    impl Animal for Bird using TeryfingAnimal {}

    pub struct Vulture;
    impl Animal for Vulture using TeryfingAnimal {
        fn do_something_else(&self){
            println!("Does something else else");
        }
    }
}
