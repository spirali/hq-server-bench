use crate::server::ServerState;

pub fn create_benchmark_state(name: &str) -> Option<ServerState> {
    Some(match name {
        "simple1" => bench_simple1(),
        _ => return None
    })
}

fn bench_simple1() -> ServerState {
    let mut s = ServerState::new(1);
    s.workers(3000, &[4]);
    s.batches(10, 1, &[2], 1);
    s
}