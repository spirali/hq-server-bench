
pub(crate) type Priority = u64;
pub(crate) type Amount = u32;

pub(crate) struct ResourceQueue {
    requests: Vec<Amount>,
    tasks: Vec<Priority>
}

impl ResourceQueue {
    pub fn new(requests: Vec<Amount>, mut tasks: Vec<Priority>) -> Self {
        tasks.sort_unstable_by_key(|x| Priority::MAX - *x);
        Self { requests, tasks }
    }
}

pub(crate) struct Worker {
    resources: Vec<Amount>
}

pub(crate) struct ServerState {
    queues: Vec<ResourceQueue>,
    workers: Vec<Worker>
}

impl ServerState {
    pub fn add_worker(&mut self, resources: &[Amount])
    {
        self.workers.push(Worker {
            resources: resources.to_vec()
        });
    }

    pub fn add_queue(&mut self, requests: &[Amount], tasks: &[Priority]) {
        self.queues.push(ResourceQueue::new(requests.to_vec(), tasks.to_vec()));
    }
}
