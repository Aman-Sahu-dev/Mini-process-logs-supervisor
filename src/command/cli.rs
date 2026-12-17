use clap::Parser;
use std::str::FromStr;

#[derive(Parser)]
#[command(name = "mlps")]
#[command(about = "a lightweight supervisor tool for monitor and debugging")]

pub struct Args {
    #[arg(long, short = 'm', default_value = "64MB")]
    max_memory: String,

    #[arg(long, default_value_t = 20)]
    max_processes: u64,

    #[arg(long, default_value = "10s")]
    timeout: String,

    #[arg(long)]
    cpu: Option<String>,
}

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
