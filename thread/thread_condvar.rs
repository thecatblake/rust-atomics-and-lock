use std::thread;
use std::sync::{ Mutex, Condvar };
use std::collections::VecDeque;
use std::time::Duration;


// condvar notify_one notifies to only one thread so it will count up once a second whatever thread we spawn.
fn main() {
    let q = Mutex::new(VecDeque::new());
    let not_empty = Condvar::new();

    thread::scope(|s| {
        for _ in 0..10 {
            s.spawn(|| {
                loop {
                    let mut q = q.lock().unwrap();
                    let item = loop {
                        if let Some(item) = q.pop_front() {
                            break item;
                        } else {
                            q = not_empty.wait(q).unwrap();
                        }
                    };
                    drop(q);
                    dbg!(item);
                }
            });
        }

        for i in 0.. {
            q.lock().unwrap().push_back(i);
            not_empty.notify_one();
            thread::sleep(Duration::from_secs(1));
        }
    })
    
}