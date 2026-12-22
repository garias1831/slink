use std::{
    error::Error,
    fs::{File, exists, remove_file},
    io::{ErrorKind::NotFound, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
};

use slink::common::constants::{
    DAEMON_SOCKET_PATH, DAEMON_STATE_DIR_PATH, DAEMON_SYNC_DIRECTORIES_FILE_NAME,
};

fn main() -> Result<(), Box<dyn Error>> {
    if let Err(e) = remove_file(DAEMON_SOCKET_PATH)
        && NotFound != e.kind()
    {
        eprintln!("{}", e);
        return Err(Box::new(e));
    }
    let listener = UnixListener::bind(DAEMON_SOCKET_PATH)?;

    if !exists(DAEMON_SYNC_DIRECTORIES_FILE_NAME)? {
        let path = PathBuf::from(DAEMON_STATE_DIR_PATH).join(DAEMON_SYNC_DIRECTORIES_FILE_NAME);
        let mut file = File::create(path)?;
        file.write(b"dirs\n")?;
    }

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
