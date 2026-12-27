#[derive(Debug)]
enum LinkedList<T> {
    Empty,
    Node { value: T, next: Box<LinkedList<T>> },
}

fn main() {
    let im_with_you = LinkedList::Node {
        value: String::from("I'm With You"),
        next: Box::new(LinkedList::Empty),
    };
    let sk8er_boi = LinkedList::Node {
        value: String::from("Sk8er Boi"),
        next: Box::new(im_with_you),
    };
    let complicated = LinkedList::Node {
        value: String::from("Complicated"),
        next: Box::new(sk8er_boi),
    };

    println!("{complicated:#?}");
    /*
    Node {
        value: "Complicated",
        next: Node {
            value: "Sk8er Boi",
            next: Node {
                value: "I'm With You",
                next: Empty,
            },
        },
    }
    */
}
