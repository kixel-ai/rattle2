use super::super::*;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum Cache {
    /// Delete old cache entries.
    Prune {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        json: bool,
    },
    /// Verify cache contents.
    Verify {
        #[arg(long)]
        json: bool,
    },
}

pub(crate) fn run(command: Cache, limits: Limits) -> Result<ExitCode> {
    match command {
        Cache::Prune {
            dry_run,
            json: is_json,
        } => {
            let now = SystemTime::now();
            let mut done = store::collect(&cache()?, limits, now, dry_run)?;
            #[cfg(feature = "rs")]
            {
                let rust = rs::cache::Cache::new(&cache()?).collect(limits, now, dry_run)?;
                done.copies = done.copies.saturating_add(rust.files);
                done.freed = done.freed.saturating_add(rust.freed);
                done.left = done.left.saturating_add(rust.left);
            }
            if is_json {
                println!("{}", json(&done)?);
            } else {
                let megabytes = |it: u64| it.div_ceil(1_000_000);
                println!(
                    "{} {} steps and {} files with {} MB, and {} MB are left",
                    if dry_run { "would delete" } else { "deleted" },
                    done.entries,
                    done.objects.saturating_add(done.copies),
                    megabytes(done.freed),
                    megabytes(done.left)
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Cache::Verify { json: is_json } => {
            let done = Store::open(&cache()?, SystemTime::now())?.verify()?;
            if is_json {
                println!("{}", json(&done)?);
            } else {
                for it in &done.damaged {
                    println!("damaged {it}");
                }
                let files = done.objects.saturating_add(done.copies);
                println!("read {} steps and {files} files", done.entries);
            }
            Ok(ExitCode::from(u8::from(!done.damaged.is_empty())))
        }
    }
}
