use pamsm::{PamServiceModule, Pam, PamFlags, PamError, pam_module, PamLibExt};
use std::process::Command;

struct Brid;

impl PamServiceModule for Brid {
    fn authenticate(pamh: Pam, _flags: PamFlags, _args: Vec<String>) -> PamError {
        let user = match pamh.get_user(None) {
            Ok(Some(u)) => u,
            _ => return PamError::USER_UNKNOWN,
        };

        // Execute the helper
        // We assume brasilid-helper is in the PATH or we use absolute path /usr/local/bin/brasilid-helper
        let mut child = match Command::new("/usr/local/bin/brid-helper")
            .arg("--user")
            .arg(user.to_string_lossy().into_owned())
            .spawn() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Brid: Failed to execute helper: {}", e);
                    return PamError::AUTH_ERR;
                }
            };

        match child.wait() {
            Ok(status) if status.success() => {
                PamError::SUCCESS
            }
            Ok(status) => {
                eprintln!("Brid: Helper exited with status: {}", status);
                PamError::AUTH_ERR
            }
            Err(e) => {
                eprintln!("Brid: Error waiting for helper: {}", e);
                PamError::AUTH_ERR
            }
        }
    }

    fn setcred(_pamh: Pam, _flags: PamFlags, _args: Vec<String>) -> PamError {
        PamError::SUCCESS
    }
}

pam_module!(Brid);
