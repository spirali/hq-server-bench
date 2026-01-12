use std::cmp::Ordering;
use std::ops::Add;
use std::path::Iter;
use good_lp::{constraint, variable, variables, Constraint, Expression, Solution, Solver, SolverModel, Variable};

pub(crate) type Priority = u32;
pub(crate) type Amount = u32;

#[derive(Debug, Clone)]
pub(crate) struct Resources(Vec<Amount>);

impl Resources {

    pub fn get(&self, index: usize) -> Amount {
        self.0[index]
    }

    pub fn is_enough_for(&self, other: &Resources) -> bool {
        assert_eq!(self.0.len(), other.0.len());
        for (a, b) in self.0.iter().zip(other.0.iter()) {
            if a < b { return false; }
        }
        true
    }

    pub fn iter(&self) -> impl Iterator<Item=Amount> {
        self.0.iter().cloned()
    }


    fn count(&self, request: &Resources) -> u32 {
        self.0.iter().zip(request.0.iter()).map(|(a, b)| if *b > 0 { a / b } else { 0 }).min().unwrap_or(0)
    }

    pub fn gap(&self, request: &Resources) -> Resources {
        let count = self.count(request);
        assert!(count > 0);
        Resources(self.0.iter().zip(request.0.iter()).map(|(a, b)| a - b * count).collect())
    }
}


pub(crate) struct TaskBatch {
    size: u32,
    requests: Resources,
    priority: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Worker {
    free_resources: Resources,
    all_resources: Resources,
    running_tasks: Vec<Resources>,
}

impl Worker {
    pub fn new(resources: &[Amount]) -> Self {
        Worker {
            free_resources: Resources(resources.to_vec()),
            all_resources: Resources(resources.to_vec()),
            running_tasks: Vec::new(),
        }
    }

    pub fn run(mut self, resources: &[Amount]) -> Self {
        assert_eq!(resources.len(), self.free_resources.0.len());
        self.running_tasks.push(Resources(resources.to_vec()));
        self.free_resources.0.iter_mut().zip(resources.iter()).for_each(|(a, b)| {
            assert!(*a >= *b);
            *a -= b;
        });
        self
    }
}

pub(crate) struct ServerState {
    n_resources: usize,
    batches: Vec<TaskBatch>,
    workers: Vec<Worker>
}

impl ServerState {
    pub fn new(n_resources: usize) -> Self {
        Self { n_resources, batches: Vec::new(), workers: Vec::new() }
    }
    pub fn worker(&mut self, worker: Worker)
    {
        assert_eq!(worker.all_resources.0.len(), self.n_resources);
        assert_eq!(worker.free_resources.0.len(), self.n_resources);
        self.workers.push(worker);
    }

    pub fn workers(&mut self, n_workers: u32, worker: Worker) {
        for _ in 1..n_workers {
            self.worker(worker.clone());
        }
        self.worker(worker);
    }

    pub fn batches(&mut self, n_batches: u32, size: u32, requests: &[Amount], priority: Priority) {
        for _ in 0..n_batches {
            self.batch(size, requests, priority);
        }
    }

    pub fn batch(&mut self, size: u32, requests: &[Amount], priority: Priority) {
        assert_eq!(requests.len(), self.n_resources);
        assert!(self.batches.last().map(|b| b.priority >= priority).unwrap_or(true), "batches must be ordered by priority");
        self.batches.push(TaskBatch { size, requests: Resources(requests.to_vec()), priority });
    }

    pub fn schedule(&self, solver: impl Solver) -> BatchMapping {
        let rsums: Vec<f64> = (0..self.n_resources).map(|idx| {
            self.workers.iter().map(|w| w.free_resources.get(idx) as f64).sum()
        }).collect();
        let mut obj: Expression = 0.into();
        let mut variables = variables!();

        let batch_vars: Vec<Vec<Option<_>>> = self.workers.iter().enumerate().map(|(w_id, worker)| {
            self.batches.iter().map(|b| {
                worker.free_resources.is_enough_for(&b.requests).then(|| {
                    let v = variables.add(variable().integer().bounds(0..));
                    let c: f64 = b.requests.iter().enumerate().map(|(idx, r)| {
                        r as f64 / rsums[idx] / ((w_id + 1) as f64)
                    }).sum();
                    obj.add_mul(c, v);
                    v
                })
            }).collect()
        }).collect();

        let blocking_vars: Vec<Variable> = self.batches.iter().map(|b| variables.add(variable().binary())).collect();

        let mut p = variables.maximise(&obj).using(solver);
        for (worker, bvars) in self.workers.iter().zip(batch_vars.iter()) {
            for resource_id in 0..self.n_resources {
                let mut e: Expression = 0.into();
                for (v, b) in bvars.iter().zip(self.batches.iter()) {
                    if let Some(v) = v {
                        e.add_mul(b.requests.get(resource_id) as f64, v)
                    }
                }
                p.add_constraint(constraint!(e <= worker.free_resources.get(resource_id)));
            }
        }
        for (idx, b) in self.batches.iter().enumerate() {
            let size = b.size as f64;
            let mut e: Expression = 0.into();
            for bvars in &batch_vars {
                if let Some(v) = bvars[idx] {
                    e += v;
                }
            }
            p.add_constraint(constraint!(e.clone() + size * blocking_vars[idx] >= size));

            for (idx2, b2) in self.batches[..idx].iter().enumerate() {
                let mut zero_e: Option<Expression> = None;
                if b2.priority > b.priority {
                    for (worker_id, bvars) in batch_vars.iter().enumerate() {
                        if let Some(v) = bvars[idx] && bvars[idx2].is_some() {
                            if let Some(zero_e) = zero_e.as_mut() {
                                *zero_e += v;
                            } else {
                                let mut z = 0.into();
                                z += v;
                                zero_e = Some(z)
                            }

                        }
                    }
                }
                if let Some(mut zero_e) = zero_e {
                    zero_e.add_mul(size, blocking_vars[idx2]);
                    p.add_constraint(constraint!(zero_e <= size));
                }
            }
        }
        let Some(solution) = p.solve().ok()else {
            return BatchMapping { objective: 0.0, counts: Vec::new() };
        };
        let objective = solution.eval(obj);
        let mut counts = Vec::new();
        for (w_idx, bvars) in batch_vars.iter().enumerate() {
            let batches: Vec<(u32, u32)> = bvars.iter().enumerate().filter_map(|(b_idx, v)| {
                v.and_then(|v| {
                    let c = solution.value(v);
                    (c > 0.1).then(|| {
                        (b_idx as u32, c as u32)
                    })
                })
            }).collect();
            if !batches.is_empty() {
                counts.push((w_idx as u32, batches));
            }
        }
        BatchMapping {
            objective,
            counts,
        }
    }
}

pub struct BatchMapping {
    pub objective: f64,
    pub counts: Vec<(u32, Vec<(u32, u32)>)>,
}

impl BatchMapping {
    pub fn dump(&self) {
        for (worker_id, counts) in &self.counts {
            print!("w{} ->", worker_id);
            for (b_id, count) in counts {
                print!(" b{}:{}", b_id, count);
            }
            println!();
        }
    }
}