use std::path::Path;

use video_rs::decode::Decoder;

fn main() -> anyhow::Result<()> {
    video_rs::init().map_err(|err| anyhow::anyhow!("Failed to initialize video_rs: {err}"))?;

    let mut decoder = Decoder::new(Path::new("/Users/jrosse/Downloads/BigBuckBunny.mp4"))?;

    Ok(())
}
