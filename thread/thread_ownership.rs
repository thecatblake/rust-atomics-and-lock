use std::thread;
use std::sync::{Arc, Mutex};

// this results in compile error because closure passed to thread::spawn may outlive the current function, main.
fn main() {
    let numbers = Arc::new(Mutex::new(vec![1, 2, 3]));

    let t1 = thread::spawn({
        let numbers = numbers.clone();
        move || {
            let mut nums = numbers.lock().unwrap();
            nums.push(1);
        }
    });

    let t2 = thread::spawn({
        let numbers = numbers.clone();
        move || {
            let mut nums = numbers.lock().unwrap();
            nums.push(2);
        }
    });


    println!("{:?}", numbers.lock().unwrap());
    t1.join().unwrap();

    println!("{:?}", numbers.lock().unwrap());
    t2.join().unwrap();

    println!("{:?}", numbers.lock().unwrap());
}
