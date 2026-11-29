// Copyright © 2026 Akira Miyakoda
//
// This software is released under the MIT License.
// https://opensource.org/licenses/MIT

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use chrono::DateTime;
use chrono::Local;
use chrono::Utc;
use clap::Parser;
use uuid::Uuid;
use uuid::Version;

const FORMAT: &str = "%Y-%m-%d %H:%M:%S%.3f %:z";

#[derive(Parser)]
#[command(version, about = "Extract timestamp from UUIDv7")]
struct Args {
    /// `UUIDv7` to extract timestamp from
    uuid: Uuid,

    /// Print timestamp in UTC
    #[arg(long, conflicts_with_all = ["unix", "raw"])]
    utc: bool,

    /// Print Unix timestamp in seconds with millisecond precision
    #[arg(long, conflicts_with = "raw")]
    unix: bool,

    /// Print raw 48-bit timestamp in milliseconds since Unix epoch
    #[arg(long)]
    raw: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    ensure!(args.uuid.get_version() == Some(Version::SortRand), "Not a UUIDv7");

    let timestamp = args.uuid.get_timestamp().context("Timestamp not found")?;

    let (secs, nanos) = timestamp.to_unix();
    let millis = nanos / 1_000_000;

    if args.raw {
        println!("{}", secs * 1000 + u64::from(millis));
    } else if args.unix {
        println!("{secs}.{millis:03}");
    } else {
        let datetime = DateTime::<Utc>::from_timestamp(secs.cast_signed(), nanos).context("Invalid timestamp")?;

        if args.utc {
            println!("{}", datetime.format(FORMAT));
        } else {
            println!("{}", datetime.with_timezone(&Local).format(FORMAT));
        }
    }

    Ok(())
}
