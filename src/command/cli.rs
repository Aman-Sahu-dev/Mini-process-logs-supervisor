use clap::Parser;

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
