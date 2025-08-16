use anyhow::{Context, Result};
use clap::Parser;
use clio::Input;
use enum_display::EnumDisplay;
use serde::Deserialize;
use url::Url;

mod avolites;
mod desk_client;

#[derive(Parser)]
#[command(author, version, about, long_about=None)]
struct Args {
    /// A file to extract cue data from or a directory to watch for file data.
    file: Input,
    /// The address of the Lighting Desk to Update.
    address: Url,
    /// The type of desk to export to
    #[clap(default_value_t)]
    output_type: OutputType,
}

#[derive(clap::ValueEnum, Clone, Default, Debug, EnumDisplay)]
#[enum_display(case = "Kebab")]
enum OutputType {
    #[default]
    Avolites,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Cue {
    #[serde(alias = "Cue No")]
    #[serde(alias = "Cue Number")]
    id: Option<String>,
    label: String,
    #[serde(alias = "Position")]
    #[serde(alias = "Lighting: Timecode")]
    timecode: Option<String>,
    #[serde(default)]
    #[serde(alias = "Time")]
    fade: String,
}

fn parse_csv(i: Input) -> Result<Vec<Cue>> {
    let mut rdr = csv::Reader::from_reader(i);
    let mut cues = Vec::new();
    for cue in rdr.deserialize() {
        let cue: Cue = cue.context("Failed to deserialise cue")?;
        cues.push(cue);
    }
    Ok(cues)
}

fn main() -> Result<()> {
    let args = Args::parse();
    let cues = parse_csv(args.file)?;
    dbg!(cues);

    match args.output_type {
        OutputType::Avolites => {}
    }

    Ok(())
}
