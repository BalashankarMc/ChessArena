use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Result, anyhow, bail};

use crate::board::Move;

#[derive(Debug)]
pub struct UCIEngine {
    process: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>
}

impl UCIEngine {
    pub fn new(path: PathBuf) -> Result<Self> {
        let mut process = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;

        let stdin = process.stdin.take().ok_or(anyhow!("Failed to get engine stdio handles"))?;
        let stdout = process.stdout.take().ok_or(anyhow!("Failed to get engine stdio handles"))?;

        let stdout = BufReader::new(stdout);

        let mut uciengine = Self { process, stdin, stdout };

        uciengine.send("uci")?;
        uciengine.wait_for("uciok")?;
        uciengine.send("isready")?;
        uciengine.wait_for("readyok")?;

        Ok(uciengine)
    }

    pub fn bestmove(&mut self, fen: &str, moves: &[Move], depth: u8) -> Result<Move> {
        let mut setpos = format!("position fen {fen} moves");

        for mov in moves {
            setpos += &format!(" {mov}")
        }

        self.send(&setpos)?;

        let search = format!("go depth {depth}");
        self.send(&search)?;

        let bestmove = self.wait_for("bestmove")?
            .split_whitespace()
            .nth(1)
            .ok_or(anyhow!("Invalid engine response!"))?
            .try_into()?;

        Ok(bestmove)
    }

    fn send(&mut self, command: &str) -> Result<()> {
        writeln!(self.stdin, "{command}")?;
        self.stdin.flush()?;
        Ok(())
    }

    fn wait_for(&mut self, s: &str) -> Result<String> {
        let mut line = String::new();

        loop {
            line.clear();

            let bytes = self.stdout.read_line(&mut line)?;
            if bytes == 0 { bail!("Unexpected EOF!") }

            let trimmed = line.trim();
            if trimmed.starts_with(s) { return Ok(trimmed.into()) }
        }
    }
}

impl Drop for UCIEngine {
    fn drop(&mut self) {
        let _ = self.send("quit");
        let _ = self.process.wait();
    }
}