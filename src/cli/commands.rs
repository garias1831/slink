use std::env::current_exe;
use std::io::{ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::{fs::File, io};

use slink::common::constants::{
    DAEMON_EXE_NAME, DAEMON_SOCKET_PATH, DAEMON_STATE_DIR_NAME, SYSTEMD_SERVICE_PATH,
};

pub fn setup() -> std::io::Result<()> {
    let exe_path = current_exe()?;
    let server_path = exe_path
        .parent()
        .expect("daemon executable not found")
        .join(DAEMON_EXE_NAME);
    let server_path_str = server_path
        .as_os_str()
        .to_str()
        .expect("daemon path must be valid unicode");

    let service_cfg = format_service_template(server_path_str);

    let create_res = File::create(SYSTEMD_SERVICE_PATH);
    if let Err(e) = create_res
        && ErrorKind::PermissionDenied == e.kind()
    {
        return permission_denied_err("setup");
    }

    let mut file = File::create(SYSTEMD_SERVICE_PATH)?;
    file.write(service_cfg.as_bytes())?;

    Command::new("systemctl")
        .arg("enable")
        .arg("--now")
        .arg(SYSTEMD_SERVICE_PATH)
        .spawn()?;

    Ok(())
}

pub fn add() -> std::io::Result<()> {
    let mut stream = UnixStream::connect(DAEMON_SOCKET_PATH)?;
    stream.write(b"Hello World!")?;
    Ok(())
}

fn format_service_template(server_path: &str) -> String {
    let template = format!(
        "\
    [Unit]
    Description=Slink filesync daemon
    After=network.target
    
    [Service]
    ExecStart={}
    StateDirectory={}
    
    [Install]
    WantedBy=multi-user.target
    ",
        server_path, DAEMON_STATE_DIR_NAME
    );

    template
        .lines()
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("\n")
}

fn permission_denied_err(cmd: &str) -> std::io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Other,
        format!("Permission denied when running slink {cmd}. Run slink as root: sudo slink {cmd}"),
    ))
}
