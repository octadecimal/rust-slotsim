use threadpool::ThreadPool;
use std::sync::mpsc::channel;

use machine::Machine;
use factory::create_machines;
use settings::Settings;

pub struct Simulator {
    generation: i32,
    thread_pool: ThreadPool,
    machines: Vec<Machine>
}

impl Simulator {

    /// Simulator constructor.
    pub fn new(n_workers: usize) -> Simulator {
        let generation = 1;
        let thread_pool = ThreadPool::new(n_workers);
        let machines = Vec::new();
        Simulator { generation, thread_pool, machines }
    }

    /// Simulates all the passed machines, each machine on its own pooled thread.
    pub fn simulate(&self, settings: &Settings, machines: &Vec<Machine>) -> i32 {
        let mut completed = 0;
        let (tx, rx) = channel();

        // Simulate machines
        for i in 0..machines.len() {
            let tx = tx.clone();
            let m = machines[i].clone();
            let s = settings.clone();

            self.thread_pool.execute(move || {
                m.simulate(s.precision);
                tx.send(m.id).expect("Channel waiting for pool.");
            });
        }

        // Process simulated machines
        for _ in 0..machines.len() {
            completed += 1;
            let j = rx.recv().unwrap();

            if completed == machines.len() {
                println!("All done.");
            }
        }

        return self.generation;
    }
}