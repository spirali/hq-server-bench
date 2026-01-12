use crate::server::{ServerState, Worker};

pub fn create_benchmark_state(name: &str) -> Option<ServerState> {
    Some(match name {
        "simple1" => bench_simple1(),
        "simple2" => bench_simple2(),
        "priorities1" => bench_priorities1(),
        "priorities2" => bench_priorities2(),
        "priorities3" => bench_priorities3(),
        _ => return None
    })
}

fn bench_simple1() -> ServerState {
    let mut s = ServerState::new(1);
    s.workers(200, Worker::new(&[5]));
    s.batches(8, 2, &[2], 1);
    s
}

fn bench_simple2() -> ServerState {
    let mut s = ServerState::new(1);
    s.workers(4, Worker::new(&[11]));
    for i in 1..=3 {
        s.batch(2000, &[i], 1);
    }
    s
}

fn bench_priorities1() -> ServerState {
    let mut s = ServerState::new(1);
    s.workers(4, Worker::new(&[6]));
    s.batch(2, &[4], 2);
    s.batch(16, &[3], 1);
    s
}

fn bench_priorities2() -> ServerState {
    let mut s = ServerState::new(1);
    s.workers(15, Worker::new(&[6]));
    s.batch(12, &[4], 1);
    s.batch(12000, &[2], 0);
    s
}

fn bench_priorities3() -> ServerState {
    let mut s = ServerState::new(2);
    s.workers(1, Worker::new(&[6, 2]));
    s.workers(1, Worker::new(&[6, 2]).run(&[2, 0]));
    s.workers(12, Worker::new(&[6, 0]));
    s.batch(12, &[2, 1], 1);
    s.batch(12000, &[2, 0], 0);
    s
}