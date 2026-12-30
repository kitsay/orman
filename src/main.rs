use std::process::Command;

use orman::daemonize::Orman;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Run the daemon first
    //
    // Keep it commented for a bit till test ends.
    // Orman::daemonize()?; 

    let path = Orman::expand_path("~/file.txt")?;

    let mut python_server = Command::new("python").arg("-m").arg("http.server").spawn().expect("Failed to spawn: Python Server.");
    python_server.wait()?;

    println!("Python Server Completed");

    let mut cat = Command::new("cat").arg(path).spawn().expect("Failed to spawn process: Cat");
    cat.wait();
    println!("Cat Completed!");

    Ok(())
}

