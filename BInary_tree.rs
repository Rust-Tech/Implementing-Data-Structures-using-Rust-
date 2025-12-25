use std::io;

#[derive(Debug, PartialEq)]
struct BinaryTree<T> {
    value: T,
    left: Option<Box<BinaryTree<T>>>,
    right: Option<Box<BinaryTree<T>>>,
}

impl<T: PartialOrd + PartialEq> BinaryTree<T> {
    fn initialize(initial: T) -> BinaryTree<T> {
        BinaryTree {
            value: initial,
            left: None,
            right: None,
        }
    }

    fn construct_tree(&mut self, value: T) {
     
        if value < self.value {
            match self.left {
                Some(ref mut left_child) => {
                    left_child.construct_tree(value);
                }
                None => {
                    self.left = Some(Box::new(BinaryTree::initialize(value)));
                }
            }
        } else {
            match self.right {
                Some(ref mut right_child) => {
                    right_child.construct_tree(value);
                }
                None => {
                    self.right = Some(Box::new(BinaryTree::initialize(value)));
                }
            }
        }
    }
}

fn in_num() -> Option<i32> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok()?;
    input.trim().parse::<i32>().ok()
}

fn main() {
    println!("This program constructs a Binary Tree from user input");
    println!("Enter numbers; press Enter on empty input to stop");

    let mut tree = BinaryTree::initialize(match in_num() {
        Some(val)=>val,
        None => std::process::exit(1)
    });
    

    loop {
        match in_num() {
            Some(num) => tree.construct_tree(num),
            None => break,
        }
    }

    println!("The tree constructed so far is {:#?}", tree);
}
