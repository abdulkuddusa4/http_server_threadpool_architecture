use std::net::TcpListener;
use std::net::TcpStream;

use std::io::{Read, Write};
use std::fs;
use std::thread;

use web_server::ThreadPool;

fn print_type_of<T>(obj: &T){
    println!("{}", std::any::type_name::<T>());
}

fn main() {
    let listener = TcpListener::bind(
        "127.0.0.1:7878"
    ).unwrap();

    let pool = ThreadPool::new(2);
    for stream in listener.incoming(){
        let stream = stream.unwrap();
        pool.execute(
            ||{
                handle_connection(stream);
            }
        );
    }
}

fn handle_connection(mut stream: TcpStream){
    let mut buffer: [u8;1024] = [0;1024];
    stream.read(&mut buffer);

    let get = b"GET / HTTP/1.1\r\n";
    let sleep = b"GET /sleep HTTP/1.1\r\n";

    let (status_line, filename)=
    if buffer.starts_with(get){
        ("HTTP/1.1 200 OK", "index.html")
    }
    else if buffer.starts_with(sleep){
        thread::sleep(std::time::Duration::from_secs(10));
        ("HTTP/1.1 200 OK", "index.html")
    }

    else{
        ("HTTP/1.1 404 OK", "404.html")
    };

    let contents = fs::read_to_string(filename).unwrap();
    let response = "HTTP/1.1 200 OK\r\n\r\n";
    let response = format!(
        "{}\r\nContent-Length{}\r\n\r\n{}",
        status_line,
        contents.len(),
        contents
    );
    stream.write(response.as_bytes()).unwrap();
    stream.flush().unwrap();

}