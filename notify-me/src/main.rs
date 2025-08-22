use std::env;
use std::process::Command;
use lettre::{Message, SmtpTransport, Transport, transport::smtp::authentication::Credentials};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: cargo run -- <command> [args...]");
        std::process::exit(1);
    }

    let command = &args[0];
    let command_args = &args[1..];

    println!("Running command: {} {:?}", command, command_args);
    let output = Command::new(command)
        .args(command_args)
        .output()?;

    let body;
    if output.status.success() {
        body = format!("Command: {}, finished successfully!\n\nOutput:\n{}",
            command,
            String::from_utf8_lossy(&output.stdout));
    } else {
        body = format!("Command: {}, finished successfully!\n\nStatus: {:?}\n\nOutput:\n{}\n\nError:\n{}",
            command,
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr));
    }

    let email = Box::new(Message::builder()
        .from("Fortran <mykomurcu1@gmail.com>".parse()?)
        .to("Fortran too <mykomurcu1@gmail.com>".parse()?)
        .subject("Command Finished"))
        .body(body)
        .unwrap();

    let creds = Credentials::new("mykomurcu1@gmail.com".to_string(), "nfjw anfd ekyf wkzl".to_string());

    let mailer = SmtpTransport::relay("smtp.gmail.com")?
        .credentials(creds)
        .build();

    match mailer.send(&email) {
        Ok(_) =>  println!("Email sent successfully!"),
        Err(e) => println!("Could not send email: {e:?}")
    }

    Ok(())
}
