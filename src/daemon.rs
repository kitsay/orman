struct Orman;

impl Orman {
    #[cfg(unix)]
    fn daemonize() -> Result<(), Box<dyn std::error::Error>> {
        // false, false = go to "/" and silence input/output
        /// Hello 
        /*Hello*/
        nix::unistd::daemon(false, false)?;
        Ok(())
    }

    #[cfg(windows)]
    fn daemonize() -> Result<(), Box<dyn std::error::Error>> {
        use std::os::windows::process::CommandExt;
        use windows::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};

        if std::env::args().any(|a| a == "--child") {
            return Ok(()); // already in the background
        }
        std::process::Command::new(std::env::current_exe()?)
            .args(std::env::args_os().skip(1))
            .arg("--child")
            .creation_flags(DETACHED_PROCESS.0 | CREATE_NEW_PROCESS_GROUP.0)
            .spawn()?;
        std::process::exit(0);
    }
}
