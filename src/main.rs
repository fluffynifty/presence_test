use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::{thread, time::Duration, vec};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = DiscordIpcClient::new("<App ID>");
    client.connect()?;

    client.set_activity(
        activity::Activity::new()
            .details("Rust test")
            .state("uwu"),
    )?;

    loop {
        thread::sleep(Duration::from_secs(15));
    }
}