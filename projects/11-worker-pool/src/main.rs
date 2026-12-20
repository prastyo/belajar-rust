use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

enum Pesan {
    Jalankan(Job),
    Berhenti,
}

struct Worker {
    handle: Option<thread::JoinHandle<()>>,
}

struct Pool {
    pengirim: mpsc::Sender<Pesan>,
    workers: Vec<Worker>,
}

impl Pool {
    fn baru(jumlah: usize) -> Self {
        assert!(jumlah > 0);

        let (pengirim, penerima) = mpsc::channel::<Pesan>();
        let penerima = Arc::new(Mutex::new(penerima));
        let mut workers = Vec::new();

        for _ in 0..jumlah {
            let rx = Arc::clone(&penerima);
            let handle = thread::spawn(move || loop {
                let pesan = rx.lock().unwrap().recv();

                match pesan {
                    Ok(Pesan::Jalankan(job)) => job(),
                    Ok(Pesan::Berhenti) | Err(_) => break,
                }
            });

            workers.push(Worker { handle: Some(handle) });
        }

        Self { pengirim, workers }
    }

    fn eksekusi<F>(&self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.pengirim.send(Pesan::Jalankan(Box::new(job))).unwrap();
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        for _ in &self.workers {
            let _ = self.pengirim.send(Pesan::Berhenti);
        }

        for worker in &mut self.workers {
            if let Some(handle) = worker.handle.take() {
                let _ = handle.join();
            }
        }
    }
}

fn main() {
    let pool = Pool::baru(3);

    for nomor in 1..=8 {
        pool.eksekusi(move || {
            println!("Pekerjaan {} dijalankan", nomor);
        });
    }
}
