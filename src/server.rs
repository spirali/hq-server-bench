use std::cmp::Ordering;
use std::path::Iter;
use good_lp::{constraint, variable, variables, Constraint, Expression, Solution, Solver, SolverModel};

pub(crate) type Priority = u32;
pub(crate) type Amount = u32;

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
}


pub(crate) struct TaskBatch {
    size: u32,
    requests: Resources,
    priority: u32,
}

pub(crate) struct Worker {
    resources: Resources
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
    pub fn worker(&mut self, resources: &[Amount])
    {
        assert_eq!(resources.len(), self.n_resources);
        self.workers.push(Worker {
            resources: Resources(resources.to_vec())
        });
    }

    pub fn workers(&mut self, n_workers: u32, resource: &[Amount]) {
        for _ in 0..n_workers {
            self.worker(resource);
        }
    }

    pub fn batches(&mut self, n_batches: u32, size: u32, requests: &[Amount], priority: Priority) {
        for _ in 0..n_batches {
            self.batch(size, requests, priority);
        }
    }

    pub fn batch(&mut self, size: u32, requests: &[Amount], priority: Priority) {
        assert_eq!(requests.len(), self.n_resources);
        self.batches.push(TaskBatch { size, requests: Resources(requests.to_vec()), priority });
    }

    pub fn schedule(&self, solver: impl Solver) -> BatchMapping {
        let rsums: Vec<f64> = (0..self.n_resources).map(|idx| {
            self.workers.iter().map(|w| w.resources.get(idx) as f64).sum()
        }).collect();
        let mut obj: Expression = 0.into();
        let mut variables = variables!();
        let batch_vars: Vec<Vec<Option<_>>> = self.workers.iter().map(|worker| {
            self.batches.iter().map(|b| {
                worker.resources.is_enough_for(&b.requests).then(|| {
                    let v = variables.add(variable().integer().bounds(0..));
                    let c: f64 = b.requests.iter().enumerate().map(|(idx, r)| {
                        r as f64 / rsums[idx]
                    }).sum();
                    obj.add_mul(c, v);
                    v
                })
            }).collect()
        }).collect();
        let mut p = variables.maximise(&obj).using(solver);
        for (worker, bvars) in self.workers.iter().zip(batch_vars.iter()) {
            for resource_id in 0..self.n_resources {
                let mut e: Expression = 0.into();
                for (v, b) in bvars.iter().zip(self.batches.iter()) {
                    if let Some(v) = v {
                        e.add_mul(b.requests.get(resource_id) as f64, v)
                    }
                }
                p.add_constraint(constraint!(e <= worker.resources.get(resource_id)));
            }
        }
        for (idx, b) in self.batches.iter().enumerate() {
            let mut e: Expression = 0.into();
            for bvars in &batch_vars {
                if let Some(v) = bvars[idx] {
                    e += v;
                }
            }
            p.add_constraint(constraint!(e <= b.size));
        }
        let Some(solution) = p.solve().ok() else {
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