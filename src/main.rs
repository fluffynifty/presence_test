use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::{thread, time::Duration, vec};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = DiscordIpcClient::new("<App ID>");
    client.connect()?;

    client.set_activity(
        activity::Activity::new()
        .assets(
                activity::Assets::new()
                    .large_image("https://media1.tenor.com/m/5C2dTYU6OcIAAAAC/boykisser.gif")
                    .large_text("Boykisser")
                    .small_image("https://cdn.discordapp.com/emojis/1481401108898250864.webp?size=96&quality=lossless")
                    .small_text("MUEEHHEHEH"),
    )
            .details("Rust test")
            .state("uwu")
            .buttons(vec![
                activity::Button::new("uwu", "https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
                activity::Button::new("why", "https://youtu.be/zxGGMYZqJhk?si=vZXzLRNjogCAf4zE"),
            ]),

    )?;

    loop {
        thread::sleep(Duration::from_secs(15));
    }
}