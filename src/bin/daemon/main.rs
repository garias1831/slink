use std::{
    error::Error,
    fs::remove_file,
    io::{ErrorKind::NotFound, Read},
    os::unix::net::{UnixListener, UnixStream},
};

use slink::common::constants::DAEMON_SOCKET_PATH;

fn main() -> Result<(), Box<dyn Error>> {
    if let Err(e) = remove_file(DAEMON_SOCKET_PATH)
        && NotFound != e.kind()
    {
        eprintln!("{}", e);
        return Err(Box::new(e));
    }
    let listener = UnixListener::bind(DAEMON_SOCKET_PATH)?;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle(stream)?,
            Err(e) => {
                eprintln!("{}", e);
                return Err(Box::new(e));
            }
        }
    }

    Ok(())
}

fn handle(mut stream: UnixStream) -> Result<(), Box<dyn Error>> {
    let mut msg = String::new();
    stream.read_to_string(&mut msg)?;
    println!("recieved msg: {}", msg);
    Ok(())
}
