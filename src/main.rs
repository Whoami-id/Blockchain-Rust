mod api_server;
use api_server::server::ApiServer;
mod blockchain;
use std::thread;

fn main() {
    env_logger::init();

    let ports = vec![5000, 5001, 5002];
    let mut handles = vec![];
    for port in ports {
        let server = ApiServer::new(port);
        let handle = thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(server.run());
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}