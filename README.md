# Binary Search Tree in Rust — Learning Project

## Overview

This project is a simple **Binary Search Tree (BST) implementation in Rust**.  
It started as curiosity about `Box<T>` and grew into writing a small tree program while learning Rust's ownership, borrowing, and trait system.

---

## What It Does

- Stores values in a binary tree
- Inserts new values based on BST rules
- Uses `Box<T>` for recursive nodes
- Uses `Option<T>` for optional children
- Reads integer input from the user
- Prints the tree using `Debug`

---

## Key Concepts Learned

- **Box<T>**: enables recursive, heap-allocated structures  
- **Option<T>**: represents absence of children  
- **Trait bounds**: `PartialOrd` for comparing values  
- **Ownership and borrowing**: managing recursive mutable references  

---

## How It Works

1. Initialize a root node
2. Read integers from user input
3. Insert each value into the tree
4. Stop on empty or invalid input
5. Print the final tree

---

## Possible Improvements

- Add tree traversal (in-order, pre-order)  
- Handle duplicate values  
- Implement search and delete  
- Add unit tests

---

## Takeaway

This project was primarily about **learning Rust’s memory model and handling recursive structures**.  
It’s a small, hands-on exploration rather than a full-featured library.
