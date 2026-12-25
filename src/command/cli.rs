use clap::Parser;
use std::{str::FromStr, time::Duration};

#[derive(Parser)]
#[command(name = "mlps")]
#[command(about = "a lightweight supervisor tool for monitor and debugging")]

pub struct Args {
    #[arg(long, short = 'm', default_value = "64MB")]
    max_memory: MemorySize,

    #[arg(long, default_value_t = 20)]
    max_processes: u64,

    #[arg(long, default_value = "10s")]
    timeout: Timeout,

    #[arg(short = 'c', long)]
    max_cpu: Option<String>,
}

#[derive(Clone, Debug, Copy)]
pub struct MemorySize(pub u64);

impl FromStr for MemorySize {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if let Some(num) = s.strip_suffix("MB").or_else(|| s.strip_suffix("mb")) {
            let bytes = num
                .trim()
                .parse::<u64>()
                .map_err(|_| format!("Invlaid number in '{s}'"))?;
            Ok(MemorySize(bytes * 1024 * 1024))
        } else {
            Err(format!("Invalid memory format '{s}', Expected in MB"))
        }
    }
}
#[derive(Clone, Debug, Copy)]
pub struct Timeout(pub Duration);
impl FromStr for Timeout {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if let Some(secs) = s.strip_suffix('s') {
            let val = secs
                .trim()
                .parse::<u64>()
                .map_err(|_| format!("Invalid number '{s}'"))?;
            Ok(Timeout(Duration::from_secs(val)))
        } else {
            Err(format!(
                "Invalid timeout format '{s}', Expected in seconds(e.g: 10s)"
            ))
        }
    }
}
