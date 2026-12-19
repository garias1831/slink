use std::env::current_exe;
use std::io::{ErrorKind, Write};
use std::process::Command;
use std::{fs::File, io};

use crate::cli::constants::{DAEMON_EXE_NAME, SYSTEMD_SERVICE_PATH};

pub fn setup() -> Result<(), io::Error> {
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
        return Err(io::Error::new(
            io::ErrorKind::Other,
            "permission denied when starting slink daemon. run setup as root: sudo slink setup",
        ));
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

fn format_service_template(server_path: &str) -> String {
    let template = format!(
        "\
    [Unit]
    Description=Slink filesync daemon
    After=network.target
    
    [Service]
    ExecStart={}
    
    [Install]
    WantedBy=multi-user.target
    ",
        server_path
    );

    template
        .lines()
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("\n")
}
