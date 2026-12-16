use std::path::PathBuf;
use std::process;

use clap::Parser;
use lele_lint::ConfigFormat;

#[derive(Parser)]
#[command(name = "lele-fmt", version, about = "Canonically order lele.toml")]
struct Args {
    #[arg(long, value_name = "PATH", default_value = "lele.toml")]
    config: PathBuf,

    #[arg(long)]
    check: bool,
}

fn main() {
    let args = Args::parse();
    match ConfigFormat::format_file(&args.config, args.check) {
        Ok(is_changed) if args.check && *is_changed => {
            eprintln!("lele.toml is not canonically ordered; run lele-fmt");
            process::exit(1);
        }
        Ok(_) => {}
        Err(error) => {
            eprintln!("lele-fmt: {}", lele_lint::Error::with_causes(&error));
            process::exit(1);
        }
    }
}
