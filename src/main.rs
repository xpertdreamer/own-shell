use std::{env, io::{Write, stdin, stdout}, path::Path, process::{Command, Stdio}, process::Child };

fn main() {
    loop
    {
        print!("$ ");
        let _ = stdout().flush();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        let mut commands = input.trim().split(" | ").peekable();
        let mut prev = None;

        while let Some(command) = commands.next() {
            let mut parts = command.trim().split_whitespace();
            let command = parts.next().unwrap();
            let args = parts;

            match command {
                "cd" => {
                    let new_dir = args.peekable().peek().map_or("/", |x| *x);
                    let root = Path::new(new_dir);
                    if let Err(e) = env::set_current_dir(root) {
                        eprintln!("{}", e);
                    }
                    prev = None;
                },
                "exit" => return,
                command => {
                    let stdin = prev
                        .map_or(
                            Stdio::inherit(),
                            |output: Child| Stdio::from(output.stdout.unwrap())
                        );

                    let stdout = if commands.peek().is_some() {
                        Stdio::piped()
                    } else {
                        Stdio::inherit()
                    };

                    let output = Command::new(command)
                        .args(args)
                        .stdin(stdin)
                        .stdout(stdout)
                        .spawn();

                    match output {
                        Ok(output) => { prev = Some(output); },
                        Err(e) => {
                            prev = None;
                            eprintln!("{}", e);
                        },
                    };
                }
            }
        }

        if let Some(mut finalc) = prev {
            let _ = finalc.wait();
        }
    }
}
