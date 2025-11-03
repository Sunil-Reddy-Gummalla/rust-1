struct Counter {
    count: u32
}

impl Counter {
    fn new() -> Self{
        Self { count: 0}
    }
}

impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> {
        if self.count > 5 {
            None
        } else {
            self.count +=1;
            Some(self.count -1)
        }
    }
}

fn main() {
    let counter = Counter::new();
    let mut iter = counter.into_iter();
    while let Some(x) = iter.next() {
        println!("{}", x);
    }
}