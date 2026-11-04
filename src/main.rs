use std::process::ExitCode;

mod presentation;

fn main() -> ExitCode {
    match presentation::run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("エラー: {message}");
            ExitCode::from(2)
        }
    }
}
