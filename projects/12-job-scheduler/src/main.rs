use chrono::{Local, Timelike};
use std::thread;
use std::time::Duration;

fn jalankan_job() {
    let sekarang = Local::now();
    println!("Job dijalankan pada {}", sekarang.format("%Y-%m-%d %H:%M:%S"));
}

fn main() {
    println!("Scheduler sederhana dimulai.");

    loop {
        let sekarang = Local::now();

        if sekarang.minute() == 0 && sekarang.second() < 5 {
            jalankan_job();
            thread::sleep(Duration::from_secs(60));
        } else {
            thread::sleep(Duration::from_secs(1));
        }
    }
}
