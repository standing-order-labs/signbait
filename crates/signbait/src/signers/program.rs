//! Tests a program: the request goes to its standard input, the answer comes from its output.

use super::Signer;
use crate::{Answer, BadAnswer, Request};
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{channel, Receiver},
    thread,
    time::{Duration, Instant},
};

/// Holds the throwaway secret key, for programs that sign themselves.
const KEY_VARIABLE: &str = "SIGNBAIT_SECRET_KEY";

/// The most that is read from a program. An answer is a few lines.
const MAX_OUTPUT: u64 = 1_000_000;

/// Starts a program once for each request, so that no request can influence the next.
///
/// The program runs with your rights and sees your environment variables. Test only programs that
/// you would run anyway.
pub struct Program {
    command: Vec<String>,
    timeout: Duration,
}

impl Program {
    /// `command` is the program and its arguments. It gets `timeout` for each request.
    pub fn new(command: Vec<String>, timeout: Duration) -> Self {
        Self { command, timeout }
    }

    fn talk(&self, request: &str, secret_key: &str) -> Result<String, String> {
        let start = Instant::now();
        let (program, args) = self.command.split_first().ok_or("no program was given")?;
        let mut child = Command::new(program)
            .args(args)
            .env(KEY_VARIABLE, secret_key)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("cannot start `{program}`: {error}"))?;
        // Reading and writing on threads of their own, because either side may block.
        let input = child.stdin.take();
        let text = request.to_string();
        thread::spawn(move || {
            // A program that answers without reading everything is fine.
            let _ = input.map(|mut input| input.write_all(text.as_bytes()));
        });
        let output = child.stdout.take().map(collect);
        let errors = child.stderr.take().map(collect);
        let status = wait(&mut child, self.timeout)?;
        // The output stays open as long as anything the program started still holds it.
        let received = |stream: Option<Receiver<String>>| {
            let left = self.timeout.saturating_sub(start.elapsed());
            stream
                .and_then(|stream| stream.recv_timeout(left).ok())
                .ok_or("the program ended, and something it started keeps its output open")
        };
        let errors = received(errors)?;
        if !status.success() {
            let last = errors
                .trim()
                .lines()
                .last()
                .unwrap_or("it printed no error");
            return Err(format!("the program failed ({status}): {last}"));
        }
        Ok(received(output)?)
    }
}

fn collect(stream: impl Read + Send + 'static) -> Receiver<String> {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stream.take(MAX_OUTPUT).read_to_end(&mut bytes);
        // Nobody listens any more when the time is up.
        let _ = sender.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receiver
}

fn wait(child: &mut Child, timeout: Duration) -> Result<std::process::ExitStatus, String> {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "no answer within {} seconds",
                    timeout.as_secs_f32()
                ));
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

impl Signer for Program {
    fn name(&self) -> String {
        self.command.join(" ")
    }

    fn answer(&mut self, request: &Request) -> Result<Answer, BadAnswer> {
        let json = serde_json::to_string(request).map_err(|error| BadAnswer(error.to_string()))?;
        let text = self.talk(&json, &request.secret_key).map_err(BadAnswer)?;
        Answer::parse(&text, request.entries.len())
    }
}
