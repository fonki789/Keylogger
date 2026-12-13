
use std::io::prelude::*;
use std::fs::File;
use std::env;
use std::time::Duration;
use std::thread;
use std::process::Command;
//using and denoting starndard input output for the program
fn main() {
//starting the program through main function
    let args: Vec<String> = env::args().collect();//adding arguments
    let mut file = File::create(&args[1]).expect("Unable to create file");//creating editable file using mut keyword

    loop {
// initiating loop
        let output = Command::new("xdotool")
            .arg("getactivewindow")
            .arg("getwindowpid")
            .output()
            .expect("Failed to execute command");

        let window_pid = String::from_utf8_lossy(&output.stdout);//initialized window_pid variable

        let output = Command::new("ps")//initialized output variable
            .arg("-p")
            .arg(window_pid.trim())
            .arg("-o")
            .arg("comm=")
            .output()
            .expect("Failed to execute command");

        let window_process = String::from_utf8_lossy(&output.stdout);

        let output = Command::new("xdotool")
            .arg("getactivewindow")
            .arg("getwindowname")
            .output()
            .expect("Failed to execute command");

        let window_name = String::from_utf8_lossy(&output.stdout);//Initialized window_name variable connecting to standard output

        let output = Command::new("xdotool") //directing the xdotool to communicate with the output variable
            .arg("getactivewindow")
            .arg("getwindowpid")
            .arg("getwindowgeometry")
            .output()
            .expect("Failed to execute command");

        let window_geometry = String::from_utf8_lossy(&output.stdout);//printing the associated field.

        writeln!(file, "Window PID: {}, Process: {}, Name: {}, Geometry: {}", window_pid.trim(), window_process.trim(), window_name.trim(), window_geometry.trim()).expect("Unable to write data");

        thread::sleep(Duration::from_secs(5));//run the program for 5 sec atleast
    }
}

