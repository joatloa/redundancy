use redundancy::reimpl;

trait Processor {
    fn process(&self, input: &str) -> String;
    fn decorate(&mut self, input: &str) -> String;
}

reimpl! {
    template DefaultProcessor {
        fn process(&self, input: &str) -> String {
            input.to_uppercase()
        }
    }

    pub struct TextProcessor;
    impl Processor for TextProcessor using DefaultProcessor {
        fn process(&self, input: &str) -> String {
            input.to_lowercase()
        }

        fn decorate(&mut self, input: &str) -> String {
            format!("-=- {input} -=-")
        }
    }
}

fn main() {
    assert_eq!(TextProcessor.process("Hello"), "hello");
    assert_eq!(TextProcessor.decorate("Hello"), "-=- Hello -=-");
}
