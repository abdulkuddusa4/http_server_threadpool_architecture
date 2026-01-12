use std::thread;
use std::sync::mpsc;

use std::sync::{Mutex, Arc};

pub struct ThreadPool{
	workers: Vec<Worker>,
	sender: mpsc::Sender<Message>,
}



enum Message{
	Shutdown,
	Task(Job)
}

type Job = Box<dyn FnOnce()+Send+'static>;
impl ThreadPool{
	pub fn new(size: usize) -> ThreadPool{
		assert!(size>0);

		let (sender, receiver) = mpsc::channel();

		let receiver = Arc::new(Mutex::new(receiver));
		let mut workers = Vec::with_capacity(size);
		for id in 0..size{
			workers.push(Worker::new(id, receiver.clone()));
		}
		ThreadPool{workers, sender}
	}

	pub fn execute<F>(&self, f: F)
	where
		F: FnOnce() + Send + 'static
	{
		let job = Box::new(f);
		self.sender.send(Message::Task(job)).unwrap();
	}
}


struct Worker{
	id: usize,
	thread: thread::JoinHandle<()>
}

impl Worker{
	pub fn new(id: usize, receiver:Arc<Mutex<mpsc::Receiver<Message>>>)->Worker{
		let thread = thread::spawn(move ||loop {
			let msg: Message 
				= {receiver.lock().unwrap().recv().unwrap()};
			println!("Worker {} got a job; executing.", id);
			match msg{
				Message::Task(job) => job(),
				Message::Shutdown => break
			}
		});
		Worker{id, thread}
	}
}